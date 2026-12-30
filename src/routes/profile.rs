use super::{render, Ctx};
use crate::{
    app::AppState,
    errors::AppError,
    middleware::authentication::Visitor,
    services::{achievement, auth, stats},
    utils::{date_time, filters},
};
use askama::Template;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use chrono::{Duration, Utc};
use serde::Deserialize;

#[derive(Template)]
#[template(path = "pages/profile.html")]
struct ProfilePage {
    ctx: Ctx,
    email: String,
    joined: String,
    timezone: String,
    overview: stats::Overview,
    history: Vec<stats::HistoryItem>,
    achievements: Vec<achievement::Achievement>,
    saved: bool,
    /// Why a new display name was rejected.
    error: Option<String>,
}

#[derive(Template)]
#[template(path = "pages/settings.html")]
struct SettingsPage {
    ctx: Ctx,
    email: String,
    joined: String,
    timezone: String,
    timezones: Vec<&'static str>,
    /// Date the timezone unlocks again, if it was changed recently.
    locked_until: Option<String>,
    saved: Option<&'static str>,
    /// (section, message) for a rejected form.
    error: Option<(&'static str, String)>,
}

impl SettingsPage {
    fn error_for(&self, section: &str) -> Option<&str> {
        self.error.as_ref().filter(|e| e.0 == section).map(|e| e.1.as_str())
    }
}

pub async fn profile(
    State(state): State<AppState>,
    v: Visitor,
    Query(q): Query<Saved>,
) -> Result<Html<String>, AppError> {
    profile_page(&state, &v, q.saved == "name", None).await
}

async fn profile_page(
    state: &AppState,
    v: &Visitor,
    saved: bool,
    error: Option<String>,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    render(ProfilePage {
        saved,
        error,
        ctx: Ctx::new(v, "profile"),
        email: user.email.clone(),
        joined: user.created_at.chars().take(10).collect(),
        timezone: user.timezone.clone(),
        overview: stats::overview(state, user).await?,
        history: stats::history(state, user).await?,
        achievements: achievement::list(&state.pool, user.id, &state.levels).await?,
    })
}

#[derive(Deserialize)]
pub struct Saved {
    #[serde(default)]
    saved: String,
}

fn settings_page(
    v: &Visitor,
    saved: Option<&'static str>,
    error: Option<(&'static str, String)>,
) -> Result<Html<String>, AppError> {
    let user = v.require()?;
    let locked_until = user
        .timezone_changed_at
        .as_deref()
        .map(|t| date_time::parse(t) + Duration::days(auth::TIMEZONE_COOLDOWN_DAYS))
        .filter(|until| *until > Utc::now())
        .map(|until| date_time::local_date(until, &user.timezone).to_string());
    render(SettingsPage {
        ctx: Ctx::new(v, "settings"),
        email: user.email.clone(),
        joined: user.created_at.chars().take(10).collect(),
        timezone: user.timezone.clone(),
        timezones: chrono_tz::TZ_VARIANTS.iter().map(|t| t.name()).collect(),
        locked_until,
        saved,
        error,
    })
}

/// Shows a rejected form on the settings page itself. Other errors pass through.
pub fn settings_error(
    v: &Visitor,
    section: &'static str,
    error: AppError,
) -> Result<Response, AppError> {
    match error {
        AppError::BadRequest(message) => {
            let page = settings_page(v, None, Some((section, message)))?;
            Ok((StatusCode::BAD_REQUEST, page).into_response())
        }
        other => Err(other),
    }
}

pub async fn settings(v: Visitor, Query(q): Query<Saved>) -> Result<Html<String>, AppError> {
    let saved = match q.saved.as_str() {
        "password" => Some("Password changed. Other devices were signed out."),
        "timezone" => Some("Timezone saved."),
        _ => None,
    };
    settings_page(&v, saved, None)
}

#[derive(Deserialize)]
pub struct NameForm {
    username: String,
}

pub async fn name(
    State(state): State<AppState>,
    v: Visitor,
    Form(f): Form<NameForm>,
) -> Result<Response, AppError> {
    match auth::set_username(&state, v.require()?, &f.username).await {
        Ok(()) => Ok(Redirect::to("/profile?saved=name").into_response()),
        Err(AppError::BadRequest(m)) => {
            let page = profile_page(&state, &v, false, Some(m)).await?;
            Ok((StatusCode::BAD_REQUEST, page).into_response())
        }
        Err(AppError::Conflict(m)) => {
            let page = profile_page(&state, &v, false, Some(m)).await?;
            Ok((StatusCode::CONFLICT, page).into_response())
        }
        Err(e) => Err(e),
    }
}

#[derive(Deserialize)]
pub struct TimezoneForm {
    timezone: String,
}

pub async fn timezone(
    State(state): State<AppState>,
    v: Visitor,
    Form(f): Form<TimezoneForm>,
) -> Result<Response, AppError> {
    match auth::set_timezone(&state, v.require()?, &f.timezone).await {
        Ok(()) => Ok(Redirect::to("/settings?saved=timezone").into_response()),
        Err(e) => settings_error(&v, "timezone", e),
    }
}
