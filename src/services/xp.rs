//! The only place XP is granted. Every grant has a key, so it can happen once.
use crate::utils::date_time;
use serde::Serialize;
use sqlx::SqliteConnection;

pub const PERFECT_BONUS: i64 = 15;
pub const FIRST_OF_DAY_BONUS: i64 = 5;
pub const DAILY_BONUS: i64 = 30;
pub const WEEKLY_BONUS: i64 = 75;

pub fn completion_xp(difficulty: u8) -> i64 {
    [5, 10, 20, 35, 50][usize::from(difficulty.min(4))]
}

pub fn after_hints(base: i64, hints: i64, penalty: i64) -> i64 {
    (base - hints.max(0) * penalty.max(0)).max(0)
}

#[derive(Debug, Clone, Serialize)]
pub struct Reward {
    pub label: String,
    pub xp: i64,
}

/// Records the event and adds it to the total. Does nothing if `key` was already granted.
pub async fn grant(
    conn: &mut SqliteConnection,
    user: i64,
    key: &str,
    amount: i64,
    label: &str,
    rewards: &mut Vec<Reward>,
) -> sqlx::Result<()> {
    let inserted = sqlx::query(
        "INSERT OR IGNORE INTO xp_events (user_id, amount, source_key, created_at) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(user)
    .bind(amount)
    .bind(key)
    .bind(date_time::now())
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if inserted == 1 {
        sqlx::query("UPDATE user_stats SET total_xp = total_xp + ? WHERE user_id = ?")
            .bind(amount)
            .bind(user)
            .execute(conn)
            .await?;
        rewards.push(Reward { label: label.to_string(), xp: amount });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewards_match_the_table() {
        assert_eq!([1, 2, 3].map(completion_xp), [10, 20, 35]);
        assert_eq!(after_hints(20, 2, 3), 14);
        assert_eq!(after_hints(5, 9, 3), 0);
    }
}
