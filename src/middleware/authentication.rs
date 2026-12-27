//! Resolves who is making the request and enforces CSRF for unsafe methods.
use crate::{
    app::AppState,
    errors::AppError,
    middleware::csrf,
    models::{Owner, User},
    repositories::user_repository,
    utils::token,
};
use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header, request::Parts, HeaderValue},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

pub const SESSION_COOKIE: &str = "bq_session";
pub const VISITOR_COOKIE: &str = "bq_visitor";

#[derive(Clone)]
pub struct Visitor {
    pub user: Option<User>,
    pub session_token: Option<String>,
    pub visitor_id: String,
    pub csrf: String,
}

impl Visitor {
    pub fn require(&self) -> Result<&User, AppError> {
        self.user.as_ref().ok_or(AppError::Unauthorized)
    }

    pub fn owner(&self) -> Owner {
        match &self.user {
            Some(u) => Owner::User(u.clone()),
            None => Owner::Guest(token::hash(&self.visitor_id)),
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Visitor {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, AppError> {
        parts.extensions.get::<Visitor>().cloned().ok_or(AppError::Unauthorized)
    }
}

pub fn cookie(
    name: &'static str,
    value: String,
    secure: bool,
    days: Option<i64>,
) -> Cookie<'static> {
    let mut c = Cookie::new(name, value);
    c.set_path("/");
    c.set_http_only(true);
    c.set_same_site(SameSite::Lax);
    c.set_secure(secure);
    if let Some(days) = days {
        c.set_max_age(time::Duration::days(days));
    }
    c
}

pub async fn visitor(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let jar = CookieJar::from_headers(req.headers());
    let session_token = jar.get(SESSION_COOKIE).map(|c| c.value().to_string());
    let user = match &session_token {
        Some(t) => match user_repository::by_session(&state.pool, &token::hash(t)).await {
            Ok(user) => user,
            Err(e) => return AppError::from(e).into_response_for(req.uri().path()),
        },
        None => None,
    };
    let session_token = session_token.filter(|_| user.is_some());
    let existing = jar.get(VISITOR_COOKIE).map(|c| c.value().to_string()).filter(|v| v.len() == 64);
    let is_new = existing.is_none();
    let visitor_id = existing.unwrap_or_else(token::random);
    let csrf = csrf::token_for(session_token.as_deref().unwrap_or(&visitor_id));
    req.extensions_mut().insert(Visitor {
        user,
        session_token,
        visitor_id: visitor_id.clone(),
        csrf: csrf.clone(),
    });

    let path = req.uri().path().to_string();
    let req = match csrf::verify(req, &csrf).await {
        Ok(req) => req,
        Err(e) => return e.into_response_for(&path),
    };
    let mut res = next.run(req).await;
    if is_new {
        let c = cookie(VISITOR_COOKIE, visitor_id, state.config.production, Some(365));
        if let Ok(v) = HeaderValue::from_str(&c.to_string()) {
            res.headers_mut().append(header::SET_COOKIE, v);
        }
    }
    res
}
