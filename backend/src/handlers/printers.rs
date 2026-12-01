use axum::extract::{Path, State};
use axum::Json;
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::printer::{
    CreatePrintAgentInput, LocalDevicesResponse, PrintAgent, Printer, PrinterInput,
};
use crate::services::printer_service;
use crate::state::AppState;

pub async fn list_printers(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<Printer>>, ApiError> {
    state.require_any(
        &user,
        &[
            "passes.view",
            "passes.create",
            "cashier.view",
            "settings.view",
            "settings.manage",
        ],
    )?;
    Ok(Json(printer_service::list_printers(&state)?))
}

pub async fn create_printer(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<PrinterInput>,
) -> Result<Json<Printer>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(printer_service::create_printer(&state, input)?))
}

pub async fn update_printer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<PrinterInput>,
) -> Result<Json<Printer>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(printer_service::update_printer(&state, id, input)?))
}

pub async fn delete_printer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "settings.manage")?;
    printer_service::delete_printer(&state, id)?;
    Ok(Json(json!({ "message": "Impresora eliminada." })))
}

pub async fn test_printer(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require_any(&user, &["settings.manage", "settings.view", "passes.create"])?;
    let message = printer_service::test_printer(&state, &user, id).await?;
    Ok(Json(json!({ "message": message })))
}

pub async fn local_devices(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<LocalDevicesResponse>, ApiError> {
    state.require_any(&user, &["settings.view", "settings.manage"])?;
    Ok(Json(printer_service::detect_local_devices(&state).await?))
}

pub async fn list_agents(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<PrintAgent>>, ApiError> {
    state.require_any(&user, &["settings.view", "settings.manage"])?;
    Ok(Json(printer_service::list_agents(&state)?))
}

pub async fn create_agent(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CreatePrintAgentInput>,
) -> Result<Json<PrintAgent>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(printer_service::create_agent(&state, input)?))
}

pub async fn rotate_agent_token(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<PrintAgent>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(printer_service::rotate_agent_token(&state, id)?))
}

pub async fn delete_agent(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "settings.manage")?;
    printer_service::delete_agent(&state, id)?;
    Ok(Json(json!({ "message": "Agente puente eliminado." })))
}
