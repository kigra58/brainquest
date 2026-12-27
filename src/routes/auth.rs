use super::{profile::settings_error, render, Ctx};
use crate::{
    app::AppState,
    errors::AppError,
    middleware::authentication::{cookie, Visitor, SESSION_COOKIE},
    services::auth,
};
use askama::Template;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;

#[derive(Template)]
#[template(path = "pages/login.html")]
struct LoginPage {
    ctx: Ctx,
    error: Option<String>,
    notice: Option<&'static str>,
    email: String,
}

#[derive(Template)]
#[template(path = "pages/register.html")]
struct RegisterPage {
    ctx: Ctx,
    error: Option<String>,
    username: String,
    email: String,
}

#[derive(Template)]
#[template(path = "pages/forgot.html")]
struct ForgotPage {
    ctx: Ctx,
    sent: bool,
}

#[derive(Template)]
#[template(path = "pages/reset.html")]
struct ResetPage {
    ctx: Ctx,
    token: String,
    error: Option<String>,
}

/// Re-renders a form with the error message and a matching status.
fn form_error<T: Template>(page: T, status: StatusCode) -> Result<Response, AppError> {
    Ok((status, render(page)?).into_response())
}

fn status_of(e: &AppError) -> Result<StatusCode, AppError> {
    match e {
        AppError::BadRequest(_) => Ok(StatusCode::BAD_REQUEST),
        AppError::Conflict(_) => Ok(StatusCode::CONFLICT),
        AppError::TooManyRequests => Ok(StatusCode::TOO_MANY_REQUESTS),
        _ => Err(AppError::Internal(e.to_string())),
    }
}

fn signed_in(state: &AppState, jar: CookieJar, token: String, remember: bool) -> Response {
    let days = remember.then_some(30);
    let session = cookie(SESSION_COOKIE, token, state.config.production, days);
    (jar.add(session), Redirect::to("/dashboard")).into_response()
}

fn signed_out(jar: CookieJar, to: &str) -> Response {
    let gone = cookie(SESSION_COOKIE, String::new(), false, None);
    (jar.remove(gone), Redirect::to(to)).into_response()
}

#[derive(Deserialize)]
pub struct Notice {
    #[serde(default)]
    notice: String,
}

pub async fn login_page(v: Visitor, Query(q): Query<Notice>) -> Result<Response, AppError> {
    if v.user.is_some() {
        return Ok(Redirect::to("/dashboard").into_response());
    }
    let notice = match q.notice.as_str() {
        "reset" => Some("Your password was changed. Please log in."),
        "deleted" => Some("Your account and its data were deleted."),
        _ => None,
    };
    let ctx = Ctx::new(&v, "login");
    Ok(render(LoginPage { ctx, error: None, notice, email: String::new() })?.into_response())
}

pub async fn register_page(v: Visitor) -> Result<Response, AppError> {
    if v.user.is_some() {
        return Ok(Redirect::to("/dashboard").into_response());
    }
    let ctx = Ctx::new(&v, "register");
    let page = RegisterPage { ctx, error: None, username: String::new(), email: String::new() };
    Ok(render(page)?.into_response())
}

#[derive(Deserialize)]
pub struct RegisterForm {
    username: String,
    email: String,
    password: String,
    #[serde(default)]
    timezone: String,
}

pub async fn register(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
    Form(f): Form<RegisterForm>,
) -> Result<Response, AppError> {
    match auth::register(&state, &f.username, &f.email, &f.password, &f.timezone).await {
        Ok(id) => {
            let token = auth::create_session(&state, id, true).await?;
            Ok(signed_in(&state, jar, token, true))
        }
        Err(e) => {
            let status = status_of(&e)?;
            let page = RegisterPage {
                ctx: Ctx::new(&v, "register"),
                error: Some(e.to_string()),
                username: f.username,
                email: f.email,
            };
            form_error(page, status)
        }
    }
}

#[derive(Deserialize)]
pub struct LoginForm {
    email: String,
    password: String,
    remember: Option<String>,
}

pub async fn login(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
    Form(f): Form<LoginForm>,
) -> Result<Response, AppError> {
    let remember = f.remember.is_some();
    match auth::login(&state, &f.email, &f.password, remember).await {
        Ok(token) => Ok(signed_in(&state, jar, token, remember)),
        Err(e) => {
            let status = status_of(&e)?;
            let page = LoginPage {
                ctx: Ctx::new(&v, "login"),
                error: Some(e.to_string()),
                notice: None,
                email: f.email,
            };
            form_error(page, status)
        }
    }
}

pub async fn logout(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
) -> Result<Response, AppError> {
    if let Some(token) = &v.session_token {
        auth::logout(&state, token).await?;
    }
    Ok(signed_out(jar, "/"))
}

pub async fn forgot_page(v: Visitor) -> Result<Response, AppError> {
    Ok(render(ForgotPage { ctx: Ctx::new(&v, "login"), sent: false })?.into_response())
}

#[derive(Deserialize)]
pub struct ForgotForm {
    email: String,
}

pub async fn forgot(
    State(state): State<AppState>,
    v: Visitor,
    Form(f): Form<ForgotForm>,
) -> Result<Response, AppError> {
    auth::request_reset(&state, &f.email).await?;
    Ok(render(ForgotPage { ctx: Ctx::new(&v, "login"), sent: true })?.into_response())
}

#[derive(Deserialize)]
pub struct ResetQuery {
    #[serde(default)]
    token: String,
}

pub async fn reset_page(v: Visitor, Query(q): Query<ResetQuery>) -> Result<Response, AppError> {
    let page = ResetPage { ctx: Ctx::new(&v, "login"), token: q.token, error: None };
    Ok(render(page)?.into_response())
}

#[derive(Deserialize)]
pub struct ResetForm {
    token: String,
    password: String,
}

pub async fn reset(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
    Form(f): Form<ResetForm>,
) -> Result<Response, AppError> {
    match auth::reset_password(&state, &f.token, &f.password).await {
        Ok(()) => Ok(signed_out(jar, "/login?notice=reset")),
        Err(e) => {
            let status = status_of(&e)?;
            let page = ResetPage {
                ctx: Ctx::new(&v, "login"),
                token: f.token,
                error: Some(e.to_string()),
            };
            form_error(page, status)
        }
    }
}

#[derive(Deserialize)]
pub struct ChangeForm {
    current_password: String,
    new_password: String,
}

pub async fn change_password(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
    Form(f): Form<ChangeForm>,
) -> Result<Response, AppError> {
    let user = v.require()?;
    match auth::change_password(&state, user, &f.current_password, &f.new_password).await {
        Ok(token) => {
            let session = cookie(SESSION_COOKIE, token, state.config.production, Some(30));
            Ok((jar.add(session), Redirect::to("/settings?saved=password")).into_response())
        }
        Err(e) => settings_error(&v, "password", e),
    }
}

#[derive(Deserialize)]
pub struct DeleteForm {
    password: String,
}

pub async fn delete_account(
    State(state): State<AppState>,
    v: Visitor,
    jar: CookieJar,
    Form(f): Form<DeleteForm>,
) -> Result<Response, AppError> {
    match auth::delete_account(&state, v.require()?, &f.password).await {
        Ok(()) => Ok(signed_out(jar, "/login?notice=deleted")),
        Err(e) => settings_error(&v, "delete", e),
    }
}
