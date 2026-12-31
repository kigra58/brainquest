use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::{ApiError, AppError},
    games::DIFFICULTIES,
    middleware::authentication::Visitor,
    services::{daily, game, progress as completion, stats},
};
use askama::Template;
use axum::{
    extract::{Path, Query, State},
    response::Html,
    Json,
};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};

#[derive(Template)]
#[template(path = "pages/game_catalog.html")]
struct CatalogPage {
    ctx: Ctx,
    games: Vec<stats::GameCard>,
    /// Today's challenge; guests have none.
    challenge: Option<daily::Challenge>,
}

#[derive(Template)]
#[template(path = "pages/game_detail.html")]
struct GamePage {
    ctx: Ctx,
    game: stats::GameCard,
    instructions: &'static [&'static str],
    difficulty: u8,
    number: u32,
    daily: bool,
    playable: bool,
}

pub async fn catalog(State(state): State<AppState>, v: Visitor) -> Result<Html<String>, AppError> {
    let games = stats::game_cards(&state, v.user.as_ref().map(|u| u.id)).await?;
    let challenge = match &v.user {
        Some(user) => Some(daily::today(&state, user).await?),
        None => None,
    };
    render(CatalogPage { ctx: Ctx::new(&v, "games"), games, challenge })
}

#[derive(Deserialize)]
pub struct DetailQuery {
    difficulty: Option<u8>,
    number: Option<u32>,
    daily: Option<u8>,
}

pub async fn detail(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    Query(q): Query<DetailQuery>,
) -> Result<Html<String>, AppError> {
    let engine = game::engine(&slug)?;
    let card = stats::game_cards(&state, v.user.as_ref().map(|u| u.id))
        .await?
        .into_iter()
        .find(|g| g.slug == slug)
        .ok_or(AppError::NotFound)?;
    // Default to the highest tier the player has opened.
    let highest = card.tiers.iter().filter(|t| t.unlocked).map(|t| t.id).max().unwrap_or(0);
    let difficulty = q.difficulty.unwrap_or(highest).min(4);
    let daily = q.daily == Some(1) && v.user.is_some();
    let playable = !card.locked && (daily || difficulty <= highest);
    render(GamePage {
        ctx: Ctx::new(&v, "games"),
        instructions: engine.instructions(),
        difficulty,
        number: q.number.unwrap_or(0),
        daily,
        playable,
        game: card,
    })
}

fn body<T: DeserializeOwned>(raw: &str) -> Result<T, ApiError> {
    serde_json::from_str(raw).map_err(|_| ApiError(AppError::bad("Invalid request body")))
}

fn ok<T: serde::Serialize>(data: T) -> Json<Value> {
    Json(json!({"ok": true, "data": data}))
}

#[derive(Deserialize)]
struct StartBody {
    #[serde(default)]
    difficulty: u8,
    number: Option<u32>,
    #[serde(default)]
    daily: bool,
    #[serde(default)]
    restart: bool,
}

pub async fn start(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    raw: String,
) -> Result<Json<Value>, ApiError> {
    let b: StartBody = body(&raw)?;
    let request = game::StartRequest {
        difficulty: b.difficulty,
        number: b.number,
        daily: b.daily,
        restart: b.restart,
    };
    Ok(ok(game::start(&state, &v.owner(), &slug, request).await?))
}

#[derive(Deserialize)]
struct PlayBody {
    session_id: String,
    #[serde(default)]
    state: Value,
    #[serde(default)]
    paused: bool,
}

pub async fn validate(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    raw: String,
) -> Result<Json<Value>, ApiError> {
    let b: PlayBody = body(&raw)?;
    Ok(ok(game::validate(&state, &v.owner(), &slug, &b.session_id, &b.state).await?))
}

pub async fn hint(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    raw: String,
) -> Result<Json<Value>, ApiError> {
    let b: PlayBody = body(&raw)?;
    Ok(ok(game::hint(&state, &v.owner(), &slug, &b.session_id, &b.state).await?))
}

pub async fn complete(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    raw: String,
) -> Result<Json<Value>, ApiError> {
    let b: PlayBody = body(&raw)?;
    let summary = completion::complete(&state, &v.owner(), &slug, &b.session_id, &b.state).await?;
    Ok(ok(summary))
}

pub async fn pause(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
    raw: String,
) -> Result<Json<Value>, ApiError> {
    let b: PlayBody = body(&raw)?;
    let elapsed = game::set_paused(&state, &v.owner(), &slug, &b.session_id, b.paused).await?;
    Ok(ok(json!({ "elapsed": elapsed })))
}

pub async fn progress(
    State(state): State<AppState>,
    v: Visitor,
    Path(slug): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let user = v.require()?;
    let card = stats::game_cards(&state, Some(user.id))
        .await?
        .into_iter()
        .find(|g| g.slug == slug)
        .ok_or(AppError::NotFound)?;
    let tiers: Vec<Value> = card
        .tiers
        .iter()
        .map(|t| {
            json!({"difficulty": DIFFICULTIES[usize::from(t.id)], "unlocked": t.unlocked,
                   "completed": t.completed, "requirement": t.requirement})
        })
        .collect();
    Ok(ok(json!({"tiers": tiers, "completed": card.completed, "next_goal": card.next_goal})))
}
