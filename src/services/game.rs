//! Starting, saving, validating, hinting and pausing attempts.
use crate::{
    app::AppState,
    errors::{AppError, AppResult},
    games::{self, Check, GameEngine, Hint, Progress, Puzzle, DIFFICULTIES},
    models::{Game, GameSession, Owner, PuzzleRow},
    repositories::{game_repository, progress_repository},
    services::{daily, unlock},
    utils::{date_time, token},
};
use chrono::Utc;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct SessionView {
    pub session_id: String,
    pub difficulty: u8,
    pub difficulty_name: &'static str,
    pub number: u32,
    pub public: Value,
    pub state: Value,
    pub elapsed: i64,
    pub hints: i64,
    pub mistakes: i64,
}

pub fn engine(slug: &str) -> AppResult<&'static dyn GameEngine> {
    games::engine(slug).ok_or(AppError::NotFound)
}

pub async fn game(state: &AppState, slug: &str) -> AppResult<Game> {
    game_repository::by_slug(&state.pool, slug).await?.ok_or(AppError::NotFound)
}

pub fn elapsed(s: &GameSession) -> i64 {
    let end = s.paused_at.as_deref().map_or_else(Utc::now, date_time::parse);
    ((end - date_time::parse(&s.started_at)).num_seconds() - s.paused_seconds).max(0)
}

pub fn load(row: &PuzzleRow) -> AppResult<Puzzle> {
    Ok(serde_json::from_str(&row.puzzle_data)?)
}

