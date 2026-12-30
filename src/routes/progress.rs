use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::{ApiError, AppError},
    middleware::authentication::Visitor,
    services::{achievement, stats, streak},
    utils::filters,
};
use askama::Template;
use axum::{extract::State, response::Html, Json};
use serde_json::{json, Value};

#[derive(Template)]
#[template(path = "pages/progress.html")]
struct ProgressPage {
    ctx: Ctx,
    overview: stats::Overview,
    heatmap: Vec<stats::Day>,
    week_games: i64,
    week_xp: i64,
    month_games: i64,
    month_xp: i64,
    games: Vec<stats::GameCard>,
    milestones: Vec<(i64, bool)>,
    total_games: i64,
    active_days: usize,
    shown_days: usize,
    rate: usize,
    trend_line: String,
    trend_area: String,
    weekdays: Vec<stats::WeekdayBar>,
    best_day: &'static str,
}

#[derive(Template)]
#[template(path = "pages/achievements.html")]
struct AchievementsPage {
    ctx: Ctx,
    achievements: Vec<achievement::Achievement>,
    unlocked_count: usize,
}

/// Sums the last `n` days of an oldest-first list.
fn totals(days: &[stats::Day], n: usize) -> (i64, i64) {
    days.iter().rev().take(n).fold((0, 0), |(g, x), d| (g + d.games, x + d.xp))
}

pub async fn progress(State(state): State<AppState>, v: Visitor) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let overview = stats::overview(&state, user).await?;
    let heatmap = stats::activity(&state, user, stats::calendar_days(&user.timezone, 12)).await?;
    let (week_games, week_xp) = totals(&heatmap, 7);
    let (month_games, month_xp) = totals(&heatmap, 30);
    let milestones =
        streak::MILESTONES.iter().map(|&m| (m, overview.longest_streak >= m)).collect();
    let total_games = heatmap.iter().map(|d| d.games).sum();
    let active_days = heatmap.iter().filter(|d| d.games > 0).count();
    let (trend_line, trend_area) = stats::area_paths(&stats::weekly_games(&heatmap));
    let weekdays = stats::weekday_bars(&heatmap);
    let best_day = weekdays
        .iter()
        .filter(|d| d.games > 0)
        .max_by_key(|d| d.games)
        .map_or("No games yet", |d| d.full);
    render(ProgressPage {
        total_games,
        active_days,
        shown_days: heatmap.len(),
        rate: active_days * 100 / heatmap.len().max(1),
        trend_line,
        trend_area,
        weekdays,
        best_day,
        ctx: Ctx::new(&v, "progress"),
        games: stats::game_cards(&state, Some(user.id)).await?,
        overview,
        heatmap,
        week_games,
        week_xp,
        month_games,
        month_xp,
        milestones,
    })
}

pub async fn achievements(
    State(state): State<AppState>,
    v: Visitor,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let achievements = achievement::list(&state.pool, user.id, &state.levels).await?;
    render(AchievementsPage {
        ctx: Ctx::new(&v, "achievements"),
        unlocked_count: achievements.iter().filter(|a| a.unlocked_at.is_some()).count(),
        achievements,
    })
}

pub async fn api_stats(State(state): State<AppState>, v: Visitor) -> Result<Json<Value>, ApiError> {
    let data = stats::overview(&state, v.require()?).await?;
    Ok(Json(json!({"ok": true, "data": data})))
}

pub async fn api_streak(
    State(state): State<AppState>,
    v: Visitor,
) -> Result<Json<Value>, ApiError> {
    let user = v.require()?;
    let o = stats::overview(&state, user).await?;
    let days = stats::activity(&state, user, 30).await?;
    Ok(Json(json!({"ok": true, "data": {
        "current": o.current_streak, "longest": o.longest_streak,
        "done_today": o.done_today, "days": days,
    }})))
}

pub async fn api_achievements(
    State(state): State<AppState>,
    v: Visitor,
) -> Result<Json<Value>, ApiError> {
    let user = v.require()?;
    let data = achievement::list(&state.pool, user.id, &state.levels).await?;
    Ok(Json(json!({"ok": true, "data": data})))
}
