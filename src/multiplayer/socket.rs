//! The WebSocket protocol: small JSON messages in both directions.
use super::{hub::Room, service};
use crate::{
    app::AppState,
    errors::{AppError, AppResult},
    models::User,
    repositories::user_repository,
    utils::token,
};
use axum::extract::ws::{Message, WebSocket};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

pub const MAX_MESSAGE: usize = 32 * 1024;
/// Messages accepted from one connection per ten seconds.
const RATE: usize = 150;
/// Call setup is chatty, up to five connections at once, so it is counted on its own.
const SIGNAL_RATE: usize = 600;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Incoming {
    Lobby,
    Watch {
        #[serde(rename = "match")]
        id: String,
    },
    Create {
        game: String,
        #[serde(default)]
        seats: u8,
        #[serde(default)]
        private: bool,
    },
    Join {
        code: String,
    },
    Quick {
        game: String,
    },
    Start {
        #[serde(rename = "match")]
        id: String,
    },
    Move {
        #[serde(rename = "match")]
        id: String,
        #[serde(rename = "move")]
        mv: Value,
    },
    Leave {
        #[serde(rename = "match")]
        id: String,
    },
    Chat {
        #[serde(rename = "match")]
        id: Option<String>,
        text: String,
    },
    /// Someone started or stopped writing. Passed on, never stored.
    Typing {
        #[serde(rename = "match")]
        id: Option<String>,
        on: bool,
    },
    /// WebRTC call setup, relayed unchanged to another player at the same table.
    Signal {
        #[serde(rename = "match")]
        id: String,
        to: i64,
        data: Value,
    },
    Status {
        hidden: bool,
    },
}

async fn push_lobby(state: &AppState) {
    for user in state.hub.watchers(&Room::Lobby) {
        if let Ok(data) = service::lobby(&state.pool, &state.hub, user).await {
            let msg = json!({"type": "lobby", "data": data}).to_string();
            state.hub.send_in(user, &Room::Lobby, &msg);
        }
    }
}

async fn push_match(state: &AppState, id: &str) {
    let room = Room::Match(id.to_string());
    for user in state.hub.watchers(&room) {
        match service::view(&state.pool, &state.hub, id, user).await {
            Ok(data) => {
                let msg = json!({"type": "match", "data": data}).to_string();
                state.hub.send_in(user, &room, &msg);
            }
            // The table was closed or this player was removed from it.
            Err(_) => state.hub.send_in(user, &room, &json!({"type": "gone"}).to_string()),
        }
    }
}

/// Presence changed, so anything showing online players is refreshed.
async fn push_presence(state: &AppState, user: i64) {
    push_lobby(state).await;
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT p.match_id FROM match_players p JOIN matches m ON m.id = p.match_id \
         WHERE p.user_id = ? AND m.status <> 'done'",
    )
    .bind(user)
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();
    for id in ids {
        push_match(state, &id).await;
    }
}

