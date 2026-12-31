//! Saved matches and chat. Every change runs in one transaction.
use super::{
    hub::Hub,
    rules::{self, BoardGame},
};
use crate::{
    errors::{AppError, AppResult},
    utils::{date_time, token},
};
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::{SqliteConnection, SqlitePool};

const HISTORY: i64 = 50;

#[derive(sqlx::FromRow)]
struct Match {
    id: String,
    code: String,
    game: String,
    seats: u8,
    status: String,
    state: String,
}

const MATCH: &str = "SELECT id, code, game, seats, status, state FROM matches WHERE id = ?";

async fn load(conn: &mut SqliteConnection, id: &str) -> AppResult<Match> {
    sqlx::query_as(MATCH).bind(id).fetch_optional(conn).await?.ok_or(AppError::NotFound)
}

async fn players(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<Vec<(i64, u8, String)>> {
    sqlx::query_as(
        "SELECT u.id, p.seat, upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS username FROM match_players p JOIN users u ON u.id = p.user_id \
         WHERE p.match_id = ? ORDER BY p.seat",
    )
    .bind(id)
    .fetch_all(conn)
    .await
}

fn rules_of(slug: &str) -> AppResult<&'static dyn BoardGame> {
    rules::game(slug).ok_or_else(|| AppError::bad("Unknown game"))
}

/// Starts the game once, with whoever is seated.
async fn begin(conn: &mut SqliteConnection, m: &Match, seated: u8) -> AppResult<()> {
    let state = rules_of(&m.game)?.new_state(seated);
    sqlx::query(
        "UPDATE matches SET status = 'active', seats = ?, state = ?, updated_at = ? \
         WHERE id = ? AND status = 'waiting'",
    )
    .bind(seated)
    .bind(state.to_string())
    .bind(date_time::now())
    .bind(&m.id)
    .execute(conn)
    .await?;
    Ok(())
}

async fn seat_player(conn: &mut SqliteConnection, id: &str, user: i64) -> AppResult<()> {
    let m = load(conn, id).await?;
    let seated = players(conn, id).await?;
    if seated.iter().any(|p| p.0 == user) {
        return Ok(());
    }
    if m.status != "waiting" || seated.len() >= usize::from(m.seats) {
        return Err(AppError::Conflict("That table is already full".into()));
    }
    let seat = (0..m.seats).find(|s| seated.iter().all(|p| p.1 != *s)).unwrap_or(0);
    sqlx::query("INSERT INTO match_players (match_id, user_id, seat) VALUES (?, ?, ?)")
        .bind(id)
        .bind(user)
        .bind(seat)
        .execute(&mut *conn)
        .await?;
    if seated.len() + 1 == usize::from(m.seats) {
        begin(conn, &m, m.seats).await?;
    }
    Ok(())
}

/// Drops the user's other unused tables so the lobby does not fill up.
async fn abandon_waiting(conn: &mut SqliteConnection, user: i64) -> sqlx::Result<()> {
    sqlx::query(
        "DELETE FROM matches WHERE status = 'waiting' AND id IN (SELECT match_id FROM \
         match_players WHERE user_id = ? AND seat = 0)",
    )
    .bind(user)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn create(
    pool: &SqlitePool,
    user: i64,
    game: &str,
    seats: u8,
    private: bool,
) -> AppResult<String> {
    let rules = rules_of(game)?;
    let seats = seats.clamp(rules.min_seats(), rules.max_seats());
    let id = token::random();
    let code = token::random()[..8].to_uppercase();
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    abandon_waiting(&mut tx, user).await?;
    sqlx::query(
        "INSERT INTO matches (id, code, game, seats, private, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(code)
    .bind(game)
    .bind(seats)
    .bind(private)
    .bind(date_time::now())
    .bind(date_time::now())
    .execute(&mut *tx)
    .await?;
    seat_player(&mut tx, &id, user).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn join_code(pool: &SqlitePool, user: i64, code: &str) -> AppResult<String> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let id: String = sqlx::query_scalar("SELECT id FROM matches WHERE code = ?")
        .bind(code.trim().to_uppercase())
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::bad("No table has that code"))?;
    seat_player(&mut tx, &id, user).await?;
    tx.commit().await?;
    Ok(id)
}

/// Sits at the oldest public table whose host is online, or opens a new one.
pub async fn quick(pool: &SqlitePool, hub: &Hub, user: i64, game: &str) -> AppResult<String> {
    rules_of(game)?;
    let open: Vec<(String, i64)> = sqlx::query_as(
        "SELECT m.id, p.user_id FROM matches m JOIN match_players p ON p.match_id = m.id \
         AND p.seat = 0 WHERE m.status = 'waiting' AND m.private = 0 AND m.game = ? \
         AND p.user_id <> ? ORDER BY m.created_at LIMIT 20",
    )
    .bind(game)
    .bind(user)
    .fetch_all(pool)
    .await?;
    for (id, host) in open {
        if hub.is_online(host) {
            let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
            if seat_player(&mut tx, &id, user).await.is_ok() {
                tx.commit().await?;
                return Ok(id);
            }
        }
    }
    create(pool, user, game, 2, false).await
}

/// The host may start a bigger table before every seat is taken.
pub async fn start(pool: &SqlitePool, user: i64, id: &str) -> AppResult<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let m = load(&mut tx, id).await?;
    let seated = players(&mut tx, id).await?;
    if !seated.iter().any(|p| p.0 == user && p.1 == 0) {
        return Err(AppError::Forbidden("Only the host can start".into()));
    }
    let count = seated.len() as u8;
    if count < rules_of(&m.game)?.min_seats() {
        return Err(AppError::bad("Wait for another player"));
    }
    // Seats are renumbered so that they stay consecutive.
    for (seat, player) in seated.iter().enumerate() {
        sqlx::query("UPDATE match_players SET seat = ? WHERE match_id = ? AND user_id = ?")
            .bind(seat as u8)
            .bind(id)
            .bind(player.0)
            .execute(&mut *tx)
            .await?;
    }
    begin(&mut tx, &m, count).await?;
    tx.commit().await?;
    Ok(())
}

