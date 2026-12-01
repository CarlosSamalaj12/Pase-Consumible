use std::net::SocketAddr;

use axum::extract::{ConnectInfo, Path, State};
use axum::http::HeaderMap;
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::terminal::{RegisterTerminalInput, Terminal, UpdateTerminalInput};
use crate::services::terminal_service;
use crate::state::AppState;

fn client_ip(headers: &HeaderMap, addr: SocketAddr) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| addr.ip().to_string())
}

pub async fn register(
    State(state): State<AppState>,
    _user: AuthUser,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(input): Json<RegisterTerminalInput>,
) -> Result<Json<Terminal>, ApiError> {
    let ip = client_ip(&headers, addr);
    Ok(Json(terminal_service::register(&state, input, &ip)?))
}

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Terminal>>, ApiError> {
    state.require_any(&user, &["terminals.view", "terminals.manage"])?;
    Ok(Json(terminal_service::list(&state)?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<UpdateTerminalInput>,
) -> Result<Json<Terminal>, ApiError> {
    state.require(&user, "terminals.manage")?;
    Ok(Json(terminal_service::update(&state, id, input)?))
}

pub async fn approve(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Terminal>, ApiError> {
    state.require(&user, "terminals.manage")?;
    Ok(Json(terminal_service::approve(&state, &user, id)?))
}

pub async fn block(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Terminal>, ApiError> {
    state.require(&user, "terminals.manage")?;
    Ok(Json(terminal_service::block(&state, id)?))
}
