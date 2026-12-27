//! Read models for the dashboard, progress and profile pages.
use crate::{
    app::AppState,
    errors::AppResult,
    games::DIFFICULTIES,
    models::User,
    repositories::{game_repository, progress_repository},
    services::{level::LevelProgress, streak, unlock},
    utils::date_time,
};
use chrono::{Duration, NaiveDate};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct Overview {
    pub level: LevelProgress,
    pub current_streak: i64,
    pub longest_streak: i64,
    pub games_completed: i64,
    pub play_time_seconds: i64,
    pub play_time: String,
    pub done_today: bool,
    pub next_milestone: Option<i64>,
}

pub async fn overview(state: &AppState, user: &User) -> AppResult<Overview> {
    let s = progress_repository::stats(&state.pool, user.id).await?;
    let today = date_time::today(&user.timezone);
    let last =
        s.last_activity_date.as_deref().and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    let current = streak::visible(last, s.current_streak, today);
    Ok(Overview {
        level: state.levels.progress(s.total_xp),
        current_streak: current,
        longest_streak: s.longest_streak,
        games_completed: s.total_games_completed,
        play_time_seconds: s.total_play_time,
        play_time: date_time::duration_label(s.total_play_time),
        done_today: last == Some(today),
        next_milestone: streak::MILESTONES.into_iter().find(|&m| m > current),
    })
}

#[derive(Debug, Serialize)]
pub struct Day {
    pub date: String,
    pub weekday: String,
    pub games: i64,
    pub xp: i64,
    /// 0 to 4, used for chart and heatmap shading.
    pub level: i64,
    pub percent: i64,
}

/// One entry per day, oldest first, ending today.
pub async fn activity(state: &AppState, user: &User, days: i64) -> AppResult<Vec<Day>> {
    let today = date_time::today(&user.timezone);
    let start = today - Duration::days(days - 1);
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT activity_date, games_completed, xp_earned FROM daily_activity \
         WHERE user_id = ? AND activity_date >= ?",
    )
    .bind(user.id)
    .bind(start.to_string())
    .fetch_all(&state.pool)
    .await?;
    let map: HashMap<String, (i64, i64)> = rows.into_iter().map(|(d, g, x)| (d, (g, x))).collect();
    let max = map.values().map(|v| v.0).max().unwrap_or(0).max(1);
    Ok((0..days)
        .map(|i| {
            let date = start + Duration::days(i);
            let (games, xp) = map.get(&date.to_string()).copied().unwrap_or_default();
            Day {
                date: date.to_string(),
                weekday: date.format("%a").to_string(),
                games,
                xp,
                level: games.min(4),
                percent: games * 100 / max,
            }
        })
        .collect())
}

pub struct Tier {
    pub id: u8,
    pub name: &'static str,
    pub unlocked: bool,
    pub requirement: String,
    pub completed: u32,
    /// Progress toward opening this tier; `need` is 0 unless it is the next one to open.
    pub have: u32,
    pub need: u32,
}

pub struct GameCard {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub skill: String,
    pub difficulty_name: &'static str,
    pub tiers: Vec<Tier>,
    pub completed: u32,
    pub next_goal: String,
    pub next_percent: u32,
    pub locked: bool,
}

/// Catalogue entries with this visitor's progress and lock state.
pub async fn game_cards(state: &AppState, user: Option<i64>) -> AppResult<Vec<GameCard>> {
    let games = game_repository::all(&state.pool).await?;
    let (counts, unlocked) = match user {
        Some(id) => {
            let mut conn = state.pool.acquire().await?;
            let counts = progress_repository::completed_counts(&mut conn, id).await?;
            drop(conn);
            (counts, progress_repository::unlocked(&state.pool, id).await?)
        }
        None => Default::default(),
    };
    Ok(games
        .into_iter()
        .map(|g| {
            let top = unlocked.get(&g.id).copied().unwrap_or(0);
            let done = |d: u8| counts.get(&(g.id, d)).copied().unwrap_or(0);
            let tiers = (0..5u8)
                .map(|d| Tier {
                    id: d,
                    name: DIFFICULTIES[usize::from(d)],
                    unlocked: d <= top,
                    requirement: unlock::requirement(d),
                    completed: done(d),
                    have: if d == top + 1 {
                        done(top).min(unlock::REQUIRED[usize::from(top)])
                    } else {
                        0
                    },
                    need: if d == top + 1 { unlock::REQUIRED[usize::from(top)] } else { 0 },
                })
                .collect();
            let (next_goal, next_percent) = match unlock::REQUIRED.get(usize::from(top)) {
                Some(&need) => (
                    format!(
                        "{}/{need} {} puzzles to unlock {}",
                        done(top).min(need),
                        DIFFICULTIES[usize::from(top)],
                        DIFFICULTIES[usize::from(top) + 1]
                    ),
                    done(top).min(need) * 100 / need,
                ),
                None => ("Every difficulty unlocked".to_string(), 100),
            };
            GameCard {
                locked: user.is_none() && !unlock::GUEST_GAMES.contains(&g.slug.as_str()),
                completed: (0..5).map(done).sum(),
                difficulty_name: DIFFICULTIES[usize::from(top)],
                slug: g.slug,
                name: g.name,
                description: g.description,
                skill: g.skill_category,
                tiers,
                next_goal,
                next_percent,
            }
        })
        .collect())
}

