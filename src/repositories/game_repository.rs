use crate::models::{Game, GameSession, Owner, PuzzleRow};
use sqlx::{SqliteConnection, SqlitePool};

const SESSION: &str = "id, puzzle_id, status, state, progress, mistakes, hints, paused_at, \
                       paused_seconds, started_at";

pub async fn all(pool: &SqlitePool) -> sqlx::Result<Vec<Game>> {
    sqlx::query_as(
        "SELECT id, slug, name, description, skill_category FROM games \
         WHERE is_active = 1 ORDER BY id",
    )
    .fetch_all(pool)
    .await
}

pub async fn by_slug(pool: &SqlitePool, slug: &str) -> sqlx::Result<Option<Game>> {
    sqlx::query_as(
        "SELECT id, slug, name, description, skill_category FROM games \
         WHERE slug = ? AND is_active = 1",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await
}

pub async fn puzzle(
    pool: &SqlitePool,
    game: i64,
    difficulty: u8,
    number: u32,
) -> sqlx::Result<Option<PuzzleRow>> {
    sqlx::query_as(
        "SELECT id, game_id, difficulty, number, puzzle_data FROM puzzles \
         WHERE game_id = ? AND difficulty = ? AND number = ?",
    )
    .bind(game)
    .bind(difficulty)
    .bind(number)
    .fetch_optional(pool)
    .await
}

pub async fn puzzle_by_id(conn: &mut SqliteConnection, id: i64) -> sqlx::Result<PuzzleRow> {
    sqlx::query_as("SELECT id, game_id, difficulty, number, puzzle_data FROM puzzles WHERE id = ?")
        .bind(id)
        .fetch_one(conn)
        .await
}

/// A session is only visible to whoever started it, and only under its own game.
pub async fn session(
    conn: &mut SqliteConnection,
    id: &str,
    owner: &Owner,
    slug: &str,
) -> sqlx::Result<Option<GameSession>> {
    sqlx::query_as(&format!(
        "SELECT {SESSION} FROM game_sessions WHERE id = ? AND user_id IS ? AND guest_hash IS ? \
         AND puzzle_id IN (SELECT p.id FROM puzzles p JOIN games g ON g.id = p.game_id \
         WHERE g.slug = ?)"
    ))
    .bind(id)
    .bind(owner.user_id())
    .bind(owner.guest_hash())
    .bind(slug)
    .fetch_optional(conn)
    .await
}

pub async fn active_session(
    conn: &mut SqliteConnection,
    puzzle: i64,
    owner: &Owner,
) -> sqlx::Result<Option<GameSession>> {
    sqlx::query_as(&format!(
        "SELECT {SESSION} FROM game_sessions WHERE puzzle_id = ? AND user_id IS ? \
         AND guest_hash IS ? AND status = 'active'"
    ))
    .bind(puzzle)
    .bind(owner.user_id())
    .bind(owner.guest_hash())
    .fetch_optional(conn)
    .await
}
