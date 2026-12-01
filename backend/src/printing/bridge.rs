use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};

use crate::error::ApiError;
use crate::models::printer::Printer;
use crate::realtime;
use crate::repositories::printer_repo;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerToAgentMsg {
    #[serde(rename = "welcome")]
    Welcome { agent_id: i64, agent_name: String },
    #[serde(rename = "print_job")]
    PrintJob {
        job_id: String,
        connection_type: String,
        host: String,
        port: u16,
        local_printer_name: String,
        doc_name: String,
        payload_base64: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AgentToServerMsg {
    #[serde(rename = "hello")]
    Hello {
        #[serde(default)]
        printers: Vec<String>,
    },
    #[serde(rename = "heartbeat")]
    Heartbeat {
        #[serde(default)]
        printers: Vec<String>,
    },
    #[serde(rename = "print_result")]
    PrintResult {
        job_id: String,
        ok: bool,
        #[serde(default)]
        error: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct ConnectedAgent {
    pub sender: mpsc::UnboundedSender<String>,
    pub printers: Vec<String>,
}

#[derive(Default)]
pub struct PrintBridgeHub {
    agents: RwLock<HashMap<i64, ConnectedAgent>>,
    pending: RwLock<HashMap<String, oneshot::Sender<Result<(), String>>>>,
}

impl PrintBridgeHub {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn is_online(&self, agent_id: i64) -> bool {
        self.agents
            .read()
            .map(|guard| guard.contains_key(&agent_id))
            .unwrap_or(false)
    }

    pub fn online_printers_for(&self, agent_id: i64) -> Option<Vec<String>> {
        self.agents
            .read()
            .ok()
            .and_then(|guard| guard.get(&agent_id).map(|a| a.printers.clone()))
    }

    fn register(&self, agent_id: i64, sender: mpsc::UnboundedSender<String>) {
        if let Ok(mut guard) = self.agents.write() {
            guard.insert(
                agent_id,
                ConnectedAgent {
                    sender,
                    printers: Vec::new(),
                },
            );
        }
    }

    fn update_printers(&self, agent_id: i64, printers: Vec<String>) {
        if let Ok(mut guard) = self.agents.write() {
            if let Some(entry) = guard.get_mut(&agent_id) {
                entry.printers = printers;
            }
        }
    }

    fn unregister(&self, agent_id: i64) {
        if let Ok(mut guard) = self.agents.write() {
            guard.remove(&agent_id);
        }
    }

    fn resolve_job(&self, job_id: &str, result: Result<(), String>) {
        if let Ok(mut guard) = self.pending.write() {
            if let Some(tx) = guard.remove(job_id) {
                let _ = tx.send(result);
            }
        }
    }

    /// Despacha un trabajo de impresion ESC/POS a un agente puente conectado y espera confirmacion.
    pub async fn dispatch(
        &self,
        printer: &Printer,
        doc_name: &str,
        payload: &[u8],
    ) -> Result<(), ApiError> {
        let sender = {
            let guard = self
                .agents
                .read()
                .map_err(|_| ApiError::internal("No se pudo acceder al hub de agentes."))?;
            if let Some(target_id) = printer.bridge_agent_id {
                guard.get(&target_id).map(|a| a.sender.clone()).ok_or_else(|| {
                    ApiError::conflict(
                        "El agente puente asignado a esta impresora esta sin conexion. Verifique pases-print-agent en la PC del hotel.",
                    )
                })?
            } else {
                guard
                    .values()
                    .next()
                    .map(|a| a.sender.clone())
                    .ok_or_else(|| {
                        ApiError::conflict(
                            "No hay ningun agente puente conectado al servidor. Inicie pases-print-agent en una PC de la red local del hotel.",
                        )
                    })?
            }
        };

        let job_id = uuid::Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        {
            let mut guard = self
                .pending
                .write()
                .map_err(|_| ApiError::internal("No se pudo registrar el trabajo de impresion."))?;
            guard.insert(job_id.clone(), tx);
        }

        let msg = ServerToAgentMsg::PrintJob {
            job_id: job_id.clone(),
            connection_type: printer.connection_type.clone(),
            host: printer.host.clone(),
            port: printer.port,
            local_printer_name: printer.local_printer_name.clone(),
            doc_name: doc_name.to_string(),
            payload_base64: base64::engine::general_purpose::STANDARD.encode(payload),
        };
        let raw = serde_json::to_string(&msg)
            .map_err(|_| ApiError::internal("No se pudo serializar el trabajo de impresion."))?;

        if sender.send(raw).is_err() {
            if let Ok(mut guard) = self.pending.write() {
                guard.remove(&job_id);
            }
            return Err(ApiError::conflict(
                "La conexion con el agente puente se interrumpio. Reintente en unos segundos.",
            ));
        }

        match tokio::time::timeout(Duration::from_secs(12), rx).await {
            Ok(Ok(Ok(()))) => Ok(()),
            Ok(Ok(Err(err))) => Err(ApiError::bad_request(err)),
            Ok(Err(_)) => Err(ApiError::conflict(
                "El agente puente cerro la conexion antes de confirmar la impresion.",
            )),
            Err(_) => {
                if let Ok(mut guard) = self.pending.write() {
                    guard.remove(&job_id);
                }
                Err(ApiError::conflict(
                    "Tiempo de espera agotado esperando confirmacion del agente puente.",
                ))
            }
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AgentWsQuery {
    pub token: String,
}

/// Endpoint WebSocket para que pases-print-agent.exe se conecte al servidor (Local o VPS).
pub async fn agent_ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Query(query): Query<AgentWsQuery>,
) -> Response {
    let token = query.token.trim().to_string();
    if token.is_empty() {
        return (StatusCode::UNAUTHORIZED, "Token de agente requerido").into_response();
    }
    let agent = match state
        .db
        .get()
        .and_then(|conn| printer_repo::find_agent_by_token(&conn, &token))
    {
        Ok(Some(agent)) if agent.active => agent,
        _ => return (StatusCode::UNAUTHORIZED, "Token de agente invalido").into_response(),
    };

    ws.on_upgrade(move |socket| handle_agent_socket(socket, state, agent.id, agent.name))
}

async fn handle_agent_socket(
    mut socket: WebSocket,
    state: AppState,
    agent_id: i64,
    agent_name: String,
) {
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    state.print_bridge.register(agent_id, tx);
    if let Ok(conn) = state.db.get() {
        let _ = printer_repo::update_agent_presence(&conn, agent_id, None);
    }
    realtime::emit(
        &state,
        "printers.changed",
        serde_json::json!({ "agent_id": agent_id, "online": true }),
    );
    tracing::info!("Agente puente conectado: {} (id={})", agent_name, agent_id);

    let welcome = ServerToAgentMsg::Welcome {
        agent_id,
        agent_name: agent_name.clone(),
    };
    if let Ok(raw) = serde_json::to_string(&welcome) {
        if socket.send(Message::Text(raw)).await.is_err() {
            state.print_bridge.unregister(agent_id);
            return;
        }
    }

    loop {
        tokio::select! {
            outbound = rx.recv() => {
                match outbound {
                    Some(text) => {
                        if socket.send(Message::Text(text)).await.is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
            inbound = socket.recv() => {
                match inbound {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(msg) = serde_json::from_str::<AgentToServerMsg>(&text) {
                            match msg {
                                AgentToServerMsg::Hello { printers }
                                | AgentToServerMsg::Heartbeat { printers } => {
                                    state.print_bridge.update_printers(agent_id, printers.clone());
                                    if let Ok(conn) = state.db.get() {
                                        let _ = printer_repo::update_agent_presence(&conn, agent_id, Some(&printers));
                                    }
                                    realtime::emit(
                                        &state,
                                        "printers.changed",
                                        serde_json::json!({ "agent_id": agent_id, "online": true }),
                                    );
                                }
                                AgentToServerMsg::PrintResult { job_id, ok, error } => {
                                    let res = if ok {
                                        Ok(())
                                    } else {
                                        Err(error.unwrap_or_else(|| "La impresora rechazo el trabajo.".into()))
                                    };
                                    state.print_bridge.resolve_job(&job_id, res);
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }

    state.print_bridge.unregister(agent_id);
    realtime::emit(
        &state,
        "printers.changed",
        serde_json::json!({ "agent_id": agent_id, "online": false }),
    );
    tracing::info!("Agente puente desconectado: {} (id={})", agent_name, agent_id);
}
