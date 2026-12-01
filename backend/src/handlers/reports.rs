use axum::extract::{Query, State};
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::pass::{PassFilters, PassListResponse, SellerOption};
use crate::services::report_service;
use crate::state::AppState;

pub async fn query(
    State(state): State<AppState>,
    user: AuthUser,
    Query(filters): Query<PassFilters>,
) -> Result<Json<PassListResponse>, ApiError> {
    state.require(&user, "reports.view")?;
    Ok(Json(report_service::query(&state, filters)?))
}

pub async fn sellers(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<SellerOption>>, ApiError> {
    state.require(&user, "reports.view")?;
    Ok(Json(report_service::sellers(&state)?))
}
