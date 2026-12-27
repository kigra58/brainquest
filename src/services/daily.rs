//! Daily challenge assignment. Created on demand, so a new install always has one.
use crate::{
    app::AppState,
    errors::{AppError, AppResult},
    games::DIFFICULTIES,
    models::{Owner, User},
    repositories::game_repository,
    services::{game, xp},
    utils::date_time,
};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Challenge {
    pub date: String,
    pub slug: String,
    pub name: String,
    pub difficulty: u8,
    pub number: u32,
    pub bonus_xp: i64,
    pub completed: bool,
}

impl Challenge {
    pub fn difficulty_name(&self) -> &'static str {
        DIFFICULTIES[usize::from(self.difficulty)]
    }
}

const SELECT: &str = "SELECT u.challenge_date AS date, g.slug, g.name, p.difficulty, p.number, \
    c.bonus_xp, u.reward_claimed AS completed FROM user_daily_challenges u \
    JOIN daily_challenges c ON c.id = u.challenge_id JOIN puzzles p ON p.id = c.puzzle_id \
    JOIN games g ON g.id = p.game_id WHERE u.user_id = ?";

/// Which game is featured, rotating through all nine.
pub fn game_index(date: NaiveDate, games: usize) -> usize {
    date.num_days_from_ce() as usize % games.max(1)
}

pub async fn today(state: &AppState, user: &User) -> AppResult<Challenge> {
    let date = date_time::today(&user.timezone);
    let fetch = format!("{SELECT} AND u.challenge_date = ?");
    if let Some(c) = sqlx::query_as(&fetch)
        .bind(user.id)
        .bind(date.to_string())
        .fetch_optional(&state.pool)
        .await?
    {
        return Ok(c);
    }
    let games = game_repository::all(&state.pool).await?;
    let chosen = games.get(game_index(date, games.len())).ok_or(AppError::NotFound)?;
    let difficulty =
        game::unlocked_difficulty(state, &Owner::User(user.clone()), chosen.id).await?;
    let count = game::engine(&chosen.slug)?.count(difficulty);
    // Generated games get a date-specific puzzle; curated games cycle through their library.
    let number = date.num_days_from_ce() as u32 % count + 1;
    let puzzle = game::ensure_puzzle(state, chosen, difficulty, number).await?;

    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query(
        "INSERT OR IGNORE INTO daily_challenges (challenge_date, puzzle_id, bonus_xp) \
         VALUES (?, ?, ?)",
    )
    .bind(date.to_string())
    .bind(puzzle.id)
    .bind(xp::DAILY_BONUS)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT OR IGNORE INTO user_daily_challenges (user_id, challenge_id, challenge_date) \
         SELECT ?, id, challenge_date FROM daily_challenges \
         WHERE challenge_date = ? AND puzzle_id = ?",
    )
    .bind(user.id)
    .bind(date.to_string())
    .bind(puzzle.id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(sqlx::query_as(&fetch).bind(user.id).bind(date.to_string()).fetch_one(&state.pool).await?)
}

pub async fn history(state: &AppState, user: i64) -> AppResult<Vec<Challenge>> {
    let sql = format!("{SELECT} ORDER BY u.challenge_date DESC LIMIT 14");
    Ok(sqlx::query_as(&sql).bind(user).fetch_all(&state.pool).await?)
}

pub struct WeekDay {
    pub label: String,
    pub done: bool,
    pub is_today: bool,
}

pub async fn week(state: &AppState, user: &User) -> AppResult<Vec<WeekDay>> {
    let today = date_time::today(&user.timezone);
    let monday = date_time::week_start(today);
    let done: Vec<String> = sqlx::query_scalar(
        "SELECT challenge_date FROM user_daily_challenges WHERE user_id = ? \
         AND reward_claimed = 1 AND challenge_date >= ?",
    )
    .bind(user.id)
    .bind(monday.to_string())
    .fetch_all(&state.pool)
    .await?;
    Ok((0..7)
        .map(|i| monday + Duration::days(i))
        .map(|d| WeekDay {
            label: d.format("%a").to_string(),
            done: done.contains(&d.to_string()),
            is_today: d == today,
        })
        .collect())
}
