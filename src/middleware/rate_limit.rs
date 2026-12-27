//! In-process sliding window limiter (single instance deployments).
use crate::{app::AppState, errors::AppError};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::Method,
    middleware::Next,
    response::Response,
};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct RateLimiter {
    hits: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn allow(&self, key: &str, max: usize, window: Duration) -> bool {
        let mut map = self.hits.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if map.len() > 10_000 {
            map.retain(|_, v| v.last().is_some_and(|t| now - *t < Duration::from_secs(900)));
        }
        let list = map.entry(key.to_string()).or_default();
        list.retain(|t| now - *t < window);
        if list.len() >= max {
            return false;
        }
        list.push(now);
        true
    }
}

pub async fn limit(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let forwarded = state.config.trust_proxy.then(|| {
        req.headers()
            .get("x-forwarded-for")?
            .to_str()
            .ok()?
            .rsplit(',')
            .next()
            .map(|s| s.trim().to_string())
    });
    let ip = forwarded.flatten().unwrap_or_else(|| {
        req.extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map_or_else(|| "local".to_string(), |c| c.0.ip().to_string())
    });
    let path = req.uri().path().to_string();
    let allowed = if req.method() == Method::POST && path.starts_with("/auth/") {
        state.limiter.allow(&format!("auth:{ip}"), 10, Duration::from_secs(300))
    } else if path.starts_with("/api/") {
        state.limiter.allow(&format!("api:{ip}"), 300, Duration::from_secs(60))
    } else {
        true
    };
    if allowed {
        next.run(req).await
    } else {
        AppError::TooManyRequests.into_response_for(&path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_the_limit() {
        let l = RateLimiter::default();
        let window = Duration::from_secs(60);
        assert!(l.allow("a", 2, window));
        assert!(l.allow("a", 2, window));
        assert!(!l.allow("a", 2, window));
        assert!(l.allow("b", 2, window));
    }
}