async fn save_state(conn: &mut SqliteConnection, id: &str, state: &Value) -> sqlx::Result<()> {
    let status = if state["winner"].is_null() { "active" } else { "done" };
    sqlx::query("UPDATE matches SET state = ?, status = ?, updated_at = ? WHERE id = ?")
        .bind(state.to_string())
        .bind(status)
        .bind(date_time::now())
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

async fn seat_of(conn: &mut SqliteConnection, id: &str, user: i64) -> AppResult<u8> {
    players(conn, id)
        .await?
        .iter()
        .find(|p| p.0 == user)
        .map(|p| p.1)
        .ok_or_else(|| AppError::Forbidden("You are not playing at this table".into()))
}

pub async fn make_move(pool: &SqlitePool, user: i64, id: &str, mv: &Value) -> AppResult<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let m = load(&mut tx, id).await?;
    let seat = seat_of(&mut tx, id, user).await?;
    if m.status != "active" {
        return Err(AppError::bad("The game is not running"));
    }
    let state: Value = serde_json::from_str(&m.state)?;
    let next = rules_of(&m.game)?.apply(&state, seat, mv).map_err(AppError::bad)?;
    save_state(&mut tx, id, &next).await?;
    tx.commit().await?;
    Ok(())
}

/// Leaving a waiting table frees the seat; leaving a running game resigns it.
pub async fn leave(pool: &SqlitePool, user: i64, id: &str) -> AppResult<()> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let m = load(&mut tx, id).await?;
    let seat = seat_of(&mut tx, id, user).await?;
    if m.status == "waiting" {
        if seat == 0 {
            abandon_waiting(&mut tx, user).await?;
        } else {
            sqlx::query("DELETE FROM match_players WHERE match_id = ? AND user_id = ?")
                .bind(id)
                .bind(user)
                .execute(&mut *tx)
                .await?;
        }
    } else if m.status == "active" {
        let mut state: Value = serde_json::from_str(&m.state)?;
        // With more than two players the first remaining seat is recorded as winner.
        state["winner"] = json!(i8::from(seat == 0));
        state["note"] = json!("A player resigned");
        save_state(&mut tx, id, &state).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Records that a player wants a new game. It starts over, returning `true`,
/// once everyone at the table has asked. A move clears the requests.
pub async fn restart(pool: &SqlitePool, user: i64, id: &str) -> AppResult<bool> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let m = load(&mut tx, id).await?;
    let seat = seat_of(&mut tx, id, user).await?;
    let mut state: Value = serde_json::from_str(&m.state)?;
    if m.status == "waiting" || state.is_null() {
        return Err(AppError::bad("The game has not started"));
    }
    let mut asked: Vec<u8> = serde_json::from_value(state["restart"].clone()).unwrap_or_default();
    if !asked.contains(&seat) {
        asked.push(seat);
    }
    let count = players(&mut tx, id).await?.len();
    let fresh = asked.len() >= count;
    if fresh {
        state = rules_of(&m.game)?.new_state(count as u8);
    } else {
        state["restart"] = json!(asked);
    }
    save_state(&mut tx, id, &state).await?;
    tx.commit().await?;
    Ok(fresh)
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ChatLine {
    pub from: String,
    pub text: String,
    pub at: String,
}

async fn history(conn: &mut SqliteConnection, room: Option<&str>) -> sqlx::Result<Vec<ChatLine>> {
    let mut lines: Vec<ChatLine> = sqlx::query_as(
        "SELECT upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS \"from\", c.body AS text, c.created_at AS at FROM chat_messages c \
         JOIN users u ON u.id = c.user_id WHERE c.match_id IS ? ORDER BY c.id DESC LIMIT ?",
    )
    .bind(room)
    .bind(HISTORY)
    .fetch_all(conn)
    .await?;
    lines.reverse();
    Ok(lines)
}

/// Stores a message. `room` is `None` for the lobby.
pub async fn chat(
    pool: &SqlitePool,
    user: i64,
    room: Option<&str>,
    text: &str,
) -> AppResult<ChatLine> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 500 {
        return Err(AppError::bad("Messages are 1 to 500 characters"));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    if let Some(id) = room {
        seat_of(&mut tx, id, user).await?;
    }
    let at = date_time::now();
    sqlx::query("INSERT INTO chat_messages (match_id, user_id, body, created_at) VALUES (?,?,?,?)")
        .bind(room)
        .bind(user)
        .bind(text)
        .bind(&at)
        .execute(&mut *tx)
        .await?;
    let from: String = sqlx::query_scalar("SELECT upper(substr(username, 1, 1)) || substr(username, 2) FROM users WHERE id = ?")
        .bind(user)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(ChatLine { from, text: text.to_string(), at })
}

pub async fn member_ids(pool: &SqlitePool, id: &str) -> AppResult<Vec<i64>> {
    Ok(sqlx::query_scalar("SELECT user_id FROM match_players WHERE match_id = ?")
        .bind(id)
        .fetch_all(pool)
        .await?)
}

/// What one player sees of a match. Outsiders are refused.
pub async fn view(pool: &SqlitePool, hub: &Hub, id: &str, viewer: i64) -> AppResult<Value> {
    let mut conn = pool.acquire().await?;
    let you = seat_of(&mut conn, id, viewer).await?;
    let m = load(&mut conn, id).await?;
    let seated = players(&mut conn, id).await?;
    let state: Value = serde_json::from_str(&m.state)?;
    let rules = rules_of(&m.game)?;
    let legal = if m.status == "active" && state["turn"] == json!(you) {
        rules.legal(&state)
    } else {
        vec![]
    };
    let players: Vec<Value> = seated
        .iter()
        .map(|(uid, seat, name)| {
            json!({"id": uid, "seat": seat, "name": name, "online": hub.is_online(*uid)})
        })
        .collect();
    Ok(json!({
        "id": m.id, "code": m.code, "game": m.game, "name": rules.name(), "seats": m.seats,
        "status": m.status, "state": state, "legal": legal, "you": you, "yourId": viewer,
        "players": players, "chat": history(&mut conn, Some(id)).await?,
    }))
}

#[derive(Serialize, sqlx::FromRow)]
struct Table {
    id: String,
    code: String,
    game: String,
    seats: u8,
    status: String,
    taken: u8,
    host: String,
    #[serde(skip)]
    host_id: i64,
}

const TABLES: &str = "SELECT m.id, m.code, m.game, m.seats, m.status, \
    (SELECT COUNT(*) FROM match_players x WHERE x.match_id = m.id) AS taken, \
    upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS host, u.id AS host_id FROM matches m \
    JOIN match_players h ON h.match_id = m.id AND h.seat = 0 JOIN users u ON u.id = h.user_id";

/// Open public tables, the viewer's own games, who is online and the lobby chat.
pub async fn lobby(pool: &SqlitePool, hub: &Hub, viewer: i64) -> AppResult<Value> {
    let mut conn = pool.acquire().await?;
    let open: Vec<Table> = sqlx::query_as(&format!(
        "{TABLES} WHERE m.status = 'waiting' AND m.private = 0 ORDER BY m.created_at LIMIT 30"
    ))
    .fetch_all(&mut *conn)
    .await?;
    let open: Vec<Table> =
        open.into_iter().filter(|t| t.host_id != viewer && hub.is_online(t.host_id)).collect();
    let mine: Vec<Table> = sqlx::query_as(&format!(
        "{TABLES} WHERE m.status <> 'done' AND m.id IN (SELECT match_id FROM match_players \
         WHERE user_id = ?) ORDER BY m.updated_at DESC LIMIT 200"
    ))
    .bind(viewer)
    .fetch_all(&mut *conn)
    .await?;
    Ok(json!({"online": hub.online(), "open": open, "mine": mine,
              "chat": history(&mut conn, None).await?}))
}
