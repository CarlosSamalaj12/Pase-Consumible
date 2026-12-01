use axum::extract::State;
use axum::Json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::permission::{
    permission_exists, role_exists, PermissionMatrix, PermissionUpdateInput, ROLES, PERMISSIONS,
};
use crate::realtime;
use crate::repositories::permission_repo;
use crate::state::AppState;

pub async fn matrix(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<PermissionMatrix>, ApiError> {
    state.require(&user, "permissions.manage")?;
    let conn = state.db.get()?;
    let matrix = permission_repo::list(&conn)?;
    Ok(Json(PermissionMatrix {
        roles: ROLES.iter().map(|role| role.to_string()).collect(),
        permissions: PERMISSIONS.to_vec(),
        matrix,
    }))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<PermissionUpdateInput>,
) -> Result<Json<PermissionMatrix>, ApiError> {
    state.require(&user, "permissions.manage")?;
    for update in &input.updates {
        if !role_exists(&update.role) {
            return Err(ApiError::bad_request(format!(
                "El rol {} no es valido.",
                update.role
            )));
        }
        if !permission_exists(&update.permission) {
            return Err(ApiError::bad_request(format!(
                "El permiso {} no es valido.",
                update.permission
            )));
        }
        if update.role == "ADMIN" && !update.allowed {
            return Err(ApiError::bad_request(
                "El rol ADMIN siempre conserva todos los permisos.",
            ));
        }
    }

    let conn = state.db.get()?;
    for update in &input.updates {
        permission_repo::set(&conn, &update.role, &update.permission, update.allowed)?;
    }
    let matrix = permission_repo::list(&conn)?;
    realtime::emit(&state, "permissions.changed", serde_json::json!({}));
    Ok(Json(PermissionMatrix {
        roles: ROLES.iter().map(|role| role.to_string()).collect(),
        permissions: PERMISSIONS.to_vec(),
        matrix,
    }))
}
