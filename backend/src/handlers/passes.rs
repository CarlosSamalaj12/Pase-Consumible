use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::pass::{
    CancelInput, CreatePassInput, LiquidateInput, PassDetail, PassFilters, PassListResponse,
    PassWithDaily, PrintTicket, SetStatusInput, UpdatePassInput, VerifyInput,
};
use crate::models::printer::{DirectPrintInput, DirectPrintResponse};
use crate::services::{pass_service, printer_service};
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(filters): Query<PassFilters>,
) -> Result<Json<PassListResponse>, ApiError> {
    state.require_any(&user, &["passes.view", "cashier.view"])?;
    Ok(Json(pass_service::list(&state, filters)?))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CreatePassInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "passes.create")?;
    Ok(Json(pass_service::create(&state, &user, input)?))
}

pub async fn detail(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<PassDetail>, ApiError> {
    state.require_any(&user, &["passes.view", "cashier.view"])?;
    Ok(Json(pass_service::detail(&state, id)?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<UpdatePassInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "passes.edit")?;
    Ok(Json(pass_service::update(&state, &user, id, input)?))
}

pub async fn liquidate(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<LiquidateInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "cashier.liquidate")?;
    Ok(Json(pass_service::liquidate(&state, &user, id, input)?))
}

pub async fn cancel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<CancelInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "passes.cancel")?;
    Ok(Json(pass_service::cancel(&state, &user, id, input)?))
}

pub async fn set_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<SetStatusInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "cashier.liquidate")?;
    Ok(Json(pass_service::set_status(&state, &user, id, input)?))
}

pub async fn verify(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<VerifyInput>,
) -> Result<Json<PassWithDaily>, ApiError> {
    state.require(&user, "reports.verify")?;
    Ok(Json(pass_service::verify(&state, &user, id, input)?))
}

pub async fn print(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<PrintTicket>, ApiError> {
    state.require_any(&user, &["passes.view", "passes.reprint", "cashier.view"])?;
    Ok(Json(pass_service::print_ticket(&state, &user, id)?))
}

pub async fn print_direct(
    State(state): State<AppState>,
    user: AuthUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
    input: Option<Json<DirectPrintInput>>,
) -> Result<Json<DirectPrintResponse>, ApiError> {
    state.require_any(&user, &["passes.view", "passes.reprint", "cashier.view"])?;
    let terminal_key = headers
        .get("x-terminal-key")
        .and_then(|v| v.to_str().ok());
    let payload = input.map(|j| j.0).unwrap_or_default();
    Ok(Json(
        printer_service::print_pass_direct(&state, &user, id, payload, terminal_key).await?,
    ))
}
