use crate::models::UserStats;
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::HashMap;

const STATS: &str = "SELECT total_xp, current_level, current_streak, longest_streak, \
    total_games_completed, total_play_time, perfect_count, speed_count, last_activity_date \
    FROM user_stats WHERE user_id = ?";

pub async fn stats(pool: &SqlitePool, user: i64) -> sqlx::Result<UserStats> {
    Ok(sqlx::query_as(STATS).bind(user).fetch_optional(pool).await?.unwrap_or_default())
}

pub async fn stats_tx(conn: &mut SqliteConnection, user: i64) -> sqlx::Result<UserStats> {
    sqlx::query_as(STATS).bind(user).fetch_one(conn).await
}

/// Distinct completed puzzles per (game, difficulty).
pub async fn completed_counts(
    conn: &mut SqliteConnection,
    user: i64,
) -> sqlx::Result<HashMap<(i64, u8), u32>> {
    let rows: Vec<(i64, u8, u32)> = sqlx::query_as(
        "SELECT p.game_id, p.difficulty, COUNT(*) FROM completed_puzzles c \
         JOIN puzzles p ON p.id = c.puzzle_id WHERE c.user_id = ? GROUP BY 1, 2",
    )
    .bind(user)
    .fetch_all(conn)
    .await?;
    Ok(rows.into_iter().map(|(g, d, n)| ((g, d), n)).collect())
}

pub async fn unlocked(pool: &SqlitePool, user: i64) -> sqlx::Result<HashMap<i64, u8>> {
    let rows: Vec<(i64, u8)> =
        sqlx::query_as("SELECT game_id, unlocked_difficulty FROM user_progress WHERE user_id = ?")
            .bind(user)
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}
