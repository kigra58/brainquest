use crate::{config::Config, middleware, multiplayer::hub::Hub, routes, services::level::Levels};
use axum::{routing::get, extract::DefaultBodyLimit, middleware as axum_mw, Router};
use sqlx::SqlitePool;
use std::sync::Arc;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub levels: Arc<Levels>,
    pub limiter: Arc<middleware::rate_limit::RateLimiter>,
    pub hub: Arc<Hub>,
}

impl AppState {
    pub async fn new(pool: SqlitePool, config: Config) -> Result<Self, sqlx::Error> {
        let levels = Levels::load(&pool, config.level_step_growth).await?;
        Ok(Self {
            pool,
            config: Arc::new(config),
            levels: Arc::new(levels),
            limiter: Arc::default(),
            hub: Arc::default(),
        })
    }
}

pub fn router(state: AppState) -> Router {
    let dynamic = routes::router()
        .fallback(routes::not_found)
        .layer(axum_mw::from_fn(middleware::pages::pages))
        .layer(axum_mw::from_fn_with_state(state.clone(), middleware::authentication::visitor))
        .layer(axum_mw::from_fn_with_state(state.clone(), middleware::rate_limit::limit));
    Router::new()
        .merge(dynamic)
        .nest_service("/static", ServeDir::new("static"))
        // Served from the root so the service worker may control the offline page.
        .route_service("/sw.js", ServeFile::new("static/js/sw.js"))
        // Outside the session layers: the page holds nothing personal and is cached for offline use.
        .route("/offline", get(routes::offline))
        .layer(axum_mw::from_fn_with_state(state.clone(), middleware::security::headers))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
