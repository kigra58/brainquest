//! Real WebSocket clients against a running server.
use brainquest::{app, config::Config, database, services::auth};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::{net::SocketAddr, time::Duration};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{client::IntoClientRequest, Message},
    MaybeTlsStream, WebSocketStream,
};

type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

async fn server() -> (SocketAddr, app::AppState) {
    let pool = database::connect("sqlite::memory:").await.unwrap();
    let state = app::AppState::new(pool, Config::from_env()).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = app::router(state.clone());
    tokio::spawn(async move {
        let service = router.into_make_service_with_connect_info::<SocketAddr>();
        axum::serve(listener, service).await.unwrap();
    });
    (addr, state)
}

async fn open(addr: SocketAddr, cookie: &str, origin: &str) -> Result<Socket, String> {
    let mut request = format!("ws://{addr}/ws").into_client_request().unwrap();
    request.headers_mut().insert("cookie", cookie.parse().unwrap());
    request.headers_mut().insert("origin", origin.parse().unwrap());
    connect_async(request).await.map(|(s, _)| s).map_err(|e| e.to_string())
}

/// Registers a player and returns their cookie and connection.
async fn player(addr: SocketAddr, state: &app::AppState, name: &str) -> (i64, String, Socket) {
    let email = format!("{name}@example.com");
    let id = auth::register(state, name, &email, "correct-horse-7", "UTC").await.unwrap();
    let token = auth::create_session(state, id, false).await.unwrap();
    let cookie = format!("bq_session={token}");
    let socket = open(addr, &cookie, &format!("http://{addr}")).await.unwrap();
    (id, cookie, socket)
}

async fn send(s: &mut Socket, message: Value) {
    s.send(Message::Text(message.to_string().into())).await.unwrap();
}

