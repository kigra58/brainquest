use serde::Serialize;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub timezone: String,
    pub timezone_changed_at: Option<String>,
    pub created_at: String,
}

/// Whoever a game attempt belongs to.
#[derive(Debug, Clone)]
pub enum Owner {
    User(User),
    Guest(String),
}

impl Owner {
    pub fn user_id(&self) -> Option<i64> {
        match self {
            Self::User(u) => Some(u.id),
            Self::Guest(_) => None,
        }
    }

    pub fn guest_hash(&self) -> Option<&str> {
        match self {
            Self::User(_) => None,
            Self::Guest(h) => Some(h),
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Game {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub skill_category: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PuzzleRow {
    pub id: i64,
    pub game_id: i64,
    pub difficulty: u8,
    pub number: u32,
    pub puzzle_data: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GameSession {
    pub id: String,
    pub puzzle_id: i64,
    pub status: String,
    pub state: String,
    pub progress: String,
    pub mistakes: i64,
    pub hints: i64,
    pub paused_at: Option<String>,
    pub paused_seconds: i64,
    pub started_at: String,
}

#[derive(Debug, Clone, Default, Serialize, sqlx::FromRow)]
pub struct UserStats {
    pub total_xp: i64,
    pub current_level: i64,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub total_games_completed: i64,
    pub total_play_time: i64,
    pub perfect_count: i64,
    pub speed_count: i64,
    pub last_activity_date: Option<String>,
}
