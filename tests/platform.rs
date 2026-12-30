//! End to end tests through the real router with an in-memory database.
use axum::{body::Body, http::Request, Router};
use brainquest::{app, config::Config, database, games};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use tower::ServiceExt;

const PASSWORD: &str = "correct-horse-7";

struct Client {
    router: Router,
    pool: SqlitePool,
    cookies: BTreeMap<String, String>,
    csrf: String,
}

struct Reply {
    status: u16,
    location: String,
    text: String,
}

impl Reply {
    fn data(&self) -> Value {
        let v: Value = serde_json::from_str(&self.text).expect("json reply");
        v["data"].clone()
    }
}

async fn client() -> Client {
    let pool = database::connect("sqlite::memory:").await.expect("database");
    let state = app::AppState::new(pool.clone(), Config::from_env()).await.expect("state");
    Client { router: app::router(state), pool, cookies: BTreeMap::new(), csrf: String::new() }
}

impl Client {
    async fn send(&mut self, method: &str, path: &str, kind: &str, body: String) -> Reply {
        let cookie: Vec<String> = self.cookies.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let mut req =
            Request::builder().method(method).uri(path).header("cookie", cookie.join("; "));
        if !kind.is_empty() {
            req = req.header("content-type", kind);
        }
        if kind == "application/json" {
            req = req.header("x-csrf-token", &self.csrf);
        }
        let res = self.router.clone().oneshot(req.body(Body::from(body)).unwrap()).await.unwrap();
        let status = res.status().as_u16();
        for value in res.headers().get_all("set-cookie") {
            let pair = value.to_str().unwrap().split(';').next().unwrap();
            let (k, v) = pair.split_once('=').unwrap();
            if v.is_empty() {
                self.cookies.remove(k);
            } else {
                self.cookies.insert(k.into(), v.into());
            }
        }
        let location = res
            .headers()
            .get("location")
            .map_or_else(String::new, |v| v.to_str().unwrap().to_string());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if let Some(rest) = text.split("name=\"csrf-token\" content=\"").nth(1) {
            self.csrf = rest.split('"').next().unwrap().to_string();
        }
        Reply { status, location, text }
    }

    async fn get(&mut self, path: &str) -> Reply {
        self.send("GET", path, "", String::new()).await
    }

    async fn form(&mut self, path: &str, fields: &[(&str, &str)]) -> Reply {
        let mut body = format!("csrf={}", self.csrf);
        for (k, v) in fields {
            body.push_str(&format!("&{k}={}", urlencoding::encode(v)));
        }
        self.send("POST", path, "application/x-www-form-urlencoded", body).await
    }

    async fn post(&mut self, path: &str, body: Value) -> Reply {
        self.send("POST", path, "application/json", body.to_string()).await
    }

    async fn register(&mut self, name: &str) {
        self.get("/register").await;
        let email = format!("{name}@example.com");
        let reply = self
            .form(
                "/auth/register",
                &[("username", name), ("email", &email), ("password", PASSWORD)],
            )
            .await;
        assert_eq!((reply.status, reply.location.as_str()), (303, "/dashboard"), "{}", reply.text);
        self.get("/dashboard").await;
    }

    /// Plays the stored solution and returns (session id, completion reply).
    async fn solve(&mut self, slug: &str, start: Value) -> (String, Reply) {
        let session = self.post(&format!("/api/games/{slug}/start"), start).await;
        assert_eq!(session.status, 200, "{}", session.text);
        let id = session.data()["session_id"].as_str().unwrap().to_string();
        let raw: String = sqlx::query_scalar(
            "SELECT p.puzzle_data FROM game_sessions s JOIN puzzles p ON p.id = s.puzzle_id \
             WHERE s.id = ?",
        )
        .bind(&id)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        let puzzle: games::Puzzle = serde_json::from_str(&raw).unwrap();
        let mut last = Value::Null;
        for state in games::engine(slug).unwrap().solution_moves(&puzzle) {
            let r = self
                .post(
                    &format!("/api/games/{slug}/validate"),
                    json!({"session_id": id, "state": state}),
                )
                .await;
            assert_eq!(r.status, 200, "{}", r.text);
            last = state;
        }
        let done = self
            .post(&format!("/api/games/{slug}/complete"), json!({"session_id": id, "state": last}))
            .await;
        (id, done)
    }
}

