//! HTTP layer: parse the request, call a service, render the result.
mod auth;
mod dashboard;
mod games;
mod leaderboard;
mod multiplayer;
mod profile;
mod progress;

use crate::{app::AppState, errors::AppError, middleware::authentication::Visitor};
use askama::Template;
use axum::{
    response::Html,
    routing::{get, post},
    Router,
};

/// What the shared layout needs on every page.
pub struct Ctx {
    pub user: Option<String>,
    pub csrf: String,
    pub active: &'static str,
}

impl Ctx {
    pub fn new(v: &Visitor, active: &'static str) -> Self {
        Self { user: v.user.as_ref().map(|u| u.username.clone()), csrf: v.csrf.clone(), active }
    }
}

pub fn render<T: Template>(page: T) -> Result<Html<String>, AppError> {
    Ok(Html(page.render()?))
}

#[derive(Template)]
#[template(path = "pages/offline.html")]
struct OfflinePage {
    ctx: Ctx,
}

/// Play with computer. It carries the side menu but no user or token, so it is safe to cache.
pub async fn offline() -> Result<Html<String>, AppError> {
    render(OfflinePage { ctx: Ctx { user: None, csrf: String::new(), active: "computer" } })
}

pub async fn not_found() -> AppError {
    AppError::NotFound
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(dashboard::home))
        .route("/play", get(multiplayer::play))
        .route("/play/friends", get(multiplayer::lobby))
        .route("/play/{id}", get(multiplayer::table))
        .route("/ws", get(multiplayer::websocket))
        .route("/dashboard", get(dashboard::dashboard))
        .route("/daily-challenge", get(dashboard::daily_challenge))
        .route("/games", get(games::catalog))
        .route("/games/{slug}", get(games::detail))
        .route("/progress", get(progress::progress))
        .route("/achievements", get(progress::achievements))
        .route("/leaderboard", get(leaderboard::page))
        .route("/profile", get(profile::profile))
        .route("/profile/name", post(profile::name))
        .route("/settings", get(profile::settings))
        .route("/settings/timezone", post(profile::timezone))
        .route("/login", get(auth::login_page))
        .route("/register", get(auth::register_page))
        .route("/forgot-password", get(auth::forgot_page))
        .route("/reset-password", get(auth::reset_page))
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/forgot", post(auth::forgot))
        .route("/auth/reset", post(auth::reset))
        .route("/auth/change-password", post(auth::change_password))
        .route("/auth/delete-account", post(auth::delete_account))
        .route("/api/games/{slug}/start", post(games::start))
        .route("/api/games/{slug}/validate", post(games::validate))
        .route("/api/games/{slug}/hint", post(games::hint))
        .route("/api/games/{slug}/complete", post(games::complete))
        .route("/api/games/{slug}/pause", post(games::pause))
        .route("/api/games/{slug}/progress", get(games::progress))
        .route("/api/user/stats", get(progress::api_stats))
        .route("/api/user/streak", get(progress::api_streak))
        .route("/api/user/achievements", get(progress::api_achievements))
        .route("/api/leaderboard", get(leaderboard::api))
}
