//! Achievements are rows in the database: a metric and a threshold.
use crate::{
    repositories::progress_repository,
    services::{level::Levels, xp},
    utils::date_time,
};
use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use std::collections::HashMap;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Achievement {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub description: String,
    pub xp_reward: i64,
    pub metric: String,
    pub threshold: i64,
    pub unlocked_at: Option<String>,
    #[sqlx(skip)]
    pub value: i64,
    #[sqlx(skip)]
    pub percent: i64,
}

const LIST: &str = "SELECT a.id, a.code, a.name, a.description, a.xp_reward, a.metric, \
    a.threshold, u.unlocked_at FROM achievements a \
    LEFT JOIN user_achievements u ON u.achievement_id = a.id AND u.user_id = ? ORDER BY a.id";

async fn metrics(
    conn: &mut SqliteConnection,
    user: i64,
    levels: &Levels,
) -> sqlx::Result<HashMap<&'static str, i64>> {
    let s = progress_repository::stats_tx(conn, user).await?;
    let (game_types, expert): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(DISTINCT p.game_id), COALESCE(SUM(p.difficulty = 4), 0) \
         FROM completed_puzzles c JOIN puzzles p ON p.id = c.puzzle_id WHERE c.user_id = ?",
    )
    .bind(user)
    .fetch_one(conn)
    .await?;
    Ok(HashMap::from([
        ("completed", s.total_games_completed),
        ("streak", s.longest_streak),
        ("perfect", s.perfect_count),
        ("speed", s.speed_count),
        ("game_types", game_types),
        ("expert", expert),
        ("level", levels.progress(s.total_xp).level),
    ]))
}

/// Unlocks everything now earned. Repeats because achievement XP can raise the level.
pub async fn unlock(
    conn: &mut SqliteConnection,
    user: i64,
    levels: &Levels,
    rewards: &mut Vec<xp::Reward>,
) -> sqlx::Result<Vec<String>> {
    let mut names = Vec::new();
    loop {
        let values = metrics(conn, user, levels).await?;
        let list: Vec<Achievement> = sqlx::query_as(LIST).bind(user).fetch_all(&mut *conn).await?;
        let due: Vec<Achievement> = list
            .into_iter()
            .filter(|a| a.unlocked_at.is_none())
            .filter(|a| values.get(a.metric.as_str()).is_some_and(|&v| v >= a.threshold))
            .collect();
        if due.is_empty() {
            return Ok(names);
        }
        for a in due {
            sqlx::query(
                "INSERT OR IGNORE INTO user_achievements (user_id, achievement_id, unlocked_at) \
                 VALUES (?, ?, ?)",
            )
            .bind(user)
            .bind(a.id)
            .bind(date_time::now())
            .execute(&mut *conn)
            .await?;
            let key = format!("achievement:{}", a.code);
            xp::grant(conn, user, &key, a.xp_reward, &a.name, rewards).await?;
            names.push(a.name);
        }
    }
}

pub async fn list(pool: &SqlitePool, user: i64, levels: &Levels) -> sqlx::Result<Vec<Achievement>> {
    let mut conn = pool.acquire().await?;
    let exists: Option<i64> = sqlx::query_scalar("SELECT 1 FROM user_stats WHERE user_id = ?")
        .bind(user)
        .fetch_optional(&mut *conn)
        .await?;
    let values = match exists {
        Some(_) => metrics(&mut conn, user, levels).await?,
        None => HashMap::new(),
    };
    let mut list: Vec<Achievement> = sqlx::query_as(LIST).bind(user).fetch_all(&mut *conn).await?;
    for a in &mut list {
        a.value = values.get(a.metric.as_str()).copied().unwrap_or(0).min(a.threshold);
        if a.unlocked_at.is_some() {
            a.value = a.threshold;
        }
        a.percent = a.value * 100 / a.threshold;
    }
    Ok(list)
}
