use crate::{
    app::AppState,
    errors::{AppError, AppResult},
    models::User,
    repositories::user_repository,
    utils::{date_time, password, token, validation},
};
use chrono::{Duration, Utc};

/// Verified against when the email is unknown, to keep response timing similar.
const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHQxMjM0NTY$\
                          Zm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyZm9vYmFyMTI";

pub async fn register(
    state: &AppState,
    username: &str,
    email: &str,
    pass: &str,
    tz: &str,
) -> AppResult<i64> {
    let username = validation::username(username)?;
    let email = validation::email(email)?;
    validation::password(pass)?;
    let tz = validation::timezone(tz).unwrap_or(state.config.default_timezone.name());
    let hash = password::hash(pass.to_string()).await?;
    let now = date_time::now();
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let id = sqlx::query(
        "INSERT INTO users (username, email, password_hash, timezone, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(username)
    .bind(&email)
    .bind(hash)
    .bind(tz)
    .bind(&now)
    .bind(&now)
    .execute(&mut *tx)
    .await
    .map_err(|e| match e.as_database_error() {
        Some(d) if d.is_unique_violation() => {
            AppError::Conflict("That email or display name is already taken".into())
        }
        _ => e.into(),
    })?
    .last_insert_rowid();
    sqlx::query("INSERT INTO user_stats (user_id, updated_at) VALUES (?, ?)")
        .bind(id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn set_username(state: &AppState, user: &User, name: &str) -> AppResult<()> {
    let name = validation::username(name)?;
    sqlx::query("UPDATE users SET username = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(date_time::now())
        .bind(user.id)
        .execute(&state.pool)
        .await
        .map_err(|e| match e.as_database_error() {
            Some(d) if d.is_unique_violation() => {
                AppError::Conflict("That display name is already taken".into())
            }
            _ => e.into(),
        })?;
    Ok(())
}

/// Returns the raw session token; only its hash is stored.
pub async fn create_session(state: &AppState, user_id: i64, remember: bool) -> AppResult<String> {
    let raw = token::random();
    let lifetime = if remember { Duration::days(30) } else { Duration::days(1) };
    sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
        .bind(date_time::now())
        .execute(&state.pool)
        .await?;
    sqlx::query(
        "INSERT INTO sessions (user_id, session_token_hash, expires_at, created_at) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(token::hash(&raw))
    .bind(date_time::stamp(Utc::now() + lifetime))
    .bind(date_time::now())
    .execute(&state.pool)
    .await?;
    Ok(raw)
}

pub async fn login(state: &AppState, email: &str, pass: &str, remember: bool) -> AppResult<String> {
    let email = email.trim().to_lowercase();
    if !state.limiter.allow(&format!("login:{email}"), 8, std::time::Duration::from_secs(300)) {
        return Err(AppError::TooManyRequests);
    }
    let user = user_repository::by_email(&state.pool, &email).await?;
    let hash = user.as_ref().map_or(DUMMY_HASH.to_string(), |u| u.password_hash.clone());
    let ok = pass.len() <= 128 && password::verify(pass.to_string(), hash).await;
    match user {
        Some(u) if ok => create_session(state, u.id, remember).await,
        _ => Err(AppError::bad("Email or password is incorrect")),
    }
}

pub async fn logout(state: &AppState, raw_token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE session_token_hash = ?")
        .bind(token::hash(raw_token))
        .execute(&state.pool)
        .await?;
    Ok(())
}

/// Stores a one-hour token. The caller gets no hint whether the address exists.
pub async fn request_reset(state: &AppState, email: &str) -> AppResult<Option<String>> {
    let Some(user) = user_repository::by_email(&state.pool, &email.trim().to_lowercase()).await?
    else {
        return Ok(None);
    };
    let raw = token::random();
    sqlx::query("DELETE FROM password_resets WHERE user_id = ?")
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    sqlx::query(
        "INSERT INTO password_resets (token_hash, user_id, expires_at, created_at) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(token::hash(&raw))
    .bind(user.id)
    .bind(date_time::stamp(Utc::now() + Duration::hours(1)))
    .bind(date_time::now())
    .execute(&state.pool)
    .await?;
    // No mail service is bundled; see README. Links are only printed outside production.
    if state.config.production {
        tracing::warn!("password reset requested but no mail delivery is configured");
    } else {
        tracing::info!("password reset link: {}/reset-password?token={raw}", state.config.base_url);
    }
    Ok(Some(raw))
}

/// Sets a new password and signs the user out everywhere.
async fn set_password(state: &AppState, user_id: i64, pass: &str) -> AppResult<()> {
    validation::password(pass)?;
    let hash = password::hash(pass.to_string()).await?;
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("UPDATE users SET password_hash = ?, updated_at = ? WHERE id = ?")
        .bind(hash)
        .bind(date_time::now())
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    for sql in
        ["DELETE FROM sessions WHERE user_id = ?", "DELETE FROM password_resets WHERE user_id = ?"]
    {
        sqlx::query(sql).bind(user_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn reset_password(state: &AppState, raw: &str, pass: &str) -> AppResult<()> {
    validation::password(pass)?;
    let user_id: Option<i64> = sqlx::query_scalar(
        "DELETE FROM password_resets WHERE token_hash = ? AND expires_at > ? RETURNING user_id",
    )
    .bind(token::hash(raw))
    .bind(date_time::now())
    .fetch_optional(&state.pool)
    .await?;
    let user_id = user_id.ok_or_else(|| AppError::bad("That reset link is invalid or expired"))?;
    set_password(state, user_id, pass).await
}

async fn confirm(user: &User, pass: &str) -> AppResult<()> {
    if pass.len() <= 128 && password::verify(pass.to_string(), user.password_hash.clone()).await {
        Ok(())
    } else {
        Err(AppError::bad("Your current password is incorrect"))
    }
}

/// Returns a fresh session token for the current browser.
pub async fn change_password(
    state: &AppState,
    user: &User,
    current: &str,
    new: &str,
) -> AppResult<String> {
    confirm(user, current).await?;
    set_password(state, user.id, new).await?;
    create_session(state, user.id, true).await
}

pub async fn delete_account(state: &AppState, user: &User, pass: &str) -> AppResult<()> {
    confirm(user, pass).await?;
    sqlx::query("DELETE FROM users WHERE id = ?").bind(user.id).execute(&state.pool).await?;
    Ok(())
}

pub const TIMEZONE_COOLDOWN_DAYS: i64 = 7;

/// Limited to once a week so that hopping timezones cannot manufacture streak days.
pub async fn set_timezone(state: &AppState, user: &User, tz: &str) -> AppResult<()> {
    let tz = validation::timezone(tz)?;
    if tz == user.timezone {
        return Ok(());
    }
    let recent = user
        .timezone_changed_at
        .as_deref()
        .is_some_and(|t| Utc::now() - date_time::parse(t) < Duration::days(TIMEZONE_COOLDOWN_DAYS));
    if recent {
        return Err(AppError::bad("The timezone can be changed once every 7 days"));
    }
    sqlx::query(
        "UPDATE users SET timezone = ?, timezone_changed_at = ?, updated_at = ? WHERE id = ?",
    )
    .bind(tz)
    .bind(date_time::now())
    .bind(date_time::now())
    .bind(user.id)
    .execute(&state.pool)
    .await?;
    Ok(())
}
