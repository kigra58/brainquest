use crate::app::AppState;
use axum::{
    extract::{Request, State},
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};

pub async fn headers(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let is_static = path.starts_with("/static/") || path == "/sw.js" || path == "/offline";
    let mut res = next.run(req).await;
    let mut set = |name: &'static str, value: &'static str| {
        res.headers_mut().insert(HeaderName::from_static(name), HeaderValue::from_static(value));
    };
    set(
        "content-security-policy",
        "default-src 'self'; style-src 'self' 'unsafe-inline'; object-src 'none'; \
         base-uri 'none'; frame-ancestors 'none'; form-action 'self'",
    );
    set("x-content-type-options", "nosniff");
    set("x-frame-options", "DENY");
    set("referrer-policy", "same-origin");
    set("permissions-policy", "camera=(self), microphone=(self), geolocation=()");
    // Static files may be cached but must be revalidated, so an update shows up at once.
    set("cache-control", if is_static { "no-cache" } else { "no-store" });
    if state.config.production {
        set("strict-transport-security", "max-age=31536000; includeSubDomains");
    }
    res
}