#[tokio::test]
async fn register_login_logout_and_sessions() {
    let mut c = client().await;
    c.register("ada").await;
    assert_eq!(c.get("/profile").await.status, 200);

    let r = c.form("/profile/name", &[("username", "no spaces")]).await;
    assert_eq!(r.status, 400, "{}", r.text);
    let r = c.form("/profile/name", &[("username", "countess")]).await;
    assert_eq!(r.location, "/profile?saved=name", "{}", r.text);
    assert!(c.get("/profile").await.text.contains("Countess"));
    let hash: String =
        sqlx::query_scalar("SELECT password_hash FROM users").fetch_one(&c.pool).await.unwrap();
    assert!(hash.starts_with("$argon2id$"));

    let stolen = c.cookies.clone();
    c.form("/auth/logout", &[]).await;
    assert_eq!(c.get("/dashboard").await.location, "/login");
    c.cookies = stolen;
    assert_eq!(c.get("/dashboard").await.location, "/login", "session is gone server side");

    c.cookies.clear();
    c.get("/login").await;
    let wrong = c.form("/auth/login", &[("email", "ada@example.com"), ("password", "nope")]).await;
    assert_eq!(wrong.status, 400);
    let ok = c.form("/auth/login", &[("email", "ADA@example.com"), ("password", PASSWORD)]).await;
    assert_eq!(ok.status, 303, "{}", ok.text);
    assert_eq!(c.get("/dashboard").await.status, 200);
}

#[tokio::test]
async fn requests_without_a_valid_csrf_token_are_rejected() {
    let mut c = client().await;
    c.get("/register").await;
    c.csrf = "forged".into();
    let r = c
        .form("/auth/register", &[("username", "eve"), ("email", "e@x.io"), ("password", PASSWORD)])
        .await;
    assert_eq!(r.status, 403);
    let api = c.post("/api/games/sixfold/start", json!({})).await;
    assert_eq!(api.status, 403);
}

#[tokio::test]
async fn every_page_renders() {
    let mut c = client().await;
    for path in ["/", "/games", "/login", "/register", "/forgot-password", "/games/sixfold"] {
        assert_eq!(c.get(path).await.status, 200, "{path}");
    }
    assert_eq!(c.get("/games/nothing").await.status, 404);
    c.register("pages").await;
    for path in [
        "/",
        "/dashboard",
        "/daily-challenge",
        "/progress",
        "/achievements",
        "/leaderboard?period=daily",
        "/profile",
        "/settings",
        "/games",
        "/api/user/stats",
        "/api/user/streak",
        "/api/user/achievements",
        "/api/leaderboard",
        "/api/games/zip/progress",
        "/api/games/sumbreak/progress",
    ] {
        let expected = if path.contains("/zip/") { 404 } else { 200 };
        let r = c.get(path).await;
        assert_eq!(r.status, expected, "{path}: {}", r.text);
    }
    for engine in games::all() {
        let r = c.get(&format!("/games/{}", engine.slug())).await;
        assert!(r.status == 200 && r.text.contains("data-board"), "{}", engine.slug());
    }
}

#[tokio::test]
async fn every_game_can_be_completed_through_the_api() {
    let mut c = client().await;
    c.register("allgames").await;
    for engine in games::all() {
        let (_, done) = c.solve(engine.slug(), json!({"difficulty": 0})).await;
        assert_eq!(done.status, 200, "{}: {}", engine.slug(), done.text);
        assert!(done.data()["xp_earned"].as_i64().unwrap() > 0);
    }
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT a.code FROM user_achievements u JOIN achievements a ON a.id = u.achievement_id",
    )
    .fetch_all(&c.pool)
    .await
    .unwrap();
    for code in ["first_steps", "explorer", "perfect_solver"] {
        assert!(names.iter().any(|n| n == code), "{code} missing from {names:?}");
    }
}

#[tokio::test]
async fn rewards_once_resumes_games_and_unlocks_levels() {
    let mut c = client().await;
    c.register("solver").await;

    let locked = c.post("/api/games/sixfold/start", json!({"difficulty": 1})).await;
    assert_eq!(locked.status, 403);
    let first = c.post("/api/games/sixfold/start", json!({"difficulty": 0})).await.data();
    let again = c.post("/api/games/sixfold/start", json!({"difficulty": 0})).await.data();
    assert_eq!(first["session_id"], again["session_id"], "unfinished game resumes");
    assert!(first["public"].get("solution").is_none());

    let early = c
        .post(
            "/api/games/sixfold/complete",
            json!({"session_id": first["session_id"], "state": {"cells": []}}),
        )
        .await;
    assert_eq!(early.status, 400);

    let (id, done) = c.solve("sixfold", json!({"difficulty": 0})).await;
    let summary = done.data();
    // Beginner 5 + perfect 15 + first of day 5 + First Steps 10 + Perfect Solver 20 + Speed 20
    assert_eq!(summary["xp_earned"], 75, "{summary}");
    assert_eq!(summary["streak"], 1);
    let repeat =
        c.post("/api/games/sixfold/complete", json!({"session_id": id, "state": {}})).await;
    assert_eq!(repeat.status, 409);

    let (_, replay) = c.solve("sixfold", json!({"difficulty": 0, "number": 1})).await;
    assert_eq!(replay.data()["xp_earned"], 0, "replays earn nothing");

    c.solve("sixfold", json!({"difficulty": 0})).await;
    let (_, third) = c.solve("sixfold", json!({"difficulty": 0})).await;
    assert_eq!(third.data()["unlocked"], "Easy");
    assert_eq!(c.post("/api/games/sixfold/start", json!({"difficulty": 1})).await.status, 200);

    let stats = c.get("/api/user/stats").await.data();
    assert_eq!(stats["current_streak"], 1, "several games in a day are one streak day");
    assert_eq!(stats["games_completed"], 3);
    let ledger: i64 =
        sqlx::query_scalar("SELECT SUM(amount) FROM xp_events").fetch_one(&c.pool).await.unwrap();
    assert_eq!(stats["level"]["total_xp"], ledger);

    let board = c.get("/api/leaderboard?period=all").await;
    assert!(board.text.contains("Solver") && !board.text.contains("example.com"));
}