/// Reads until a message of the wanted type satisfies `test`.
async fn until(s: &mut Socket, kind: &str, test: impl Fn(&Value) -> bool) -> Value {
    let read = async {
        loop {
            let Some(Ok(Message::Text(text))) = s.next().await else { continue };
            let v: Value = serde_json::from_str(&text).unwrap();
            if v["type"] == kind && test(&v) {
                return v;
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(5), read).await.expect(kind)
}

#[tokio::test]
async fn refuses_strangers_and_other_sites() {
    let (addr, state) = server().await;
    let origin = format!("http://{addr}");
    assert!(open(addr, "bq_session=nope", &origin).await.is_err());
    let (_, cookie, _socket) = player(addr, &state, "ada").await;
    assert!(open(addr, &cookie, "https://evil.example").await.is_err());
}

#[tokio::test]
async fn two_players_play_chat_call_and_see_presence() {
    let (addr, state) = server().await;
    let (ada_id, _, mut ada) = player(addr, &state, "ada").await;
    let (bob_id, _, mut bob) = player(addr, &state, "bob").await;
    let (_, _, mut eve) = player(addr, &state, "eve").await;

    send(&mut ada, json!({"type": "create", "game": "tictactoe", "private": true})).await;
    let id = until(&mut ada, "go", |_| true).await["match"].as_str().unwrap().to_string();
    send(&mut ada, json!({"type": "watch", "match": id})).await;
    let waiting = until(&mut ada, "match", |_| true).await;
    let code = waiting["data"]["code"].clone();
    assert_eq!(waiting["data"]["status"], "waiting");

    send(&mut bob, json!({"type": "join", "code": code})).await;
    send(&mut bob, json!({"type": "watch", "match": id})).await;
    let view = until(&mut bob, "match", |v| v["data"]["status"] == "active").await;
    assert_eq!(view["data"]["you"], 1);
    assert!(!view.to_string().contains("example.com"), "no email addresses are shared");

    // Outsiders can neither watch, move, chat nor ring the players.
    for message in [
        json!({"type": "watch", "match": id}),
        json!({"type": "move", "match": id, "move": {"cell": 0}}),
        json!({"type": "chat", "match": id, "text": "let me in"}),
        json!({"type": "signal", "match": id, "to": ada_id, "data": {}}),
        json!({"type": "join", "code": code}),
    ] {
        send(&mut eve, message).await;
        until(&mut eve, "error", |_| true).await;
    }

    send(&mut bob, json!({"type": "move", "match": id, "move": {"cell": 0}})).await;
    let wrong = until(&mut bob, "error", |_| true).await;
    assert_eq!(wrong["message"], "It is not your turn");
    for (turn, cell) in [0, 3, 1, 4, 2].into_iter().enumerate() {
        let socket = if turn % 2 == 0 { &mut ada } else { &mut bob };
        send(socket, json!({"type": "move", "match": id, "move": {"cell": cell}})).await;
        until(socket, "match", |v| v["data"]["state"]["cells"][cell] != 0).await;
    }
    let done = until(&mut bob, "match", |v| v["data"]["status"] == "done").await;
    assert_eq!(done["data"]["state"]["winner"], 0);

    // One player asking is not enough; the board is cleared once both have.
    send(&mut ada, json!({"type": "restart", "match": id})).await;
    let asked = until(&mut bob, "match", |v| v["data"]["state"]["restart"] == json!([0])).await;
    assert_eq!(asked["data"]["status"], "done");
    send(&mut eve, json!({"type": "restart", "match": id})).await;
    until(&mut eve, "error", |_| true).await;
    send(&mut bob, json!({"type": "restart", "match": id})).await;
    until(&mut bob, "restarted", |_| true).await;
    let fresh = until(&mut bob, "match", |v| v["data"]["status"] == "active").await;
    assert_eq!(fresh["data"]["state"]["cells"], json!([0, 0, 0, 0, 0, 0, 0, 0, 0]));

    send(&mut ada, json!({"type": "chat", "match": id, "text": "good game"})).await;
    assert_eq!(until(&mut bob, "chat", |_| true).await["line"]["text"], "good game");
    send(&mut ada, json!({"type": "signal", "match": id, "to": bob_id, "data": {"kind": "join"}}))
        .await;
    assert_eq!(until(&mut bob, "signal", |_| true).await["from"], ada_id);

    send(&mut eve, json!({"type": "lobby"})).await;
    let lobby = until(&mut eve, "lobby", |_| true).await;
    assert_eq!(lobby["data"]["online"], json!(["Ada", "Bob", "Eve"]));
    send(&mut ada, json!({"type": "status", "hidden": true})).await;
    until(&mut eve, "lobby", |v| v["data"]["online"] == json!(["Bob", "Eve"])).await;
    bob.close(None).await.unwrap();
    until(&mut eve, "lobby", |v| v["data"]["online"] == json!(["Eve"])).await;
}

#[tokio::test]
async fn typing_reaches_others_but_not_from_outsiders() {
    let (addr, state) = server().await;
    let (_, _, mut ada) = player(addr, &state, "ada").await;
    let (_, _, mut bob) = player(addr, &state, "bob").await;
    for socket in [&mut ada, &mut bob] {
        send(socket, json!({"type": "lobby"})).await;
        until(socket, "lobby", |_| true).await;
    }
    send(&mut ada, json!({"type": "typing", "match": null, "on": true})).await;
    let notice = until(&mut bob, "typing", |_| true).await;
    assert_eq!((notice["from"].as_str(), notice["on"].as_bool()), (Some("Ada"), Some(true)));

    send(&mut ada, json!({"type": "create", "game": "tictactoe", "private": true})).await;
    let id = until(&mut ada, "go", |_| true).await["match"].clone();
    send(&mut bob, json!({"type": "typing", "match": id, "on": true})).await;
    until(&mut bob, "error", |_| true).await;
}

#[tokio::test]
async fn six_players_all_chat_and_reach_each_other_for_a_call() {
    let (addr, state) = server().await;
    let mut players = Vec::new();
    for name in ["ada", "bob", "cal", "dee", "eli", "fay"] {
        let (id, _, socket) = player(addr, &state, name).await;
        players.push((id, socket));
    }
    let host = &mut players[0].1;
    send(host, json!({"type": "create", "game": "ludo", "seats": 6, "private": true})).await;
    let id = until(host, "go", |_| true).await["match"].as_str().unwrap().to_string();
    send(host, json!({"type": "watch", "match": id})).await;
    let code = until(host, "match", |_| true).await["data"]["code"].clone();
    for (_, socket) in players.iter_mut().skip(1) {
        send(socket, json!({"type": "join", "code": code})).await;
        send(socket, json!({"type": "watch", "match": id})).await;
        until(socket, "match", |_| true).await;
    }

    for from in 0..6 {
        let text = format!("hello from {from}");
        send(&mut players[from].1, json!({"type": "chat", "match": id, "text": text})).await;
        for (_, socket) in players.iter_mut() {
            until(socket, "chat", |v| v["line"]["text"] == text.as_str()).await;
        }
        for to in (0..6).filter(|&to| to != from) {
            let (sender, receiver) = (players[from].0, players[to].0);
            let message = json!({"type": "signal", "match": id, "to": receiver, "data": {}});
            send(&mut players[from].1, message).await;
            until(&mut players[to].1, "signal", |v| v["from"] == sender).await;
        }
    }
}

#[tokio::test]
async fn friends_chat_invite_and_call_and_strangers_cannot() {
    let (addr, state) = server().await;
    let (ada_id, ada_cookie, mut ada) = player(addr, &state, "ada").await;
    let (bob_id, bob_cookie, mut bob) = player(addr, &state, "bob").await;
    let (_, _, mut eve) = player(addr, &state, "eve").await;
    for socket in [&mut ada, &mut bob, &mut eve] {
        send(socket, json!({"type": "social"})).await;
        until(socket, "social", |_| true).await;
    }

    // Before they are friends nothing personal gets through.
    for message in [
        json!({"type": "message", "to": bob_id, "text": "hi"}),
        json!({"type": "messages", "with": bob_id}),
        json!({"type": "call", "to": bob_id, "kind": "voice"}),
        json!({"type": "invite", "to": bob_id, "game": "chess"}),
    ] {
        send(&mut ada, message).await;
        until(&mut ada, "error", |_| true).await;
    }

    send(&mut ada, json!({"type": "friendrequest", "to": bob_id})).await;
    let asked = until(&mut bob, "notify", |_| true).await;
    assert_eq!((asked["item"]["category"].as_str(), asked["item"]["kind"].as_str()), (Some("friend"), Some("request")));
    send(&mut bob, json!({"type": "friendrespond", "from": ada_id, "accept": true})).await;
    let mine = until(&mut ada, "social", |v| v["data"]["friends"][0]["name"] == "Bob").await;
    assert!(!mine.to_string().contains("example.com"), "no email addresses are shared");

    send(&mut ada, json!({"type": "message", "to": bob_id, "text": "game?"})).await;
    assert_eq!(until(&mut bob, "message", |_| true).await["line"]["text"], "game?");
    until(&mut bob, "social", |v| v["data"]["friends"][0]["unread"] == 1).await;
    send(&mut bob, json!({"type": "messages", "with": ada_id})).await;
    assert_eq!(until(&mut bob, "messages", |_| true).await["lines"][0]["text"], "game?");

    send(&mut ada, json!({"type": "invite", "to": bob_id, "game": "tictactoe"})).await;
    let table = until(&mut ada, "go", |_| true).await["match"].clone();
    let invite = until(&mut bob, "notify", |v| v["item"]["category"] == "game").await;
    send(&mut bob, json!({"type": "join", "code": invite["item"]["ref"]})).await;
    assert_eq!(until(&mut bob, "go", |_| true).await["match"], table);

    send(&mut ada, json!({"type": "call", "to": bob_id, "kind": "video"})).await;
    let call = until(&mut ada, "calling", |_| true).await["call"].clone();
    assert_eq!(until(&mut bob, "ring", |_| true).await["name"], "Ada");
    send(&mut eve, json!({"type": "callanswer", "call": call, "accept": true})).await;
    until(&mut eve, "error", |_| true).await;
    send(&mut bob, json!({"type": "callanswer", "call": call, "accept": true})).await;
    until(&mut ada, "call_state", |v| v["status"] == "answered").await;
    // The call screen has a connection of its own, beside the side panel's.
    let origin = format!("http://{addr}");
    let mut ada_call = open(addr, &ada_cookie, &origin).await.unwrap();
    let mut bob_call = open(addr, &bob_cookie, &origin).await.unwrap();
    for socket in [&mut ada_call, &mut bob_call] {
        send(socket, json!({"type": "watchcall", "call": call})).await;
        until(socket, "call_room", |v| v["data"]["players"].as_array().unwrap().len() == 2).await;
    }
    send(&mut ada_call, json!({"type": "callsignal", "call": call, "to": bob_id, "data": {"kind": "join"}})).await;
    assert_eq!(until(&mut bob_call, "signal", |_| true).await["from"], ada_id);
    send(&mut eve, json!({"type": "callsignal", "call": call, "to": bob_id, "data": {}})).await;
    until(&mut eve, "error", |_| true).await;
    send(&mut bob_call, json!({"type": "callend", "call": call})).await;
    until(&mut ada, "call_state", |v| v["status"] == "ended").await;
    until(&mut ada_call, "gone", |_| true).await;

    send(&mut ada, json!({"type": "callhistory"})).await;
    let history = until(&mut ada, "calls", |_| true).await;
    assert_eq!((history["items"][0]["status"].as_str(), history["items"][0]["outgoing"].as_bool()), (Some("ended"), Some(true)));

    // Someone appearing offline gets a missed call instead of a ring.
    send(&mut bob, json!({"type": "status", "hidden": true})).await;
    until(&mut ada, "social", |v| v["data"]["friends"][0]["online"] == false).await;
    send(&mut ada, json!({"type": "call", "to": bob_id, "kind": "voice"})).await;
    assert_eq!(until(&mut ada, "calling", |_| true).await["status"], "unavailable");
    until(&mut bob, "notify", |v| v["item"]["kind"] == "missed").await;

    send(&mut bob, json!({"type": "notifications"})).await;
    let saved = until(&mut bob, "notifications", |_| true).await;
    for category in ["friend", "chat", "game", "call"] {
        assert!(saved["items"].as_array().unwrap().iter().any(|n| n["category"] == category), "{category}");
    }

    send(&mut ada, json!({"type": "unfriend", "user": bob_id})).await;
    until(&mut ada, "social", |v| v["data"]["friends"] == json!([])).await;
    send(&mut ada, json!({"type": "message", "to": bob_id, "text": "still there?"})).await;
    until(&mut ada, "error", |_| true).await;
}
