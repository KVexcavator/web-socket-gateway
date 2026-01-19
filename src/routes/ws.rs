use axum::{
    extract::{
        ws::{WebSocket, WebSocketUpgrade, Message},
        State, Query,
    },
    response::IntoResponse,
};
use tokio::{
    time::{Duration, interval},
    sync::mpsc,
};
use crate::state::AppState;
use tracing::{info, warn};
use serde::Deserialize;
use jsonwebtoken::{decode, DecodingKey, Validation};
use dashmap::DashSet;

// WS COMMANDS (from client)
#[derive(Debug, Deserialize)]
#[serde(tag = "action")]
pub enum WsCommand {
    #[serde(rename = "subscribe")]
    Subscribe {
        observable_name: String,
        observable_id: String,
    },

    #[serde(rename = "unsubscribe")]
    Unsubscribe {
        observable_name: String,
        observable_id: String,
    },
}

// WS QUERY PARAMS
#[derive(Deserialize)]
pub struct WsQuery {
    token: String,
}

// JWT CLAIMS
#[derive(Debug, Deserialize)]
struct Claims {
    sub: String, // user_id
}

/// WS HANDLER
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(q): Query<WsQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let token = q.token.clone();
    ws.on_upgrade(move |socket| handle_socket(socket, token, state))
}

async fn handle_socket(
    mut socket: WebSocket,
    token: String,
    state: AppState,
) {
    // ---- JWT ----
    let secret = state.config.jwt_secret.as_bytes();
    let claims = match decode::<Claims>(
        &token,
        &DecodingKey::from_secret(secret),
        &Validation::default(),
    ) {
        Ok(data) => data.claims,
        Err(err) => {
            warn!("JWT error: {:?}", err);
            let _ = socket.send(Message::Close(None)).await;
            return;
        }
    };

    let user_id = claims.sub;

    info!(user_id = %user_id, "ws upgrade completed");

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    // ---- register connection ----
    state
        .connections
        .entry(user_id.clone())
        .or_default()
        .push(tx);

    info!(user_id = %user_id, "ws connected");

    let mut heartbeat = interval(Duration::from_secs(30));

    // ---- main loop ----
    loop {
        tokio::select! {
            _ = heartbeat.tick() => {
                if socket.send(Message::Ping(vec![])).await.is_err() {
                    warn!(user_id = &user_id, "ws ping failed, disconnecting");
                    break;
                }
            }

            Some(event) = rx.recv() => {
                let _ = socket.send(Message::Text(event)).await;
            }

            msg = socket.recv() => {
                let msg = match msg {
                    Some(Ok(msg)) => msg,
                    Some(Err(err)) => {
                        warn!(user_id = &user_id, "ws recv error: {:?}", err);
                        break;
                    }
                    None => {
                        info!(user_id = &user_id, "client disconnected");
                        break;
                    }
                };

                match msg {
                    Message::Text(text) => {
                        match serde_json::from_str::<WsCommand>(&text) {
                            Ok(cmd) => handle_command(cmd, &user_id, &state),
                            Err(err) => {
                                warn!(user_id = %user_id, "bad ws command: {:?}", err)
                            }
                        }
                    }
                    Message::Close(_) => break,
                    Message::Ping(p) => {
                        let _ = socket.send(Message::Pong(p)).await;
                    }
                    Message::Pong(_) => {}
                    _ => {}
                }
            }
        }
    }

    // ---- disconnect ----
    if let Some(mut conns) = state.connections.get_mut(&user_id) {
        conns.retain(|_| true); // sender умрёт сам
        if conns.is_empty() {
            state.connections.remove(&user_id);
        }
    }

    cleanup_user(&user_id, &state);
}

// HELPERS

pub fn observable_key(name: &str, id: &str) -> String {
    format!("{}:{}", name, id)
}

pub fn handle_command(cmd: WsCommand, user_id: &str, state: &AppState) {
    match cmd {
        WsCommand::Subscribe { observable_name, observable_id } => {
            let key = observable_key(&observable_name, &observable_id);
            let inserted = state
                .subscriptions
                .entry(key.clone())
                .or_insert_with(DashSet::new)
                .insert(user_id.to_string());

            if inserted {
                info!(
                    user_id = user_id,
                    observable_name = observable_name,
                    observable_id = observable_id,
                    "user subscribed"
                );
            }
        }

        WsCommand::Unsubscribe { observable_name, observable_id } => {
            let key = observable_key(&observable_name, &observable_id);
            let mut empty = false;

            if let Some(set) = state.subscriptions.get(&key) {
                if set.remove(user_id).is_some() {
                    info!(
                        user_id = user_id,
                        observable_name = observable_name,
                        observable_id = observable_id,
                        "user unsubscribed"
                    );
                }
                empty = set.is_empty();
            }

            if empty {
                state.subscriptions.remove(&key);
            }
        }
    }
}

pub fn cleanup_user(user_id: &str, state: &AppState) {
    let keys: Vec<String> = state.subscriptions
        .iter()
        .filter(|entry| entry.value().contains(user_id))
        .map(|entry| entry.key().clone())
        .collect();

    for key in keys {
        let mut should_remove = false;

        {
            if let Some(set) = state.subscriptions.get(&key) {
                set.remove(user_id);
                should_remove = set.is_empty();
            }
        }

        if should_remove {
            state.subscriptions.remove(&key);
        }
    }

    info!(user_id = user_id, "ws disconnected, cleaned subscriptions");
}
