//! The expected token is derived from an HttpOnly cookie, so other sites cannot compute it.
use crate::{errors::AppError, utils::token};
use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{header, Method},
};

pub fn token_for(secret: &str) -> String {
    token::hash(&format!("csrf:{secret}"))
}

/// Accepts the token from the `x-csrf-token` header or a `csrf` form field.
pub async fn verify(req: Request, expected: &str) -> Result<Request, AppError> {
    if matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS) {
        return Ok(req);
    }
    let rejected =
        || AppError::Forbidden("Your form expired. Reload the page and try again".into());
    if let Some(value) = req.headers().get("x-csrf-token") {
        return if value.as_bytes() == expected.as_bytes() { Ok(req) } else { Err(rejected()) };
    }
    let is_form = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/x-www-form-urlencoded"));
    if !is_form {
        return Err(rejected());
    }
    let (parts, body) = req.into_parts();
    let bytes = to_bytes(body, 64 * 1024).await.map_err(|_| rejected())?;
    let ok = std::str::from_utf8(&bytes)
        .is_ok_and(|s| s.split('&').any(|pair| pair.split_once('=') == Some(("csrf", expected))));
    if ok {
        Ok(Request::from_parts(parts, Body::from(bytes)))
    } else {
        Err(rejected())
    }
}
