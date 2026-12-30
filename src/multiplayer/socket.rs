//! The WebSocket protocol: small JSON messages in both directions.
use super::{hub::Room, service, social};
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
    Restart {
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
    /// Subscribes this connection to friends, presence and notifications.
    Social,
    FriendRequest {
        to: i64,
    },
    FriendRespond {
        from: i64,
        accept: bool,
    },
    Unfriend {
        user: i64,
    },
    Messages {
        with: i64,
    },
    Message {
        to: i64,
        text: String,
    },
    Invite {
        to: i64,
        game: String,
    },
    Notifications,
    ReadNotifications {
        category: Option<String>,
    },
    CallHistory,
    Call {
        to: i64,
        kind: String,
    },
    CallAnswer {
        call: String,
        accept: bool,
    },
    CallEnd {
        call: String,
    },
    WatchCall {
        call: String,
    },
    CallSignal {
        call: String,
        to: i64,
        data: Value,
    },
}

async fn push_social(state: &AppState, user: i64) {
    if let Ok(data) = social::snapshot(&state.pool, &state.hub, user).await {
        let msg = json!({"type": "social", "data": data}).to_string();
        state.hub.send_in(user, &Room::Social, &msg);
    }
}

/// Sends a saved notification to its owner and refreshes their counts.
async fn deliver(state: &AppState, user: i64, notice: Option<social::Notification>) {
    if let Some(item) = notice {
        let msg = json!({"type": "notify", "item": item}).to_string();
        state.hub.send_in(user, &Room::Social, &msg);
    }
    push_social(state, user).await;
}

/// Ends a call and tells the other side.
async fn hang_up(state: &AppState, user: i64, call: &str) -> AppResult<()> {
    if let Some((other, status, notice)) = social::end(&state.pool, user, call).await? {
        let msg = json!({"type": "call_state", "call": call, "status": status}).to_string();
        for person in [user, other] {
            state.hub.send_in(person, &Room::Social, &msg);
        }
        state.hub.send_in(other, &Room::Call(call.to_string()), &json!({"type": "gone"}).to_string());
        deliver(state, other, notice).await;
    }
    Ok(())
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
    for watcher in state.hub.watchers(&Room::Social) {
        push_social(state, watcher).await;
    }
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
        Incoming::Restart { id } => {
            if service::restart(&state.pool, user.id, &id).await? {
                // Boards are told first, so a fresh position is not animated as moves.
                let room = Room::Match(id.clone());
                for person in state.hub.watchers(&room) {
                    state.hub.send_in(person, &room, &json!({"type": "restarted"}).to_string());
                }
                push_lobby(state).await;
            }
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
        Incoming::Social => {
            hub.enter(user.id, conn, Room::Social);
            let data = social::snapshot(&state.pool, hub, user.id).await?;
            hub.send_to(user.id, conn, &json!({"type": "social", "data": data}).to_string());
        }
        Incoming::FriendRequest { to } => {
            let notice = social::request(&state.pool, user.id, to).await?;
            deliver(state, to, notice).await;
            push_social(state, user.id).await;
        }
        Incoming::FriendRespond { from, accept } => {
            let notice = social::respond(&state.pool, user.id, from, accept).await?;
            deliver(state, from, notice).await;
            push_social(state, user.id).await;
        }
        Incoming::Unfriend { user: other } => {
            social::unfriend(&state.pool, user.id, other).await?;
            push_social(state, other).await;
            push_social(state, user.id).await;
        }
        Incoming::Messages { with } => {
            let lines = social::messages(&state.pool, user.id, with).await?;
            let msg = json!({"type": "messages", "with": with, "lines": lines});
            hub.send_to(user.id, conn, &msg.to_string());
            push_social(state, user.id).await;
        }
        Incoming::Message { to, text } => {
            let (line, notice) = social::send_message(&state.pool, user.id, to, &text).await?;
            for (person, with) in [(user.id, to), (to, user.id)] {
                let msg = json!({"type": "message", "with": with, "line": line}).to_string();
                hub.send_in(person, &Room::Social, &msg);
            }
            deliver(state, to, Some(notice)).await;
        }
        Incoming::Invite { to, game } => {
            let (id, notice) = social::invite(&state.pool, user.id, to, &game).await?;
            go(&id);
            deliver(state, to, Some(notice)).await;
        }
        Incoming::Notifications => {
            let items = social::notifications(&state.pool, user.id).await?;
            let msg = json!({"type": "notifications", "items": items});
            hub.send_to(user.id, conn, &msg.to_string());
        }
        Incoming::ReadNotifications { category } => {
            social::mark_read(&state.pool, user.id, category.as_deref()).await?;
            push_social(state, user.id).await;
        }
        Incoming::CallHistory => {
            let items = social::call_history(&state.pool, user.id).await?;
            hub.send_to(user.id, conn, &json!({"type": "calls", "items": items}).to_string());
        }
        Incoming::Call { to, kind } => {
            let (call, missed) = social::call(&state.pool, hub, user.id, to, &kind).await?;
            let status = if missed.is_some() { "unavailable" } else { "ringing" };
            let msg = json!({"type": "calling", "call": call, "status": status});
            hub.send_to(user.id, conn, &msg.to_string());
            if missed.is_some() {
                deliver(state, to, missed).await;
            } else {
                let ring = json!({"type": "ring", "call": call, "from": user.id,
                                  "name": user.username, "kind": kind});
                hub.send_in(to, &Room::Social, &ring.to_string());
            }
        }
        Incoming::CallAnswer { call, accept } => {
            let caller = social::answer(&state.pool, user.id, &call, accept).await?;
            let status = if accept { "answered" } else { "declined" };
            let msg = json!({"type": "call_state", "call": call, "status": status}).to_string();
            // Every tab of both people hears it, so other tabs stop ringing.
            for person in [caller, user.id] {
                hub.send_in(person, &Room::Social, &msg);
            }
        }
        Incoming::CallEnd { call } => hang_up(state, user.id, &call).await?,
        Incoming::WatchCall { call } => match social::call_room(&state.pool, user.id, &call).await {
            Ok(mut data) => {
                data["ice"] = state.config.ice();
                hub.enter(user.id, conn, Room::Call(call));
                hub.send_to(user.id, conn, &json!({"type": "call_room", "data": data}).to_string());
            }
            Err(_) => hub.send_to(user.id, conn, &json!({"type": "gone"}).to_string()),
        },
        Incoming::CallSignal { call, to, data } => {
            social::check_signal(&state.pool, user.id, to, &call).await?;
            let msg = json!({"type": "signal", "from": user.id, "name": user.username, "data": data});
            hub.send_in(to, &Room::Call(call), &msg.to_string());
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
                let over = if matches!(message, Ok(Incoming::Signal { .. } | Incoming::CallSignal { .. })) {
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
    if !state.hub.is_connected(user.id) {
        for call in social::open_calls(&state.pool, user.id).await.unwrap_or_default() {
            if let Err(e) = hang_up(&state, user.id, &call).await {
                tracing::error!(%e, "could not close a call");
            }
        }
    }
    push_presence(&state, user.id).await;
}
