use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::{str::FromStr, time::Duration};

/// Opens the pool (WAL, foreign keys on) and applies pending migrations.
pub async fn connect(url: &str) -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let in_memory = url.contains(":memory:");
    if let Some(path) = url.strip_prefix("sqlite://").filter(|_| !in_memory) {
        if let Some(dir) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(dir)?;
        }
    }
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let mut pool = SqlitePoolOptions::new().max_connections(8);
    if in_memory {
        // Each in-memory connection is its own database, so keep exactly one alive.
        pool = pool.max_connections(1).idle_timeout(None).max_lifetime(None);
    }
    let pool = pool.connect_with(options).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}
