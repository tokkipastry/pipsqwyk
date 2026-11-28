use crate::user::{User, UserAuth};
use crate::websocket_message::WebsocketMessage;
use axum::Router;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{Mutex, mpsc};

mod config;
mod database;
mod message;
mod user;
mod websocket_message;

#[derive(Clone)]
struct AppState {
    #[allow(dead_code)]
    config: config::Config,
    db: database::Database,
    connections: Connections,
}

#[tokio::main]
async fn main() {
    let config = config::Config::new();
    let db = database::Database::new(&config).await.unwrap();
    let state = AppState {
        config,
        db,
        connections: Connections::new(),
    };

    let user_routes = Router::new()
        .route("/create", post(user_create))
        .route("/delete", get(user_delete));

    let fed_routes = Router::new()
        .route("/send", post(fed_send))
        .route("/verify", get(fed_verify));

    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .route("/", get(|| async { "Sniff! Squeak!" }))
        .nest("/user", user_routes)
        .nest("/feed", fed_routes)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn user_create(State(state): State<AppState>, password: String) -> impl IntoResponse {
    let user = User::new(getrandom::u32().unwrap(), Some(UserAuth::new(&password)));

    let user = state.db.add_user(user).await.unwrap();
    user.to_string()
}

async fn user_delete(State(_): State<AppState>, id: String) -> impl IntoResponse {
    let _ = id;
    "not implemented".to_string()
}

async fn fed_send(State(_): State<AppState>) -> impl IntoResponse {
    "not implemented".to_string()
}

async fn fed_verify(State(_): State<AppState>) -> impl IntoResponse {
    "not implemented".to_string()
}

#[derive(Clone)]
struct Connections(Arc<Mutex<HashMap<u32, UnboundedSender<String>>>>);

impl Connections {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(HashMap::new())))
    }

    pub async fn insert(&self, id: u32, sender: UnboundedSender<String>) {
        self.0.lock().await.insert(id, sender);
    }

    pub async fn remove(&self, id: u32) {
        self.0.lock().await.remove(&id);
    }

    pub async fn send_to(&self, id: u32, msg: &WebsocketMessage) -> bool {
        match self.0.lock().await.get(&id) {
            Some(tx) => tx.send(serde_json::to_string(msg).unwrap()).is_ok(),
            None => false,
        }
    }
}

async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(ws: WebSocket, state: AppState) {
    let (mut sink, mut stream) = ws.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    let out = tokio::spawn(async move {
        while let Some(json) = rx.recv().await {
            if sink.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    let mut authed: Option<u32> = None;

    while let Some(Ok(msg)) = stream.next().await {
        let Message::Text(t) = msg else { continue };
        let Ok(parsed) = serde_json::from_str::<WebsocketMessage>(&t) else {
            continue;
        };

        match parsed {
            WebsocketMessage::Login { id, password } => {
                if authed.is_some() {
                    continue;
                }

                let ok = match state.db.get_user(id).await {
                    Some(user) => user.verify(&password),
                    None => false,
                };

                if ok {
                    authed = Some(id);
                    state.connections.insert(id, tx.clone()).await;
                    tx.clone().send("{\"login\":true}".into()).ok();
                } else {
                    tx.send("{\"login\":false}".into()).ok();
                }
            }

            WebsocketMessage::ChangePassword {
                id,
                password,
                new_password,
            } => {
                let user = if let Some(u) = state.db.get_user(id).await {
                    u
                } else {
                    tx.send("{\"error\":\"unknown user\"}".into()).ok();
                    continue;
                };

                if !user.verify(&password) {
                    tx.send("{\"error\":\"incorrect password\"}".into()).ok();
                    continue;
                }

                let mut user = user; // make mutable now
                user.new_password(&new_password);
                state.db.change_user(user).await.unwrap();
            }

            WebsocketMessage::DeleteUser { id, password } => {
                let user = if let Some(u) = state.db.get_user(id).await {
                    u
                } else {
                    tx.send("{\"error\":\"unknown user\"}".into()).ok();
                    continue;
                };

                if !user.verify(&password) {
                    tx.send("{\"error\":\"incorrect password\"}".into()).ok();
                    continue;
                }

                state.db.delete_user_by_id(user.get_id()).await.unwrap();
            }

            WebsocketMessage::SendMessage(p_message) => {
                if authed.is_none() {
                    tx.send("{\"error\":\"unauthenticated\"}".into()).ok();
                    continue;
                };

                let msg = p_message;

                let delivered = state
                    .connections
                    .send_to(msg.receiving_user, &WebsocketMessage::SendMessage(msg))
                    .await;

                if !delivered {
                    // TODO: federate (receiving_server != us) or store offline
                }
            }
        }
    }

    if let Some(id) = authed {
        state.connections.remove(id).await;
    }
    out.abort();
}
