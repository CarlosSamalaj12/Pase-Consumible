use crate::error::ApiError;
use crate::middleware::auth::issue_token;
use crate::models::auth::{AuthUser, ChangePasswordInput, LoginInput, LoginResponse};
use crate::repositories::{permission_repo, user_repo};
use crate::state::AppState;
use crate::utils::password::{hash_password, verify_password};
use crate::utils::validation;

pub fn login(state: &AppState, input: LoginInput) -> Result<LoginResponse, ApiError> {
    let username = input.username.trim();
    if username.is_empty() || input.password.is_empty() {
        return Err(ApiError::bad_request("Ingrese usuario y contrasena."));
    }
    let conn = state.db.get()?;
    let found = user_repo::find_by_username(&conn, username)?.ok_or_else(|| {
        ApiError::unauthorized("Usuario o contrasena incorrectos.")
    })?;
    if !found.user.active {
        return Err(ApiError::forbidden(
            "Este usuario esta desactivado. Contacte al administrador.",
        ));
    }
    if !verify_password(&input.password, &found.password_hash) {
        return Err(ApiError::unauthorized(
            "Usuario o contrasena incorrectos.",
        ));
    }
    let permissions = permission_repo::allowed_for_role(&conn, &found.user.role)?;
    let token = issue_token(
        &state.jwt_secret,
        found.user.id,
        &found.user.username,
        &found.user.role,
    )?;
    Ok(LoginResponse {
        token,
        user: found.user,
        permissions,
    })
}

pub fn change_password(
    state: &AppState,
    auth: &AuthUser,
    input: ChangePasswordInput,
) -> Result<(), ApiError> {
    validation::password(&input.new_password)?;
    if input.current_password.is_empty() {
        return Err(ApiError::bad_request("Ingrese su contrasena actual."));
    }
    if input.current_password == input.new_password {
        return Err(ApiError::bad_request(
            "La nueva contrasena debe ser diferente a la actual.",
        ));
    }
    let conn = state.db.get()?;
    let found = user_repo::find_by_username(&conn, &auth.username)?.ok_or_else(|| {
        ApiError::unauthorized("La sesion ya no es valida.")
    })?;
    if !verify_password(&input.current_password, &found.password_hash) {
        return Err(ApiError::bad_request(
            "La contrasena actual no es correcta.",
        ));
    }
    let hash = hash_password(&input.new_password)?;
    user_repo::update_password(&conn, auth.id, &hash)?;
    Ok(())
}