/// Returns the stored puzzle, generating and saving it on first use.
pub async fn ensure_puzzle(
    state: &AppState,
    game: &Game,
    difficulty: u8,
    number: u32,
) -> AppResult<PuzzleRow> {
    if let Some(p) = game_repository::puzzle(&state.pool, game.id, difficulty, number).await? {
        return Ok(p);
    }
    let engine = engine(&game.slug)?;
    let puzzle = tokio::task::spawn_blocking(move || engine.generate(difficulty, number))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    sqlx::query(
        "INSERT OR IGNORE INTO puzzles (game_id, difficulty, number, puzzle_data, solution_hash, \
         created_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(game.id)
    .bind(difficulty)
    .bind(number)
    .bind(serde_json::to_string(&puzzle)?)
    .bind(token::hash(&puzzle.secret.to_string()))
    .bind(date_time::now())
    .execute(&state.pool)
    .await?;
    game_repository::puzzle(&state.pool, game.id, difficulty, number)
        .await?
        .ok_or(AppError::NotFound)
}

/// The unfinished puzzle of this tier if any, else the first one not yet completed.
async fn next_number(
    state: &AppState,
    owner: &Owner,
    game: &Game,
    difficulty: u8,
) -> AppResult<u32> {
    let count = engine(&game.slug)?.count(difficulty);
    let active: Option<u32> = sqlx::query_scalar(
        "SELECT p.number FROM game_sessions s JOIN puzzles p ON p.id = s.puzzle_id \
         WHERE s.status = 'active' AND s.user_id IS ? AND s.guest_hash IS ? AND p.game_id = ? \
         AND p.difficulty = ? AND p.number <= 10000 ORDER BY s.updated_at DESC LIMIT 1",
    )
    .bind(owner.user_id())
    .bind(owner.guest_hash())
    .bind(game.id)
    .bind(difficulty)
    .fetch_optional(&state.pool)
    .await?;
    if let Some(n) = active {
        return Ok(n);
    }
    let done: Vec<u32> = sqlx::query_scalar(
        "SELECT p.number FROM game_sessions s JOIN puzzles p ON p.id = s.puzzle_id \
         WHERE s.status = 'completed' AND s.user_id IS ? AND s.guest_hash IS ? AND p.game_id = ? \
         AND p.difficulty = ?",
    )
    .bind(owner.user_id())
    .bind(owner.guest_hash())
    .bind(game.id)
    .bind(difficulty)
    .fetch_all(&state.pool)
    .await?;
    Ok((1..=count.min(10_000)).find(|n| !done.contains(n)).unwrap_or(1))
}

pub async fn unlocked_difficulty(state: &AppState, owner: &Owner, game_id: i64) -> AppResult<u8> {
    Ok(match owner.user_id() {
        Some(id) => progress_repository::unlocked(&state.pool, id)
            .await?
            .get(&game_id)
            .copied()
            .unwrap_or(0),
        None => 0,
    })
}

fn view(engine: &dyn GameEngine, row: &PuzzleRow, s: &GameSession) -> AppResult<SessionView> {
    let progress: Progress = serde_json::from_str(&s.progress)?;
    Ok(SessionView {
        session_id: s.id.clone(),
        difficulty: row.difficulty,
        difficulty_name: DIFFICULTIES[usize::from(row.difficulty)],
        number: row.number,
        public: engine.view(&load(row)?, &progress),
        state: serde_json::from_str(&s.state)?,
        elapsed: elapsed(s),
        hints: s.hints,
        mistakes: s.mistakes,
    })
}

pub struct StartRequest {
    pub difficulty: u8,
    pub number: Option<u32>,
    pub daily: bool,
    pub restart: bool,
}

/// Starts an attempt, or resumes the unfinished one for the same puzzle.
pub async fn start(
    state: &AppState,
    owner: &Owner,
    slug: &str,
    req: StartRequest,
) -> AppResult<SessionView> {
    let game = game(state, slug).await?;
    let engine = engine(slug)?;
    let row = if req.daily {
        let Owner::User(user) = owner else { return Err(AppError::Unauthorized) };
        let challenge = daily::today(state, user).await?;
        if challenge.slug != slug {
            return Err(AppError::bad("Today's challenge is a different game"));
        }
        ensure_puzzle(state, &game, challenge.difficulty, challenge.number).await?
    } else {
        if req.difficulty > 4 {
            return Err(AppError::bad("Unknown difficulty"));
        }
        if owner.user_id().is_none() && !unlock::GUEST_GAMES.contains(&slug) {
            return Err(AppError::Unauthorized);
        }
        if req.difficulty > unlocked_difficulty(state, owner, game.id).await? {
            return Err(AppError::Forbidden(unlock::requirement(req.difficulty)));
        }
        let number = match req.number {
            Some(n) if (1..=engine.count(req.difficulty).min(10_000)).contains(&n) => n,
            Some(_) => return Err(AppError::bad("No such puzzle")),
            None => next_number(state, owner, &game, req.difficulty).await?,
        };
        ensure_puzzle(state, &game, req.difficulty, number).await?
    };

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let now = date_time::now();
    if req.restart {
        sqlx::query(
            "DELETE FROM game_sessions WHERE puzzle_id = ? AND user_id IS ? AND guest_hash IS ? \
             AND status = 'active'",
        )
        .bind(row.id)
        .bind(owner.user_id())
        .bind(owner.guest_hash())
        .execute(&mut *tx)
        .await?;
    }
    let session = match game_repository::active_session(&mut tx, row.id, owner).await? {
        Some(mut s) => {
            if s.paused_at.is_some() {
                s.paused_seconds += resume_gap(&s);
                s.paused_at = None;
                sqlx::query(
                    "UPDATE game_sessions SET paused_at = NULL, paused_seconds = ? WHERE id = ?",
                )
                .bind(s.paused_seconds)
                .bind(&s.id)
                .execute(&mut *tx)
                .await?;
            }
            s
        }
        None => {
            sqlx::query(
                "INSERT INTO game_sessions (id, user_id, guest_hash, puzzle_id, started_at, \
                 updated_at) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(token::random())
            .bind(owner.user_id())
            .bind(owner.guest_hash())
            .bind(row.id)
            .bind(&now)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
            game_repository::active_session(&mut tx, row.id, owner)
                .await?
                .ok_or(AppError::NotFound)?
        }
    };
    tx.commit().await?;
    view(engine, &row, &session)
}

fn resume_gap(s: &GameSession) -> i64 {
    s.paused_at.as_deref().map_or(0, |p| (Utc::now() - date_time::parse(p)).num_seconds().max(0))
}

/// Loads an attempt that is still open, or explains why it cannot be changed.
pub async fn open_session(
    conn: &mut sqlx::SqliteConnection,
    id: &str,
    owner: &Owner,
    slug: &str,
) -> AppResult<GameSession> {
    let s = game_repository::session(conn, id, owner, slug).await?.ok_or(AppError::NotFound)?;
    if s.status != "active" {
        return Err(AppError::Conflict("This puzzle attempt is already completed".into()));
    }
    Ok(s)
}

#[derive(Serialize)]
pub struct ValidateResult {
    #[serde(flatten)]
    pub check: Check,
    pub public: Value,
    pub total_mistakes: i64,
}

pub async fn validate(
    state: &AppState,
    owner: &Owner,
    slug: &str,
    id: &str,
    board: &Value,
) -> AppResult<ValidateResult> {
    let engine = engine(slug)?;
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let s = open_session(&mut tx, id, owner, slug).await?;
    let puzzle = load(&game_repository::puzzle_by_id(&mut tx, s.puzzle_id).await?)?;
    let mut progress: Progress = serde_json::from_str(&s.progress)?;
    let prev: Value = serde_json::from_str(&s.state)?;
    let check = engine.check(&puzzle, &mut progress, &prev, board)?;
    let saved = if engine.saves_state() { board } else { &prev };
    let mistakes = s.mistakes + i64::from(check.mistakes);
    sqlx::query(
        "UPDATE game_sessions SET state = ?, progress = ?, mistakes = ?, paused_at = NULL, \
         paused_seconds = ?, updated_at = ? WHERE id = ?",
    )
    .bind(saved.to_string())
    .bind(serde_json::to_string(&progress)?)
    .bind(mistakes)
    .bind(s.paused_seconds + resume_gap(&s))
    .bind(date_time::now())
    .bind(&s.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ValidateResult { check, public: engine.view(&puzzle, &progress), total_mistakes: mistakes })
}

#[derive(Serialize)]
pub struct HintResult {
    #[serde(flatten)]
    pub hint: Hint,
    pub hints_used: i64,
}

pub async fn hint(
    state: &AppState,
    owner: &Owner,
    slug: &str,
    id: &str,
    board: &Value,
) -> AppResult<HintResult> {
    let engine = engine(slug)?;
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let s = open_session(&mut tx, id, owner, slug).await?;
    let puzzle = load(&game_repository::puzzle_by_id(&mut tx, s.puzzle_id).await?)?;
    let mut progress: Progress = serde_json::from_str(&s.progress)?;
    let hint = engine.hint(&puzzle, &mut progress, board)?;
    sqlx::query("UPDATE game_sessions SET hints = hints + 1, progress = ? WHERE id = ?")
        .bind(serde_json::to_string(&progress)?)
        .bind(&s.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(HintResult { hint, hints_used: s.hints + 1 })
}

pub async fn set_paused(
    state: &AppState,
    owner: &Owner,
    slug: &str,
    id: &str,
    paused: bool,
) -> AppResult<i64> {
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut s = open_session(&mut tx, id, owner, slug).await?;
    if paused && s.paused_at.is_none() {
        s.paused_at = Some(date_time::now());
    } else if !paused && s.paused_at.is_some() {
        s.paused_seconds += resume_gap(&s);
        s.paused_at = None;
    }
    sqlx::query("UPDATE game_sessions SET paused_at = ?, paused_seconds = ? WHERE id = ?")
        .bind(&s.paused_at)
        .bind(s.paused_seconds)
        .bind(&s.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(elapsed(&s))
}
