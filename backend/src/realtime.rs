use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use socketioxide::extract::{SocketRef, TryData};
use socketioxide::SocketIo;

use crate::state::AppState;
use crate::utils::time::now_string;

#[derive(Debug, Clone, Serialize)]
pub struct RealtimeEvent {
    pub event: String,
    pub data: serde_json::Value,
    pub at: String,
}

/// Configura el namespace principal de Socket.IO con validacion JWT.
pub fn configure_socketio(io: &SocketIo, jwt_secret: Arc<String>) {
    io.ns("/", move |socket: SocketRef, TryData(auth): TryData<serde_json::Value>| {
        let token = auth
            .ok()
            .and_then(|value| {
                value
                    .get("token")
                    .and_then(|t| t.as_str())
                    .map(str::to_string)
            })
            .or_else(|| {
                socket.req_parts().uri.query().and_then(|q| {
                    q.split('&').find_map(|pair| {
                        let (k, v) = pair.split_once('=')?;
                        if k == "token" && !v.is_empty() {
                            Some(v.to_string())
                        } else {
                            None
                        }
                    })
                })
            })
            .unwrap_or_default();

        if token.is_empty() || crate::middleware::auth::verify_token(&jwt_secret, &token).is_err() {
            let _ = socket.disconnect();
            return;
        }

        let _ = socket.emit(
            "connected",
            &serde_json::json!({
                "server": "pases-server",
                "protocol": "socket.io",
                "at": now_string(),
            }),
        );
    });
}

/// Publica un evento en tiempo real a todas las pantallas conectadas (Socket.IO y WebSocket).
pub fn emit(state: &AppState, event: &str, data: impl Serialize) {
    let payload = serde_json::to_value(data).unwrap_or(serde_json::Value::Null);
    let realtime_event = RealtimeEvent {
        event: event.to_string(),
        data: payload,
        at: now_string(),
    };
    let _ = state.bus.send(realtime_event.clone());
    let _ = state.io.emit(event.to_string(), &realtime_event);
    let _ = state.io.emit("realtime", &realtime_event);
}

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    pub token: String,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<WsQuery>,
) -> Response {
    if crate::middleware::auth::verify_token(&state.jwt_secret, &query.token).is_err() {
        return (StatusCode::UNAUTHORIZED, "No autorizado").into_response();
    }
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let mut receiver = state.bus.subscribe();
    let hello = serde_json::json!({
        "event": "connected",
        "data": { "server": "pases-server", "protocol": "websocket" },
        "at": now_string(),
    });
    if socket.send(Message::Text(hello.to_string())).await.is_err() {
        return;
    }

    loop {
        tokio::select! {
            event = receiver.recv() => {
                match event {
                    Ok(event) => {
                        match serde_json::to_string(&event) {
                            Ok(payload) => {
                                if socket.send(Message::Text(payload)).await.is_err() {
                                    break;
                                }
                            }
                            Err(_) => continue,
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                }
            }
            message = socket.recv() => {
                match message {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}
