//! Completion: the single transaction that awards XP, streaks, unlocks and achievements.
use crate::{
    app::AppState,
    errors::{AppError, AppResult},
    games::{Progress, DIFFICULTIES},
    models::{Owner, PuzzleRow, User},
    repositories::{game_repository, progress_repository},
    services::{achievement, game, streak, unlock, xp},
    utils::date_time,
};
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use serde_json::Value;
use sqlx::SqliteConnection;

pub const TARGET_SECONDS: [i64; 5] = [60, 120, 240, 420, 600];

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub score: i64,
    pub time_taken: i64,
    pub mistakes: i64,
    pub hints: i64,
    pub xp_earned: i64,
    pub rewards: Vec<xp::Reward>,
    pub level: Option<i64>,
    pub level_up: bool,
    pub streak: i64,
    pub achievements: Vec<String>,
    pub unlocked: Option<String>,
    pub replay: bool,
    pub guest: bool,
    pub number: u32,
    pub difficulty: u8,
}

fn score(difficulty: u8, mistakes: i64, hints: i64, seconds: i64, points: i64) -> i64 {
    let d = usize::from(difficulty);
    let base = 100 * (i64::from(difficulty) + 1);
    let speed = (TARGET_SECONDS[d] - seconds).max(0) * base / (TARGET_SECONDS[d] * 2);
    (base + speed + points - 15 * mistakes - 25 * hints).max(10)
}

