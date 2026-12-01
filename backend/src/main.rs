mod config;
mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod printing;
mod realtime;
mod repositories;
mod routes;
mod services;
mod state;
mod utils;

use std::env;
use std::fs;
use std::net::SocketAddr;

use axum::response::Html;
use axum::routing::get;
use axum::Router;
use socketioxide::SocketIo;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::config::{AppConfig, Paths};
use crate::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=warn".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    if let Err(err) = run().await {
        tracing::error!("No se pudo iniciar el servicio: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let paths = Paths::discover()?;
    let _ = fs::create_dir_all(&paths.log_dir);

    let mut config = AppConfig::load_or_create(&paths)?;
    // Overrides utiles para pruebas y despliegues puntuales (no se persisten).
    if let Ok(value) = env::var("PASES_PORT") {
        if let Ok(port) = value.parse::<u16>() {
            config.port = port;
        }
    }
    if let Ok(value) = env::var("PASES_BIND") {
        if !value.trim().is_empty() {
            config.bind_address = value;
        }
    }
    if let Ok(value) = env::var("PASES_DB") {
        if !value.trim().is_empty() {
            config.database_path = value;
        }
    }

    let open_browser = config.open_browser
        && env::var("PASES_NO_BROWSER").map(|value| value == "1").unwrap_or(false) == false;
    let bind_address = config.bind_address.clone();
    let port = config.port;
    let database_path = paths
        .resolve_db_path(&config.database_path)
        .display()
        .to_string();
    let (sio_layer, io) = SocketIo::new_layer();
    let state = AppState::new(paths.clone(), config, io.clone())?;
    realtime::configure_socketio(&io, state.jwt_secret.clone());

    let api = routes::api_router();
    let app: Router = build_app(api, &paths, state.clone(), sio_layer);

    let address = format!("{bind_address}:{port}");
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .map_err(|err| format!("No se pudo escuchar en {address}: {err}. Verifique si el puerto esta en uso."))?;

    let local_url = format!("http://localhost:{port}");
    tracing::info!("Pases Jardines del Lago iniciado en {local_url}");
    tracing::info!("Base de datos: {database_path}");
    if paths.frontend_dir.is_none() {
        tracing::warn!(
            "No se encontro el frontend compilado (frontend/dist). La API funciona, pero la interfaz no esta disponible."
        );
    }
    if bind_address == "0.0.0.0" {
        tracing::info!("Acceso en red: http://IP-DE-ESTA-PC:{port}");
    }

    if open_browser {
        let url = local_url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(900)).await;
            open_browser_window(&url);
        });
    }

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    tracing::info!("Servicio detenido.");
    Ok(())
}

fn build_app(
    api: Router<AppState>,
    paths: &Paths,
    state: AppState,
    sio_layer: socketioxide::layer::SocketIoLayer,
) -> Router {
    let api = api.layer(axum::middleware::from_fn_with_state(
        state.clone(),
        middleware::terminal::terminal_guard,
    ));

    if let Some(dir) = paths.frontend_dir.clone() {
        let index = dir.join("index.html");
        Router::new()
            .nest("/api", api)
            .route("/ws", get(realtime::ws_handler))
            .route("/ws/print-agent", get(printing::bridge::agent_ws_handler))
            .fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)))
            .layer(sio_layer)
            .layer(CorsLayer::permissive())
            .layer(TraceLayer::new_for_http())
            .with_state(state)
    } else {
        Router::new()
            .nest("/api", api)
            .route("/ws", get(realtime::ws_handler))
            .route("/ws/print-agent", get(printing::bridge::agent_ws_handler))
            .fallback(root_placeholder)
            .layer(sio_layer)
            .layer(CorsLayer::permissive())
            .layer(TraceLayer::new_for_http())
            .with_state(state)
    }
}

async fn root_placeholder() -> Html<&'static str> {
    Html(
        "<!doctype html><html lang=\"es\"><head><meta charset=\"utf-8\">\
         <title>Pases Jardines del Lago</title></head>\
         <body style=\"font-family:Georgia,serif;background:#F7F4EE;color:#1F2421;padding:48px\">\
         <h1>Pases Jardines del Lago</h1>\
         <p>El servicio de API esta activo, pero el frontend aun no esta compilado.</p>\
         <p>Ejecute <strong>scripts/iniciar.bat</strong> o <code>cd frontend &amp;&amp; npm install &amp;&amp; npm run build</code>.</p>\
         </body></html>",
    )
}

fn open_browser_window(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