async fn handle(state: &AppState, user: &User, conn: u64, message: Incoming) -> AppResult<()> {
    let hub = &state.hub;
    let go = |id: &str| hub.send_to(user.id, conn, &json!({"type": "go", "match": id}).to_string());
    match message {
        Incoming::Lobby => {
            hub.enter(user.id, conn, Room::Lobby);
            let data = service::lobby(&state.pool, hub, user.id).await?;
            hub.send_to(user.id, conn, &json!({"type": "lobby", "data": data}).to_string());
        }
        Incoming::Watch { id } => {
            let data = service::view(&state.pool, hub, &id, user.id).await?;
            hub.enter(user.id, conn, Room::Match(id));
            hub.send_to(user.id, conn, &json!({"type": "match", "data": data}).to_string());
        }
        Incoming::Create { game, seats, private } => {
            go(&service::create(&state.pool, user.id, &game, seats, private).await?);
            push_lobby(state).await;
        }
        Incoming::Join { code } => {
            let id = service::join_code(&state.pool, user.id, &code).await?;
            go(&id);
            push_match(state, &id).await;
            push_lobby(state).await;
        }
        Incoming::Quick { game } => {
            let id = service::quick(&state.pool, hub, user.id, &game).await?;
            go(&id);
            push_match(state, &id).await;
            push_lobby(state).await;
        }
        Incoming::Start { id } => {
            service::start(&state.pool, user.id, &id).await?;
            push_match(state, &id).await;
            push_lobby(state).await;
        }
        Incoming::Move { id, mv } => {
            service::make_move(&state.pool, user.id, &id, &mv).await?;
            push_match(state, &id).await;
        }
        Incoming::Leave { id } => {
            service::leave(&state.pool, user.id, &id).await?;
            push_match(state, &id).await;
            push_lobby(state).await;
        }
        Incoming::Chat { id, text } => {
            let line = service::chat(&state.pool, user.id, id.as_deref(), &text).await?;
            let (room, people) = match id {
                Some(id) => {
                    let people = service::member_ids(&state.pool, &id).await?;
                    (Room::Match(id), people)
                }
                None => (Room::Lobby, hub.watchers(&Room::Lobby)),
            };
            let msg = json!({"type": "chat", "line": line}).to_string();
            for person in people {
                hub.send_in(person, &room, &msg);
            }
        }
        Incoming::Typing { id, on } => {
            let (room, people) = match id {
                Some(id) => {
                    let people = service::member_ids(&state.pool, &id).await?;
                    if !people.contains(&user.id) {
                        return Err(AppError::Forbidden("Chat is limited to the table".into()));
                    }
                    (Room::Match(id), people)
                }
                None => (Room::Lobby, hub.watchers(&Room::Lobby)),
            };
            // "Appear offline" must not be given away by the typing notice.
            if hub.is_online(user.id) {
                let msg = json!({"type": "typing", "from": user.username, "on": on}).to_string();
                for person in people.into_iter().filter(|&p| p != user.id) {
                    hub.send_in(person, &room, &msg);
                }
            }
        }
        Incoming::Signal { id, to, data } => {
            let members = service::member_ids(&state.pool, &id).await?;
            if !members.contains(&user.id) || !members.contains(&to) || to == user.id {
                return Err(AppError::Forbidden("Calls are limited to players at a table".into()));
            }
            let msg = json!({"type": "signal", "from": user.id, "name": user.username,
                             "data": data});
            hub.send_in(to, &Room::Match(id), &msg.to_string());
        }
        Incoming::Status { hidden } => {
            hub.set_hidden(user.id, hidden);
            push_presence(state, user.id).await;
        }
    }
    Ok(())
}

/// Serves one connection until it closes or its login session ends.
pub async fn run(mut socket: WebSocket, state: AppState, user: User, session_token: String) {
    let Some((conn, mut outgoing)) = state.hub.connect(user.id, &user.username) else { return };
    let session = token::hash(&session_token);
    let signed_in = || async {
        matches!(user_repository::by_session(&state.pool, &session).await, Ok(Some(_)))
    };
    push_presence(&state, user.id).await;
    let mut heartbeat = tokio::time::interval(Duration::from_secs(30));
    let (mut window, mut count, mut signals) = (tokio::time::Instant::now(), 0, 0);
    loop {
        tokio::select! {
            queued = outgoing.recv() => {
                let Some(text) = queued else { break };
                if socket.send(Message::Text(text.into())).await.is_err() { break }
            }
            _ = heartbeat.tick() => {
                if !signed_in().await || socket.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
            }
            received = socket.recv() => {
                let text = match received {
                    Some(Ok(Message::Text(text))) => text,
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    Some(Ok(_)) => continue,
                };
                if window.elapsed() > Duration::from_secs(10) {
                    (window, count, signals) = (tokio::time::Instant::now(), 0, 0);
                }
                let message = serde_json::from_str::<Incoming>(&text);
                let over = if matches!(message, Ok(Incoming::Signal { .. })) {
                    signals += 1;
                    signals > SIGNAL_RATE
                } else {
                    count += 1;
                    count > RATE
                };
                let result = if over {
                    Err(AppError::TooManyRequests)
                } else if !signed_in().await {
                    break;
                } else {
                    match message {
                        Ok(message) => handle(&state, &user, conn, message).await,
                        Err(_) => Err(AppError::bad("Unknown message")),
                    }
                };
                if let Err(e) = result {
                    if let AppError::Internal(detail) = &e {
                        tracing::error!(%detail, "socket error");
                    }
                    let msg = json!({"type": "error", "message": e.to_string()});
                    state.hub.send_to(user.id, conn, &msg.to_string());
                }
            }
        }
    }
    state.hub.disconnect(user.id, conn);
    push_presence(&state, user.id).await;
}
