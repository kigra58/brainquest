use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::AppError,
    middleware::authentication::Visitor,
    multiplayer::{rules, service, socket},
};
use askama::Template;
use axum::{
    extract::{ws::WebSocketUpgrade, Path, State},
    http::{header, HeaderMap},
    response::{Html, IntoResponse, Response},
};
use serde_json::json;

#[derive(Template)]
#[template(path = "pages/play.html")]
struct PlayPage {
    ctx: Ctx,
}

#[derive(Template)]
#[template(path = "pages/lobby.html")]
struct LobbyPage {
    ctx: Ctx,
    games: Vec<(&'static str, &'static str, u8)>,
}

#[derive(Template)]
#[template(path = "pages/match.html")]
struct MatchPage {
    ctx: Ctx,
    id: String,
    name: String,
    ice: String,
}

/// The choice between playing with friends and against the computer.
pub async fn play(v: Visitor) -> Result<Html<String>, AppError> {
    v.require()?;
    render(PlayPage { ctx: Ctx::new(&v, "play") })
}

pub async fn lobby(v: Visitor) -> Result<Html<String>, AppError> {
    v.require()?;
    let games = rules::all().iter().map(|g| (g.slug(), g.name(), g.max_seats())).collect();
    render(LobbyPage { ctx: Ctx::new(&v, "play"), games })
}

pub async fn table(
    State(state): State<AppState>,
    v: Visitor,
    Path(id): Path<String>,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let view = service::view(&state.pool, &state.hub, &id, user.id).await?;
    let config = &state.config;
    let ice = if config.ice_servers.is_empty() {
        json!([])
    } else {
        json!([{"urls": config.ice_servers, "username": config.turn_username,
                "credential": config.turn_credential}])
    };
    render(MatchPage {
        ctx: Ctx::new(&v, "play"),
        name: view["name"].as_str().unwrap_or_default().to_string(),
        id,
        ice: ice.to_string(),
    })
}

/// Browsers do not apply the same-origin policy to WebSockets, so it is checked here.
fn same_origin(headers: &HeaderMap) -> bool {
    let get = |name| headers.get(name).and_then(|v| v.to_str().ok());
    match (get(header::ORIGIN), get(header::HOST)) {
        (Some(origin), Some(host)) => origin.split_once("://").is_some_and(|(_, o)| o == host),
        _ => false,
    }
}

pub async fn websocket(
    State(state): State<AppState>,
    v: Visitor,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Response {
    let (Some(user), Some(session)) = (v.user.clone(), v.session_token.clone()) else {
        return AppError::Unauthorized.json();
    };
    if !same_origin(&headers) {
        return AppError::Forbidden("Cross-site connection refused".into()).json();
    }
    upgrade
        .max_message_size(socket::MAX_MESSAGE)
        .on_upgrade(move |ws| socket::run(ws, state, user, session))
        .into_response()
}
