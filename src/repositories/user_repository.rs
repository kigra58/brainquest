use crate::{models::User, utils::date_time};
use sqlx::SqlitePool;

const COLUMNS: &str =
    "u.id, upper(substr(u.username, 1, 1)) || substr(u.username, 2) AS username, u.email, u.password_hash, u.timezone, u.timezone_changed_at, u.created_at";

pub async fn by_email(pool: &SqlitePool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as(&format!("SELECT {COLUMNS} FROM users u WHERE u.email = ? AND u.is_active = 1"))
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn by_session(pool: &SqlitePool, token_hash: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as(&format!(
        "SELECT {COLUMNS} FROM users u JOIN sessions s ON s.user_id = u.id \
         WHERE s.session_token_hash = ? AND s.expires_at > ? AND u.is_active = 1"
    ))
    .bind(token_hash)
    .bind(date_time::now())
    .fetch_optional(pool)
    .await
}