pub async fn complete(
    state: &AppState,
    owner: &Owner,
    slug: &str,
    id: &str,
    board: &Value,
) -> AppResult<Summary> {
    let engine = game::engine(slug)?;
    let mut tx = state.pool.begin_with("BEGIN IMMEDIATE").await?;
    let s = game::open_session(&mut tx, id, owner, slug).await?;
    let row = game_repository::puzzle_by_id(&mut tx, s.puzzle_id).await?;
    let puzzle = game::load(&row)?;
    let mut progress: Progress = serde_json::from_str(&s.progress)?;
    let mut mistakes = s.mistakes;
    let solved = if engine.saves_state() {
        let prev: Value = serde_json::from_str(&s.state)?;
        let check = engine.check(&puzzle, &mut progress, &prev, board)?;
        mistakes += i64::from(check.mistakes);
        check.solved
    } else {
        progress.solved
    };
    if !solved {
        return Err(AppError::bad("The puzzle is not solved yet"));
    }
    let seconds = game::elapsed(&s);
    let mut summary = Summary {
        score: score(row.difficulty, mistakes, s.hints, seconds, progress.points),
        time_taken: seconds,
        mistakes,
        hints: s.hints,
        guest: owner.user_id().is_none(),
        number: row.number,
        difficulty: row.difficulty,
        ..Summary::default()
    };
    // The status guard makes a second completion of the same attempt impossible.
    let changed = sqlx::query(
        "UPDATE game_sessions SET status = 'completed', score = ?, mistakes = ?, time_taken = ?, \
         completed_at = ?, updated_at = ? WHERE id = ? AND status = 'active'",
    )
    .bind(summary.score)
    .bind(mistakes)
    .bind(seconds)
    .bind(date_time::now())
    .bind(date_time::now())
    .bind(&s.id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if changed != 1 {
        return Err(AppError::Conflict("This puzzle attempt is already completed".into()));
    }
    if let Owner::User(user) = owner {
        reward(state, &mut tx, user, &row, &mut summary).await?;
    }
    tx.commit().await?;
    Ok(summary)
}

async fn reward(
    state: &AppState,
    conn: &mut SqliteConnection,
    user: &User,
    row: &PuzzleRow,
    summary: &mut Summary,
) -> AppResult<()> {
    let before = progress_repository::stats_tx(conn, user.id).await?;
    let today = date_time::today(&user.timezone);
    let day = today.to_string();
    let perfect = summary.mistakes == 0 && summary.hints == 0;
    let first_time = sqlx::query(
        "INSERT OR IGNORE INTO completed_puzzles (user_id, puzzle_id, completed_at) \
         VALUES (?, ?, ?)",
    )
    .bind(user.id)
    .bind(row.id)
    .bind(date_time::now())
    .execute(&mut *conn)
    .await?
    .rows_affected()
        == 1;
    summary.replay = !first_time;
    let mut rewards = Vec::new();

    if first_time {
        let base = xp::completion_xp(row.difficulty);
        let amount = xp::after_hints(base, summary.hints, state.config.hint_penalty_xp);
        let label = format!("{} puzzle", DIFFICULTIES[usize::from(row.difficulty)]);
        xp::grant(conn, user.id, &format!("puzzle:{}", row.id), amount, &label, &mut rewards)
            .await?;
        if perfect {
            let key = format!("perfect:{}", row.id);
            xp::grant(conn, user.id, &key, xp::PERFECT_BONUS, "Perfect solve", &mut rewards)
                .await?;
        }
        let key = format!("firstday:{day}");
        xp::grant(conn, user.id, &key, xp::FIRST_OF_DAY_BONUS, "First game today", &mut rewards)
            .await?;
    }
    claim_daily(conn, user, row, today, &mut rewards).await?;

    let last = before
        .last_activity_date
        .as_deref()
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    let next = streak::advance(last, before.current_streak, before.longest_streak, today);
    for m in streak::MILESTONES {
        if next.current >= m {
            let (key, label) = (format!("streak:{m}"), format!("{m}-day streak"));
            xp::grant(conn, user.id, &key, m * 5, &label, &mut rewards).await?;
        }
    }
    summary.streak = next.current;
    sqlx::query(
        "UPDATE user_stats SET current_streak = ?, longest_streak = ?, last_activity_date = ?, \
         total_games_completed = total_games_completed + ?, total_play_time = total_play_time + ?, \
         perfect_count = perfect_count + ?, speed_count = speed_count + ?, updated_at = ? \
         WHERE user_id = ?",
    )
    .bind(next.current)
    .bind(next.longest)
    .bind(next.last.to_string())
    .bind(first_time)
    .bind(summary.time_taken)
    .bind(first_time && perfect)
    .bind(
        first_time
            && summary.hints == 0
            && summary.time_taken <= TARGET_SECONDS[usize::from(row.difficulty)],
    )
    .bind(date_time::now())
    .bind(user.id)
    .execute(&mut *conn)
    .await?;

    summary.achievements = achievement::unlock(conn, user.id, &state.levels, &mut rewards).await?;
    let earned: i64 = rewards.iter().map(|r| r.xp).sum();
    update_game_progress(conn, user.id, row, first_time, earned, summary).await?;

    sqlx::query(
        "INSERT INTO daily_activity (user_id, activity_date, games_completed, xp_earned) \
         VALUES (?, ?, 1, ?) ON CONFLICT (user_id, activity_date) DO UPDATE SET \
         games_completed = games_completed + 1, xp_earned = xp_earned + excluded.xp_earned",
    )
    .bind(user.id)
    .bind(&day)
    .bind(earned)
    .execute(&mut *conn)
    .await?;

    let after = progress_repository::stats_tx(conn, user.id).await?;
    let level = state.levels.progress(after.total_xp).level;
    summary.level_up = level > state.levels.progress(before.total_xp).level;
    summary.level = Some(level);
    sqlx::query("UPDATE user_stats SET current_level = ? WHERE user_id = ?")
        .bind(level)
        .bind(user.id)
        .execute(conn)
        .await?;
    summary.xp_earned = earned;
    summary.rewards = rewards;
    Ok(())
}

/// Pays the daily bonus once, and the weekly bonus after five dailies in one week.
async fn claim_daily(
    conn: &mut SqliteConnection,
    user: &User,
    row: &PuzzleRow,
    today: NaiveDate,
    rewards: &mut Vec<xp::Reward>,
) -> sqlx::Result<()> {
    let claimed: Option<i64> = sqlx::query_scalar(
        "UPDATE user_daily_challenges SET completed_at = ?, reward_claimed = 1 \
         WHERE user_id = ? AND challenge_date = ? AND reward_claimed = 0 AND challenge_id IN \
         (SELECT id FROM daily_challenges WHERE puzzle_id = ?) RETURNING challenge_id",
    )
    .bind(date_time::now())
    .bind(user.id)
    .bind(today.to_string())
    .bind(row.id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(challenge) = claimed else { return Ok(()) };
    let bonus: i64 = sqlx::query_scalar("SELECT bonus_xp FROM daily_challenges WHERE id = ?")
        .bind(challenge)
        .fetch_one(&mut *conn)
        .await?;
    xp::grant(conn, user.id, &format!("daily:{today}"), bonus, "Daily challenge", rewards).await?;
    let monday = date_time::week_start(today);
    let done: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_daily_challenges WHERE user_id = ? AND reward_claimed = 1 \
         AND challenge_date BETWEEN ? AND ?",
    )
    .bind(user.id)
    .bind(monday.to_string())
    .bind((monday + Duration::days(6)).to_string())
    .fetch_one(&mut *conn)
    .await?;
    if done >= 5 {
        let key = format!("weekly:{monday}");
        xp::grant(conn, user.id, &key, xp::WEEKLY_BONUS, "Weekly collection", rewards).await?;
    }
    Ok(())
}

async fn update_game_progress(
    conn: &mut SqliteConnection,
    user: i64,
    row: &PuzzleRow,
    first_time: bool,
    earned: i64,
    summary: &mut Summary,
) -> sqlx::Result<()> {
    let counts = progress_repository::completed_counts(conn, user).await?;
    let per_tier = [0, 1, 2, 3, 4].map(|d| counts.get(&(row.game_id, d)).copied().unwrap_or(0));
    let previous: u8 = sqlx::query_scalar(
        "SELECT unlocked_difficulty FROM user_progress WHERE user_id = ? AND game_id = ?",
    )
    .bind(user)
    .bind(row.game_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or(0);
    let unlocked = previous.max(unlock::highest_unlocked(per_tier));
    if unlocked > previous {
        summary.unlocked = Some(DIFFICULTIES[usize::from(unlocked)].to_string());
    }
    sqlx::query(
        "INSERT INTO user_progress (user_id, game_id, current_level, unlocked_difficulty, \
         completed_count, total_xp, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?) \
         ON CONFLICT (user_id, game_id) DO UPDATE SET current_level = excluded.current_level, \
         unlocked_difficulty = excluded.unlocked_difficulty, \
         completed_count = completed_count + excluded.completed_count, \
         total_xp = total_xp + excluded.total_xp, updated_at = excluded.updated_at",
    )
    .bind(user)
    .bind(row.game_id)
    .bind(unlocked + 1)
    .bind(unlocked)
    .bind(first_time)
    .bind(earned)
    .bind(date_time::now())
    .execute(conn)
    .await?;
    Ok(())
}
