use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("Please log in to continue")]
    Unauthorized,
    #[error("{0}")]
    Forbidden(String),
    #[error("We could not find that")]
    NotFound,
    #[error("{0}")]
    Conflict(String),
    #[error("Too many requests. Please wait a moment")]
    TooManyRequests,
    #[error("Something went wrong on our side")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn bad(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }

    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Internal(detail) => {
                tracing::error!(%detail, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal")
            }
        }
    }

    pub fn json(&self) -> Response {
        let (status, code) = self.parts();
        let body = json!({"ok": false, "error": {"code": code, "message": self.to_string()}});
        (status, Json(body)).into_response()
    }
}

impl IntoResponse for AppError {
    /// HTML rendering, used by page routes.
    fn into_response(self) -> Response {
        if matches!(self, Self::Unauthorized) {
            return axum::response::Redirect::to("/login").into_response();
        }
        let (status, _) = self.parts();
        let page = format!(
            "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
             <title>BrainQuest</title><link rel=\"stylesheet\" href=\"/static/css/app.css\">\
             <body><main class=\"auth\"><section class=\"card stack\"><h1>{}</h1><p>{}</p>\
             <a class=\"btn btn-primary\" href=\"/\">Back to BrainQuest</a></section></main>",
            status.as_u16(),
            escape(&self.to_string())
        );
        (status, Html(page)).into_response()
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Error wrapper that renders as the JSON envelope.
pub struct ApiError(pub AppError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        self.0.json()
    }
}

impl<E: Into<AppError>> From<E> for ApiError {
    fn from(e: E) -> Self {
        Self(e.into())
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<askama::Error> for AppError {
    fn from(e: askama::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<crate::games::GameError> for AppError {
    fn from(e: crate::games::GameError) -> Self {
        Self::BadRequest(e.0)
    }
}

impl AppError {
    /// JSON for `/api` paths, HTML elsewhere.
    pub fn into_response_for(self, path: &str) -> Response {
        if path.starts_with("/api/") {
            self.json()
        } else {
            self.into_response()
        }
    }
}
