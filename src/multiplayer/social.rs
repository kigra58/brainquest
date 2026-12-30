//! Friends, private messages, notifications and calls between friends.
//! Only usernames ever leave this module; email addresses are never selected.
use super::{hub::Hub, rules, service};
use crate::{
    errors::{AppError, AppResult},
    utils::{date_time, token},
};
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::{SqliteConnection, SqlitePool};

const HISTORY: i64 = 50;

async fn name_of(conn: &mut SqliteConnection, user: i64) -> AppResult<String> {
    sqlx::query_scalar("SELECT upper(substr(username, 1, 1)) || substr(username, 2) FROM users WHERE id = ? AND is_active = 1")
        .bind(user)
        .fetch_optional(conn)
        .await?
        .ok_or(AppError::NotFound)
}

async fn are_friends(conn: &mut SqliteConnection, me: i64, other: i64) -> sqlx::Result<bool> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM friendships WHERE user_id = ? AND friend_id = ?")
            .bind(me)
            .bind(other)
            .fetch_optional(conn)
            .await?;
    Ok(found.is_some())
}

async fn require_friend(conn: &mut SqliteConnection, me: i64, other: i64) -> AppResult<()> {
    if are_friends(conn, me, other).await? {
        Ok(())
    } else {
        Err(AppError::Forbidden("Add this player as a friend first".into()))
    }
}

#[derive(Serialize, sqlx::FromRow, Clone)]
pub struct Notification {
    pub id: i64,
    pub category: String,
    pub kind: String,
    pub body: String,
    #[serde(rename = "ref")]
    #[sqlx(rename = "ref")]
    pub reference: String,
    pub actor: i64,
    pub name: String,
    pub read: bool,
    pub at: String,
}

const NOTIFICATION: &str = "SELECT n.id, n.category, n.kind, n.body, n.ref, n.actor_id AS actor, \
    upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS name, n.is_read AS read, n.created_at AS at FROM notifications n \
    JOIN users u ON u.id = n.actor_id";

