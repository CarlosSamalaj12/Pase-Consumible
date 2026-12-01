use axum::extract::{Path, State};
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::user::{CreateUserInput, ResetPasswordInput, UpdateUserInput, User};
use crate::services::user_service;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<User>>, ApiError> {
    state.require_any(&user, &["users.view", "users.manage"])?;
    Ok(Json(user_service::list(&state)?))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<CreateUserInput>,
) -> Result<Json<User>, ApiError> {
    state.require(&user, "users.manage")?;
    Ok(Json(user_service::create(&state, input)?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<UpdateUserInput>,
) -> Result<Json<User>, ApiError> {
    state.require(&user, "users.manage")?;
    Ok(Json(user_service::update(&state, &user, id, input)?))
}

pub async fn reset_password(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ResetPasswordInput>,
) -> Result<Json<serde_json::Value>, ApiError> {
    state.require(&user, "users.manage")?;
    user_service::reset_password(&state, id, input)?;
    Ok(Json(serde_json::json!({
        "message": "Contrasena restablecida correctamente."
    })))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<User>, ApiError> {
    state.require(&user, "users.manage")?;
    Ok(Json(user_service::delete(&state, &user, id)?))
}
