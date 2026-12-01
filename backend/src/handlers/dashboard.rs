use axum::extract::{Query, State};
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::dashboard::{DashboardQuery, DashboardResponse};
use crate::services::dashboard_service;
use crate::state::AppState;

pub async fn today(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<DashboardQuery>,
) -> Result<Json<DashboardResponse>, ApiError> {
    state.require_any(
        &user,
        &["dashboard.view", "passes.view", "cashier.view", "reports.view"],
    )?;
    Ok(Json(dashboard_service::today(&state, query)?))
}