/// Saves a notification under its category and returns it, ready to be pushed.
async fn notify(
    conn: &mut SqliteConnection,
    user: i64,
    actor: i64,
    category: &str,
    kind: &str,
    body: String,
    reference: &str,
) -> AppResult<Notification> {
    let id = sqlx::query(
        "INSERT INTO notifications (user_id, actor_id, category, kind, body, ref, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(user)
    .bind(actor)
    .bind(category)
    .bind(kind)
    .bind(body)
    .bind(reference)
    .bind(date_time::now())
    .execute(&mut *conn)
    .await?
    .last_insert_rowid();
    Ok(sqlx::query_as(&format!("{NOTIFICATION} WHERE n.id = ?")).bind(id).fetch_one(conn).await?)
}

pub async fn notifications(pool: &SqlitePool, me: i64) -> AppResult<Vec<Notification>> {
    Ok(sqlx::query_as(&format!("{NOTIFICATION} WHERE n.user_id = ? ORDER BY n.id DESC LIMIT 100"))
        .bind(me)
        .fetch_all(pool)
        .await?)
}

/// Marks one category as read, or everything when none is given.
pub async fn mark_read(pool: &SqlitePool, me: i64, category: Option<&str>) -> AppResult<()> {
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE user_id = ? AND category = COALESCE(?, category)")
        .bind(me)
        .bind(category)
        .execute(pool)
        .await?;
    Ok(())
}

async fn befriend(conn: &mut SqliteConnection, a: i64, b: i64) -> sqlx::Result<()> {
    for (user, friend) in [(a, b), (b, a)] {
        sqlx::query("INSERT OR IGNORE INTO friendships (user_id, friend_id, created_at) VALUES (?, ?, ?)")
            .bind(user)
            .bind(friend)
            .bind(date_time::now())
            .execute(&mut *conn)
            .await?;
    }
    sqlx::query("DELETE FROM friend_requests WHERE (from_id = ? AND to_id = ?) OR (from_id = ? AND to_id = ?)")
        .bind(a)
        .bind(b)
        .bind(b)
        .bind(a)
        .execute(conn)
        .await?;
    Ok(())
}

/// Asks to be friends. Asking someone who already asked you accepts their request.
pub async fn request(pool: &SqlitePool, me: i64, to: i64) -> AppResult<Option<Notification>> {
    if me == to {
        return Err(AppError::bad("That is you"));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    name_of(&mut tx, to).await?;
    let mine = name_of(&mut tx, me).await?;
    if are_friends(&mut tx, me, to).await? {
        return Err(AppError::Conflict("You are already friends".into()));
    }
    let asked: Option<i64> =
        sqlx::query_scalar("SELECT 1 FROM friend_requests WHERE from_id = ? AND to_id = ?")
            .bind(to)
            .bind(me)
            .fetch_optional(&mut *tx)
            .await?;
    let notice = if asked.is_some() {
        befriend(&mut tx, me, to).await?;
        let body = format!("{mine} accepted your friend request");
        Some(notify(&mut tx, to, me, "friend", "accepted", body, "").await?)
    } else {
        let added = sqlx::query("INSERT OR IGNORE INTO friend_requests (from_id, to_id, created_at) VALUES (?, ?, ?)")
            .bind(me)
            .bind(to)
            .bind(date_time::now())
            .execute(&mut *tx)
            .await?
            .rows_affected();
        match added {
            0 => None,
            _ => Some(notify(&mut tx, to, me, "friend", "request", format!("{mine} sent you a friend request"), "").await?),
        }
    };
    tx.commit().await?;
    Ok(notice)
}

pub async fn respond(pool: &SqlitePool, me: i64, from: i64, accept: bool) -> AppResult<Option<Notification>> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let removed = sqlx::query("DELETE FROM friend_requests WHERE from_id = ? AND to_id = ?")
        .bind(from)
        .bind(me)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    if removed == 0 {
        return Err(AppError::bad("That request is no longer waiting"));
    }
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE user_id = ? AND actor_id = ? AND kind = 'request'")
        .bind(me)
        .bind(from)
        .execute(&mut *tx)
        .await?;
    let notice = if accept {
        befriend(&mut tx, me, from).await?;
        let body = format!("{} accepted your friend request", name_of(&mut tx, me).await?);
        Some(notify(&mut tx, from, me, "friend", "accepted", body, "").await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok(notice)
}

pub async fn unfriend(pool: &SqlitePool, me: i64, other: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM friendships WHERE (user_id = ? AND friend_id = ?) OR (user_id = ? AND friend_id = ?)")
        .bind(me)
        .bind(other)
        .bind(other)
        .bind(me)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct Friend {
    id: i64,
    name: String,
    unread: i64,
}

/// Everything the side panel shows: who is online, friends, requests and unread notices.
pub async fn snapshot(pool: &SqlitePool, hub: &Hub, me: i64) -> AppResult<Value> {
    let mut conn = pool.acquire().await?;
    let friends: Vec<Friend> = sqlx::query_as(
        "SELECT u.id, upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS name, (SELECT COUNT(*) FROM direct_messages d \
         WHERE d.from_id = u.id AND d.to_id = f.user_id AND d.read_at IS NULL) AS unread \
         FROM friendships f JOIN users u ON u.id = f.friend_id WHERE f.user_id = ? ORDER BY u.username",
    )
    .bind(me)
    .fetch_all(&mut *conn)
    .await?;
    let requests: Vec<(i64, String)> = sqlx::query_as(
        "SELECT u.id, upper(substr(u.username, 1, 1)) || substr(u.username, 2) FROM friend_requests r JOIN users u ON u.id = r.from_id \
         WHERE r.to_id = ? ORDER BY r.created_at DESC",
    )
    .bind(me)
    .fetch_all(&mut *conn)
    .await?;
    let sent: Vec<i64> = sqlx::query_scalar("SELECT to_id FROM friend_requests WHERE from_id = ?")
        .bind(me)
        .fetch_all(&mut *conn)
        .await?;
    let unread: Vec<(String, i64)> = sqlx::query_as(
        "SELECT category, COUNT(*) FROM notifications WHERE user_id = ? AND is_read = 0 GROUP BY category",
    )
    .bind(me)
    .fetch_all(&mut *conn)
    .await?;
    let online: Vec<Value> = hub
        .visible()
        .into_iter()
        .filter(|(id, _)| *id != me)
        .map(|(id, name)| {
            let relation = if friends.iter().any(|f| f.id == id) {
                "friend"
            } else if sent.contains(&id) {
                "sent"
            } else if requests.iter().any(|r| r.0 == id) {
                "received"
            } else {
                "none"
            };
            json!({"id": id, "name": name, "relation": relation})
        })
        .collect();
    let friends: Vec<Value> = friends
        .iter()
        .map(|f| json!({"id": f.id, "name": f.name, "unread": f.unread, "online": hub.is_online(f.id)}))
        .collect();
    let requests: Vec<Value> =
        requests.iter().map(|(id, name)| json!({"id": id, "name": name})).collect();
    let unread: serde_json::Map<String, Value> =
        unread.into_iter().map(|(c, n)| (c, json!(n))).collect();
    let games: Vec<Value> =
        rules::all().iter().map(|g| json!({"slug": g.slug(), "name": g.name()})).collect();
    Ok(json!({"online": online, "friends": friends, "requests": requests, "unread": unread, "games": games}))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Message {
    pub from: i64,
    pub text: String,
    pub at: String,
}

/// The conversation with one friend. Reading it marks their messages as seen.
pub async fn messages(pool: &SqlitePool, me: i64, with: i64) -> AppResult<Vec<Message>> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    require_friend(&mut tx, me, with).await?;
    let mut lines: Vec<Message> = sqlx::query_as(
        "SELECT from_id AS \"from\", body AS text, created_at AS at FROM direct_messages \
         WHERE (from_id = ? AND to_id = ?) OR (from_id = ? AND to_id = ?) ORDER BY id DESC LIMIT ?",
    )
    .bind(me)
    .bind(with)
    .bind(with)
    .bind(me)
    .bind(HISTORY)
    .fetch_all(&mut *tx)
    .await?;
    lines.reverse();
    sqlx::query("UPDATE direct_messages SET read_at = ? WHERE from_id = ? AND to_id = ? AND read_at IS NULL")
        .bind(date_time::now())
        .bind(with)
        .bind(me)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE notifications SET is_read = 1 WHERE user_id = ? AND actor_id = ? AND category = 'chat'")
        .bind(me)
        .bind(with)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(lines)
}

pub async fn send_message(pool: &SqlitePool, me: i64, to: i64, text: &str) -> AppResult<(Message, Notification)> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 500 {
        return Err(AppError::bad("Messages are 1 to 500 characters"));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    require_friend(&mut tx, me, to).await?;
    let at = date_time::now();
    sqlx::query("INSERT INTO direct_messages (from_id, to_id, body, created_at) VALUES (?, ?, ?, ?)")
        .bind(me)
        .bind(to)
        .bind(text)
        .bind(&at)
        .execute(&mut *tx)
        .await?;
    // One unread notice for each sender, however many messages they write.
    sqlx::query("DELETE FROM notifications WHERE user_id = ? AND actor_id = ? AND category = 'chat' AND is_read = 0")
        .bind(to)
        .bind(me)
        .execute(&mut *tx)
        .await?;
    let body = format!("New message from {}", name_of(&mut tx, me).await?);
    let notice = notify(&mut tx, to, me, "chat", "message", body, "").await?;
    tx.commit().await?;
    Ok((Message { from: me, text: text.to_string(), at }, notice))
}

/// Opens a private table and tells the friend its code.
pub async fn invite(pool: &SqlitePool, me: i64, to: i64, game: &str) -> AppResult<(String, Notification)> {
    require_friend(&mut *pool.acquire().await?, me, to).await?;
    let title = rules::game(game).ok_or_else(|| AppError::bad("Unknown game"))?.name();
    let id = service::create(pool, me, game, 2, true).await?;
    let mut conn = pool.acquire().await?;
    let code: String = sqlx::query_scalar("SELECT code FROM matches WHERE id = ?")
        .bind(&id)
        .fetch_one(&mut *conn)
        .await?;
    let body = format!("{} invited you to play {title}", name_of(&mut conn, me).await?);
    let notice = notify(&mut conn, to, me, "game", "invite", body, &code).await?;
    Ok((id, notice))
}

async fn missed(conn: &mut SqliteConnection, caller: i64, callee: i64, kind: &str) -> AppResult<Notification> {
    let body = format!("Missed {kind} call from {}", name_of(conn, caller).await?);
    notify(conn, callee, caller, "call", "missed", body, kind).await
}

/// Records a call. A friend who cannot be reached gets it as a missed call.
pub async fn call(
    pool: &SqlitePool,
    hub: &Hub,
    me: i64,
    to: i64,
    kind: &str,
) -> AppResult<(String, Option<Notification>)> {
    if !matches!(kind, "voice" | "video") {
        return Err(AppError::bad("Unknown kind of call"));
    }
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    require_friend(&mut tx, me, to).await?;
    let id = token::random();
    // Someone appearing offline is treated exactly like someone who is away.
    let reachable = hub.is_online(to);
    let now = date_time::now();
    sqlx::query(
        "INSERT INTO calls (id, caller_id, callee_id, kind, status, created_at, ended_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(me)
    .bind(to)
    .bind(kind)
    .bind(if reachable { "ringing" } else { "missed" })
    .bind(&now)
    .bind((!reachable).then_some(&now))
    .execute(&mut *tx)
    .await?;
    let notice = if reachable { None } else { Some(missed(&mut tx, me, to, kind).await?) };
    tx.commit().await?;
    Ok((id, notice))
}

#[derive(sqlx::FromRow)]
struct Call {
    caller_id: i64,
    callee_id: i64,
    kind: String,
    status: String,
}

async fn load_call(conn: &mut SqliteConnection, id: &str, me: i64) -> AppResult<Call> {
    sqlx::query_as(
        "SELECT caller_id, callee_id, kind, status FROM calls WHERE id = ? AND ? IN (caller_id, callee_id)",
    )
    .bind(id)
    .bind(me)
    .fetch_optional(conn)
    .await?
    .ok_or(AppError::NotFound)
}

async fn set_call(conn: &mut SqliteConnection, id: &str, status: &str) -> sqlx::Result<()> {
    let column = if status == "answered" { "answered_at" } else { "ended_at" };
    sqlx::query(&format!("UPDATE calls SET status = ?, {column} = ? WHERE id = ?"))
        .bind(status)
        .bind(date_time::now())
        .bind(id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The person being called accepts or declines. Returns the caller.
pub async fn answer(pool: &SqlitePool, me: i64, id: &str, accept: bool) -> AppResult<i64> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let call = load_call(&mut tx, id, me).await?;
    if call.callee_id != me || call.status != "ringing" {
        return Err(AppError::bad("That call is over"));
    }
    set_call(&mut tx, id, if accept { "answered" } else { "declined" }).await?;
    tx.commit().await?;
    Ok(call.caller_id)
}

/// Either side hangs up. Returns the other person, the new status and any missed-call notice.
pub async fn end(pool: &SqlitePool, me: i64, id: &str) -> AppResult<Option<(i64, &'static str, Option<Notification>)>> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let call = load_call(&mut tx, id, me).await?;
    let status = match call.status.as_str() {
        "ringing" if call.caller_id == me => "missed",
        "ringing" => "declined",
        "answered" => "ended",
        _ => return Ok(None),
    };
    set_call(&mut tx, id, status).await?;
    let notice = if status == "missed" {
        Some(missed(&mut tx, me, call.callee_id, &call.kind).await?)
    } else {
        None
    };
    tx.commit().await?;
    let other = if call.caller_id == me { call.callee_id } else { call.caller_id };
    Ok(Some((other, status, notice)))
}

/// Calls left open by someone who has now gone.
pub async fn open_calls(pool: &SqlitePool, me: i64) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT id FROM calls WHERE status IN ('ringing', 'answered') AND ? IN (caller_id, callee_id)",
    )
    .bind(me)
    .fetch_all(pool)
    .await
}

/// The two people of an answered call, as the call screen needs them.
pub async fn call_room(pool: &SqlitePool, me: i64, id: &str) -> AppResult<Value> {
    let mut conn = pool.acquire().await?;
    let call = load_call(&mut conn, id, me).await?;
    if call.status != "answered" {
        return Err(AppError::bad("That call is over"));
    }
    let mut players = Vec::new();
    for user in [call.caller_id, call.callee_id] {
        players.push(json!({"id": user, "name": name_of(&mut conn, user).await?}));
    }
    Ok(json!({"players": players, "yourId": me}))
}

/// Refuses call setup unless both are the two sides of an answered call.
pub async fn check_signal(pool: &SqlitePool, me: i64, to: i64, id: &str) -> AppResult<()> {
    let call = load_call(&mut *pool.acquire().await?, id, me).await?;
    let pair = [call.caller_id, call.callee_id];
    if me == to || !pair.contains(&to) || call.status != "answered" {
        return Err(AppError::Forbidden("That call is over".into()));
    }
    Ok(())
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CallLine {
    pub other: i64,
    pub name: String,
    pub outgoing: bool,
    pub kind: String,
    pub status: String,
    pub at: String,
    pub seconds: Option<i64>,
}

pub async fn call_history(pool: &SqlitePool, me: i64) -> AppResult<Vec<CallLine>> {
    Ok(sqlx::query_as(
        "SELECT u.id AS other, upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS name, c.caller_id = ?1 AS outgoing, c.kind, c.status, \
         c.created_at AS at, CAST(strftime('%s', c.ended_at) - strftime('%s', c.answered_at) AS INTEGER) AS seconds \
         FROM calls c JOIN users u ON u.id = CASE WHEN c.caller_id = ?1 THEN c.callee_id ELSE c.caller_id END \
         WHERE ?1 IN (c.caller_id, c.callee_id) ORDER BY c.created_at DESC, c.rowid DESC LIMIT ?2",
    )
    .bind(me)
    .bind(HISTORY)
    .fetch_all(pool)
    .await?)
}
