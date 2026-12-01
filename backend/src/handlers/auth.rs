use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::models::auth::{
    AuthUser, ChangePasswordInput, LoginInput, LoginResponse, MeResponse,
};
use crate::repositories::{permission_repo, user_repo};
use crate::services::auth_service;
use crate::state::AppState;

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<Json<LoginResponse>, ApiError> {
    Ok(Json(auth_service::login(&state, input)?))
}

pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<MeResponse>, ApiError> {
    let conn = state.db.get()?;
    let db_user = user_repo::find_user_by_id(&conn, user.id)?
        .ok_or_else(|| ApiError::unauthorized("La sesion ya no es valida."))?;
    let permissions = permission_repo::allowed_for_role(&conn, &db_user.role)?;
    Ok(Json(MeResponse {
        user: db_user,
        permissions,
    }))
}

pub async fn change_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ChangePasswordInput>,
) -> Result<Json<Value>, ApiError> {
    auth_service::change_password(&state, &user, input)?;
    Ok(Json(json!({ "message": "Contrasena actualizada correctamente." })))
}

pub async fn logout() -> Json<Value> {
    Json(json!({ "message": "Sesion cerrada." }))
}
