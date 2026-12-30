//! Rankings come from the server-written XP ledger only.
use crate::{app::AppState, errors::AppResult, utils::date_time};
use chrono::{Datelike, NaiveDate, Utc};
use serde::Serialize;

pub const PERIODS: [(&str, &str); 4] =
    [("daily", "Today"), ("weekly", "This week"), ("monthly", "This month"), ("all", "All time")];

#[derive(Debug, Serialize)]
pub struct Entry {
    pub rank: usize,
    pub name: String,
    pub xp: i64,
    pub you: bool,
}

/// Periods are measured in UTC so that everyone competes over the same window.
fn since(period: &str) -> String {
    let today = Utc::now().date_naive();
    let start = match period {
        "daily" => today,
        "weekly" => date_time::week_start(today),
        "monthly" => today.with_day(1).unwrap_or(today),
        _ => NaiveDate::default(),
    };
    format!("{start}T00:00:00Z")
}

pub async fn top(state: &AppState, period: &str, viewer: i64) -> AppResult<Vec<Entry>> {
    let rows: Vec<(i64, i64, String, i64)> = sqlx::query_as(
        "SELECT rank, id, username, xp FROM (\
           SELECT u.id, upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS username, SUM(e.amount) AS xp, \
                  RANK() OVER (ORDER BY SUM(e.amount) DESC) AS rank \
           FROM xp_events e JOIN users u ON u.id = e.user_id \
           WHERE e.created_at >= ? AND u.is_active = 1 GROUP BY u.id HAVING SUM(e.amount) > 0) \
         WHERE rank <= 50 OR id = ? ORDER BY rank, username LIMIT 60",
    )
    .bind(since(period))
    .bind(viewer)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(rank, id, name, xp)| Entry { rank: rank as usize, name, xp, you: id == viewer })
        .collect())
}