#[tokio::test]
async fn a_streak_grows_on_consecutive_days_and_resets_after_a_gap() {
    let mut c = client().await;
    c.register("streaker").await;
    let set = "UPDATE user_stats SET last_activity_date = date('now', ?), current_streak = 2, \
               longest_streak = 2";
    sqlx::query(set).bind("-1 day").execute(&c.pool).await.unwrap();
    let (_, done) = c.solve("crown-grid", json!({"difficulty": 0})).await;
    assert_eq!(done.data()["streak"], 3);
    assert!(done.text.contains("3-day streak"));

    sqlx::query(set).bind("-3 day").execute(&c.pool).await.unwrap();
    let (_, done) = c.solve("sol-luna", json!({"difficulty": 0})).await;
    assert_eq!(done.data()["streak"], 1);
}

#[tokio::test]
async fn daily_challenge_pays_once() {
    let mut c = client().await;
    c.register("daily").await;
    c.get("/daily-challenge").await;
    let slug: String = sqlx::query_scalar(
        "SELECT g.slug FROM daily_challenges c JOIN puzzles p ON p.id = c.puzzle_id \
         JOIN games g ON g.id = p.game_id",
    )
    .fetch_one(&c.pool)
    .await
    .unwrap();
    let (_, done) = c.solve(&slug, json!({"daily": true})).await;
    assert!(done.text.contains("Daily challenge"), "{}", done.text);
    let (_, again) = c.solve(&slug, json!({"daily": true})).await;
    assert_eq!(again.data()["xp_earned"], 0);
}

#[tokio::test]
async fn guests_can_try_selected_games_only() {
    let mut c = client().await;
    c.get("/games/sixfold").await;
    let (_, done) = c.solve("sixfold", json!({"difficulty": 0})).await;
    assert_eq!(done.data()["guest"], true);
    assert_eq!(done.data()["xp_earned"], 0);
    assert_eq!(c.post("/api/games/sumbreak/start", json!({})).await.status, 401);
    assert_eq!(c.post("/api/games/sixfold/start", json!({"difficulty": 1})).await.status, 403);
}

#[tokio::test]
async fn attempts_are_private_to_their_owner() {
    let mut a = client().await;
    a.register("owner").await;
    let id = a.post("/api/games/sixfold/start", json!({})).await.data()["session_id"].clone();
    a.cookies.clear();
    a.register("intruder").await;
    let r = a.post("/api/games/sixfold/hint", json!({"session_id": id})).await;
    assert_eq!(r.status, 404);
}

#[tokio::test]
async fn password_reset_change_and_account_deletion() {
    let mut c = client().await;
    c.register("reset").await;
    let state = app::AppState::new(c.pool.clone(), Config::from_env()).await.unwrap();
    let token = brainquest::services::auth::request_reset(&state, "reset@example.com")
        .await
        .unwrap()
        .unwrap();
    c.cookies.clear();
    c.get("/reset-password").await;
    let new = "another-pass-9";
    let r = c.form("/auth/reset", &[("token", &token), ("password", new)]).await;
    assert_eq!(r.location, "/login?notice=reset", "{}", r.text);
    let reused = c.form("/auth/reset", &[("token", &token), ("password", new)]).await;
    assert_eq!(reused.status, 400);

    c.get("/login").await;
    c.form("/auth/login", &[("email", "reset@example.com"), ("password", new)]).await;
    c.get("/settings").await;
    let r = c
        .form("/auth/change-password", &[("current_password", new), ("new_password", PASSWORD)])
        .await;
    assert_eq!(r.status, 303, "{}", r.text);
    c.get("/settings").await;
    let r = c.form("/auth/delete-account", &[("password", PASSWORD)]).await;
    assert_eq!(r.location, "/login?notice=deleted", "{}", r.text);
    let users: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users").fetch_one(&c.pool).await.unwrap();
    assert_eq!(users, 0);
}