pub struct HistoryItem {
    pub name: String,
    pub slug: String,
    pub difficulty: &'static str,
    pub score: i64,
    pub time: String,
    pub date: String,
}

pub struct Unfinished {
    pub name: String,
    pub slug: String,
    pub difficulty: u8,
    pub difficulty_name: &'static str,
    pub number: u32,
}

pub async fn history(state: &AppState, user: &User) -> AppResult<Vec<HistoryItem>> {
    let rows: Vec<(String, String, u8, i64, i64, String)> = sqlx::query_as(
        "SELECT g.name, g.slug, p.difficulty, s.score, s.time_taken, s.completed_at \
         FROM game_sessions s JOIN puzzles p ON p.id = s.puzzle_id \
         JOIN games g ON g.id = p.game_id WHERE s.user_id = ? AND s.status = 'completed' \
         ORDER BY s.completed_at DESC LIMIT 8",
    )
    .bind(user.id)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, slug, d, score, secs, at)| HistoryItem {
            name,
            slug,
            difficulty: DIFFICULTIES[usize::from(d)],
            score,
            time: date_time::duration_label(secs),
            date: date_time::local_date(date_time::parse(&at), &user.timezone).to_string(),
        })
        .collect())
}

/// Saved games the player can return to.
pub async fn unfinished(state: &AppState, user: i64) -> AppResult<Vec<Unfinished>> {
    let rows: Vec<(String, String, u8, u32)> = sqlx::query_as(
        "SELECT g.name, g.slug, p.difficulty, p.number FROM game_sessions s \
         JOIN puzzles p ON p.id = s.puzzle_id JOIN games g ON g.id = p.game_id \
         WHERE s.user_id = ? AND s.status = 'active' AND p.number <= 10000 \
         ORDER BY s.updated_at DESC LIMIT 4",
    )
    .bind(user)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, slug, difficulty, number)| Unfinished {
            name,
            slug,
            difficulty,
            difficulty_name: DIFFICULTIES[usize::from(difficulty)],
            number,
        })
        .collect())
}

/// Days to show so a `weeks` wide calendar starts on a Monday and ends today.
pub fn calendar_days(timezone: &str, weeks: i64) -> i64 {
    let today = date_time::today(timezone);
    (today - date_time::week_start(today)).num_days() + 1 + (weeks - 1) * 7
}

/// Games per calendar week, for a list that starts on a Monday.
pub fn weekly_games(days: &[Day]) -> Vec<i64> {
    days.chunks(7).map(|week| week.iter().map(|d| d.games).sum()).collect()
}

pub struct WeekdayBar {
    pub label: &'static str,
    pub full: &'static str,
    pub games: i64,
    pub percent: i64,
}

/// Totals by weekday, for a list that starts on a Monday.
pub fn weekday_bars(days: &[Day]) -> Vec<WeekdayBar> {
    const NAMES: [(&str, &str); 7] = [
        ("Mon", "Monday"),
        ("Tue", "Tuesday"),
        ("Wed", "Wednesday"),
        ("Thu", "Thursday"),
        ("Fri", "Friday"),
        ("Sat", "Saturday"),
        ("Sun", "Sunday"),
    ];
    let mut totals = [0; 7];
    for (i, d) in days.iter().enumerate() {
        totals[i % 7] += d.games;
    }
    let max = totals.iter().copied().max().unwrap_or(0).max(1);
    NAMES
        .iter()
        .zip(totals)
        .map(|(&(label, full), games)| WeekdayBar {
            label,
            full,
            games,
            percent: games * 100 / max,
        })
        .collect()
}

/// SVG line and filled area for a 300 by 90 chart.
pub fn area_paths(values: &[i64]) -> (String, String) {
    let max = values.iter().copied().max().unwrap_or(0).max(1) as f64;
    let step = 300.0 / (values.len().max(2) - 1) as f64;
    let line: String = values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let command = if i == 0 { 'M' } else { 'L' };
            format!("{command}{:.1} {:.1} ", i as f64 * step, 82.0 - v as f64 / max * 72.0)
        })
        .collect();
    let area = format!("{line}L300 90 L0 90 Z");
    (line, area)
}

#[cfg(test)]
mod tests {
    #[test]
    fn chart_paths_span_the_viewbox() {
        let (line, area) = super::area_paths(&[0, 2]);
        assert_eq!(line, "M0.0 82.0 L300.0 10.0 ");
        assert!(area.ends_with("L300 90 L0 90 Z"));
    }
}
