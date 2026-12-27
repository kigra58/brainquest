use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::{ApiError, AppError},
    middleware::authentication::Visitor,
    services::leaderboard::{self, Entry, PERIODS},
};
use askama::Template;
use axum::{
    extract::{Query, State},
    response::Html,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Template)]
#[template(path = "pages/leaderboard.html")]
struct LeaderboardPage {
    ctx: Ctx,
    period: &'static str,
    periods: [(&'static str, &'static str); 4],
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
pub struct PeriodQuery {
    #[serde(default)]
    period: String,
}

fn period_of(q: &PeriodQuery) -> &'static str {
    PERIODS.iter().find(|p| p.0 == q.period).map_or("weekly", |p| p.0)
}

pub async fn page(
    State(state): State<AppState>,
    v: Visitor,
    Query(q): Query<PeriodQuery>,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let period = period_of(&q);
    let entries = leaderboard::top(&state, period, user.id).await?;
    render(LeaderboardPage { ctx: Ctx::new(&v, "leaderboard"), period, periods: PERIODS, entries })
}

pub async fn api(
    State(state): State<AppState>,
    v: Visitor,
    Query(q): Query<PeriodQuery>,
) -> Result<Json<Value>, ApiError> {
    let user = v.require()?;
    let period = period_of(&q);
    let entries = leaderboard::top(&state, period, user.id).await?;
    Ok(Json(json!({"ok": true, "data": {"period": period, "entries": entries}})))
}
