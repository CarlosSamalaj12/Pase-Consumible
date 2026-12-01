use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::permission::role_exists;
use crate::models::user::{
    CreateUserInput, ResetPasswordInput, UpdateUserInput, User,
};
use crate::repositories::user_repo;
use crate::state::AppState;
use crate::utils::password::hash_password;
use crate::utils::validation;

pub fn list(state: &AppState) -> Result<Vec<User>, ApiError> {
    let conn = state.db.get()?;
    user_repo::list(&conn)
}

pub fn create(state: &AppState, input: CreateUserInput) -> Result<User, ApiError> {
    let username = validation::username(&input.username)?;
    let full_name = validation::required_upper(&input.full_name, "nombre completo", 90)?;
    if !role_exists(&input.role) {
        return Err(ApiError::bad_request("El rol seleccionado no es valido."));
    }
    validation::password(&input.password)?;

    let conn = state.db.get()?;
    if user_repo::username_taken(&conn, &username)? {
        return Err(ApiError::conflict("Ese nombre de usuario ya existe."));
    }
    let hash = hash_password(&input.password)?;
    user_repo::create(&conn, &username, &full_name, &input.role, &hash)
}

pub fn update(
    state: &AppState,
    actor: &AuthUser,
    id: i64,
    input: UpdateUserInput,
) -> Result<User, ApiError> {
    let full_name = validation::required_upper(&input.full_name, "nombre completo", 90)?;
    if !role_exists(&input.role) {
        return Err(ApiError::bad_request("El rol seleccionado no es valido."));
    }

    let conn = state.db.get()?;
    let existing = user_repo::find_user_by_id(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Usuario no encontrado."))?;
    if id == actor.id && !input.active {
        return Err(ApiError::conflict("No puede desactivar su propio usuario."));
    }
    if existing.role == "ADMIN"
        && existing.active
        && (input.role != "ADMIN" || !input.active)
        && user_repo::count_active_admins(&conn)? <= 1
    {
        return Err(ApiError::conflict(
            "Debe existir al menos un administrador activo.",
        ));
    }
    user_repo::update(&conn, id, &full_name, &input.role, input.active)
}

pub fn reset_password(state: &AppState, id: i64, input: ResetPasswordInput) -> Result<(), ApiError> {
    validation::password(&input.new_password)?;
    let conn = state.db.get()?;
    if user_repo::find_user_by_id(&conn, id)?.is_none() {
        return Err(ApiError::not_found("Usuario no encontrado."));
    }
    let hash = hash_password(&input.new_password)?;
    user_repo::update_password(&conn, id, &hash)
}

/// Borrado logico: el historial de pases conserva el vendedor.
pub fn delete(state: &AppState, actor: &AuthUser, id: i64) -> Result<User, ApiError> {
    if id == actor.id {
        return Err(ApiError::conflict("No puede eliminar su propio usuario."));
    }
    let conn = state.db.get()?;
    let existing = user_repo::find_user_by_id(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Usuario no encontrado."))?;
    if existing.role == "ADMIN"
        && existing.active
        && user_repo::count_active_admins(&conn)? <= 1
    {
        return Err(ApiError::conflict(
            "Debe existir al menos un administrador activo.",
        ));
    }
    user_repo::update(&conn, id, &existing.full_name, &existing.role, false)
}
