#[path = "../printing/transport.rs"]
mod transport;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Clone, Deserialize)]
struct AgentConfig {
    server_url: String,
    token: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum ServerMsg {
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

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
enum ClientMsg {
    #[serde(rename = "hello")]
    Hello { printers: Vec<String> },
    #[serde(rename = "heartbeat")]
    Heartbeat { printers: Vec<String> },
    #[serde(rename = "print_result")]
    PrintResult {
        job_id: String,
        ok: bool,
        error: Option<String>,
    },
}

fn load_config() -> Result<AgentConfig, String> {
    let args: Vec<String> = env::args().collect();
    let mut cli_server = None;
    let mut cli_token = None;
    let mut cli_config = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--server" if i + 1 < args.len() => {
                cli_server = Some(args[i + 1].clone());
                i += 2;
            }
            "--token" if i + 1 < args.len() => {
                cli_token = Some(args[i + 1].clone());
                i += 2;
            }
            "--config" if i + 1 < args.len() => {
                cli_config = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            _ => i += 1,
        }
    }

    if let (Some(server_url), Some(token)) = (cli_server, cli_token) {
        return Ok(AgentConfig { server_url, token });
    }

    if let (Ok(server_url), Ok(token)) = (
        env::var("PASES_AGENT_SERVER"),
        env::var("PASES_AGENT_TOKEN"),
    ) {
        if !server_url.trim().is_empty() && !token.trim().is_empty() {
            return Ok(AgentConfig { server_url, token });
        }
    }

    let mut candidates = Vec::new();
    if let Some(p) = cli_config {
        candidates.push(p);
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("data").join("print-agent.json"));
        candidates.push(cwd.join("print-agent.json"));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("print-agent.json"));
        }
    }

    for path in &candidates {
        if path.is_file() {
            let raw = fs::read_to_string(path)
                .map_err(|err| format!("No se pudo leer {}: {err}", path.display()))?;
            let cfg: AgentConfig = serde_json::from_str(&raw)
                .map_err(|err| format!("JSON invalido en {}: {err}", path.display()))?;
            if cfg.server_url.trim().is_empty() || cfg.token.trim().is_empty() {
                return Err(format!(
                    "{} debe definir server_url y token.",
                    path.display()
                ));
            }
            return Ok(cfg);
        }
    }

    Err(
        "No se encontro print-agent.json. Copie la configuracion desde Configuracion -> Impresion -> Agentes Puente y guardela en data\\print-agent.json."
            .into(),
    )
}

fn build_ws_url(server_url: &str, token: &str) -> String {
    let base = server_url.trim().trim_end_matches('/');
    let ws_base = if let Some(rest) = base.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = base.strip_prefix("http://") {
        format!("ws://{rest}")
    } else if base.starts_with("ws://") || base.starts_with("wss://") {
        base.to_string()
    } else {
        format!("ws://{base}")
    };
    format!("{ws_base}/ws/print-agent?token={}", token.trim())
}

#[tokio::main]
async fn main() {
    let cfg = match load_config() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("[pases-print-agent] ERROR: {err}");
            std::process::exit(1);
        }
    };

    let ws_url = build_ws_url(&cfg.server_url, &cfg.token);
    println!(
        "[pases-print-agent] Iniciando puente hacia {}",
        cfg.server_url.trim()
    );

    let mut attempt: u32 = 0;
    loop {
        match tokio_tungstenite::connect_async(&ws_url).await {
            Ok((ws_stream, _)) => {
                attempt = 0;
                println!("[pases-print-agent] Conectado al servidor.");
                if let Err(err) = run_session(ws_stream).await {
                    eprintln!("[pases-print-agent] Conexion cerrada: {err}");
                }
            }
            Err(err) => {
                eprintln!("[pases-print-agent] No se pudo conectar: {err}");
            }
        }

        attempt = attempt.saturating_add(1);
        let delay = (1u64 << attempt.min(4)).min(15);
        println!("[pases-print-agent] Reintentando en {delay}s...");
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }
}

async fn run_session(
    ws_stream: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> Result<(), String> {
    let (mut writer, mut reader) = ws_stream.split();

    let printers = tokio::task::spawn_blocking(transport::list_local_windows_printers)
        .await
        .unwrap_or_default();
    let hello = serde_json::to_string(&ClientMsg::Hello { printers })
        .map_err(|err| err.to_string())?;
    writer
        .send(Message::Text(hello))
        .await
        .map_err(|err| err.to_string())?;

    let mut heartbeat = tokio::time::interval(Duration::from_secs(45));
    heartbeat.tick().await;

    loop {
        tokio::select! {
            _ = heartbeat.tick() => {
                let printers = tokio::task::spawn_blocking(transport::list_local_windows_printers)
                    .await
                    .unwrap_or_default();
                if let Ok(raw) = serde_json::to_string(&ClientMsg::Heartbeat { printers }) {
                    if writer.send(Message::Text(raw)).await.is_err() {
                        return Err("Error al enviar heartbeat.".into());
                    }
                }
            }
            msg = reader.next() => {
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<ServerMsg>(&text) {
                            Ok(ServerMsg::Welcome { agent_id, agent_name }) => {
                                println!("[pases-print-agent] Autenticado como '{agent_name}' (id={agent_id}).");
                            }
                            Ok(ServerMsg::PrintJob {
                                job_id,
                                connection_type,
                                host,
                                port,
                                local_printer_name,
                                doc_name,
                                payload_base64,
                            }) => {
                                let res = execute_job(
                                    &connection_type,
                                    &host,
                                    port,
                                    &local_printer_name,
                                    &doc_name,
                                    &payload_base64,
                                ).await;
                                let (ok, error) = match res {
                                    Ok(()) => {
                                        println!("[pases-print-agent] Trabajo {job_id} impreso ({connection_type}).");
                                        (true, None)
                                    }
                                    Err(err) => {
                                        eprintln!("[pases-print-agent] Error en trabajo {job_id}: {err}");
                                        (false, Some(err))
                                    }
                                };
                                if let Ok(raw) = serde_json::to_string(&ClientMsg::PrintResult { job_id, ok, error }) {
                                    let _ = writer.send(Message::Text(raw)).await;
                                }
                            }
                            Err(_) => {}
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        let _ = writer.send(Message::Pong(payload)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => {
                        return Err("El servidor cerro la conexion.".into());
                    }
                    Some(Err(err)) => return Err(err.to_string()),
                    _ => {}
                }
            }
        }
    }
}

async fn execute_job(
    connection_type: &str,
    host: &str,
    port: u16,
    local_printer_name: &str,
    doc_name: &str,
    payload_base64: &str,
) -> Result<(), String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(payload_base64.trim())
        .map_err(|_| "Datos ESC/POS invalidos.".to_string())?;

    match connection_type {
        "NETWORK" => transport::send_tcp(host, port, &bytes).await,
        "LOCAL" => transport::send_local_raw(local_printer_name, doc_name, bytes).await,
        other => Err(format!("Tipo de conexion no soportado por el agente: {other}")),
    }
}
