use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::AppError,
    middleware::authentication::Visitor,
    services::{achievement, daily, stats},
    utils::{date_time, filters},
};
use askama::Template;
use axum::{extract::State, response::Html};
use chrono::Utc;

#[derive(Template)]
#[template(path = "pages/home.html")]
struct HomePage {
    ctx: Ctx,
    games: Vec<stats::GameCard>,
    featured: String,
}

#[derive(Template)]
#[template(path = "pages/dashboard.html")]
struct DashboardPage {
    ctx: Ctx,
    overview: stats::Overview,
    week: Vec<stats::Day>,
    heatmap: Vec<stats::Day>,
    challenge: daily::Challenge,
    games: Vec<stats::GameCard>,
    history: Vec<stats::HistoryItem>,
    unfinished: Vec<stats::Unfinished>,
    achievements: Vec<achievement::Achievement>,
    unlocked_count: usize,
    achievement_total: usize,
}

#[derive(Template)]
#[template(path = "pages/daily.html")]
struct DailyPage {
    ctx: Ctx,
    challenge: daily::Challenge,
    expires_in: String,
    week: Vec<daily::WeekDay>,
    week_done: usize,
    history: Vec<daily::Challenge>,
}

pub async fn home(State(state): State<AppState>, v: Visitor) -> Result<Html<String>, AppError> {
    let games = stats::game_cards(&state, v.user.as_ref().map(|u| u.id)).await?;
    let today = date_time::today(state.config.default_timezone.name());
    let featured = games
        .get(daily::game_index(today, games.len()))
        .map(|g| g.name.clone())
        .unwrap_or_default();
    render(HomePage { ctx: Ctx::new(&v, "home"), games, featured })
}

pub async fn dashboard(
    State(state): State<AppState>,
    v: Visitor,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let challenge = daily::today(&state, user).await?;
    let all = achievement::list(&state.pool, user.id, &state.levels).await?;
    let achievement_total = all.len();
    let unlocked_count = all.iter().filter(|a| a.unlocked_at.is_some()).count();
    let mut next: Vec<_> = all.into_iter().filter(|a| a.unlocked_at.is_none()).collect();
    next.sort_by_key(|a| -a.percent);
    next.truncate(3);
    // Recommend the games this player has tried least.
    let mut games = stats::game_cards(&state, Some(user.id)).await?;
    games.sort_by_key(|g| g.completed);
    games.truncate(3);
    render(DashboardPage {
        ctx: Ctx::new(&v, "dashboard"),
        overview: stats::overview(&state, user).await?,
        week: stats::activity(&state, user, 7).await?,
        heatmap: stats::activity(&state, user, stats::calendar_days(&user.timezone, 12)).await?,
        challenge,
        games,
        history: stats::history(&state, user).await?,
        unfinished: stats::unfinished(&state, user.id).await?,
        achievements: next,
        unlocked_count,
        achievement_total,
    })
}

pub async fn daily_challenge(
    State(state): State<AppState>,
    v: Visitor,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let challenge = daily::today(&state, user).await?;
    let week = daily::week(&state, user).await?;
    let now =
        Utc::now().with_timezone(&user.timezone.parse::<chrono_tz::Tz>().unwrap_or(chrono_tz::UTC));
    let seconds = 86_400 - i64::from(chrono::Timelike::num_seconds_from_midnight(&now.time()));
    render(DailyPage {
        ctx: Ctx::new(&v, "daily"),
        challenge,
        expires_in: date_time::duration_label(seconds / 60 * 60),
        week_done: week.iter().filter(|d| d.done).count(),
        week,
        history: daily::history(&state, user.id).await?,
    })
}
