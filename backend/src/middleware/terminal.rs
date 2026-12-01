use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;

use crate::error::ApiError;
use crate::repositories::terminal_repo;
use crate::state::AppState;

/// Protege las operaciones del negocio. Login, sesion y registro de terminal
/// quedan abiertos para que un equipo nuevo pueda solicitar autorizacion.
pub async fn terminal_guard(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if request.method() == Method::OPTIONS {
        return Ok(next.run(request).await);
    }

    let path = request.uri().path();
    let path = path.strip_prefix("/api").unwrap_or(path);
    if path == "/health"
        || path.starts_with("/public")
        || path.starts_with("/auth")
        || path.starts_with("/terminals")
    {
        return Ok(next.run(request).await);
    }

    let key = request
        .headers()
        .get("x-terminal-key")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .unwrap_or("");

    if key.is_empty() {
        return Err(ApiError::forbidden(
            "Este equipo no está autorizado. Inicie sesión y solicite autorización al administrador.",
        ));
    }

    let conn = state.db.get()?;
    let terminal = terminal_repo::find_by_key(&conn, key)?;
    match terminal {
        Some(terminal) if terminal.status == "ACTIVE" => Ok(next.run(request).await),
        Some(terminal) if terminal.status == "BLOCKED" => Err(ApiError::forbidden(
            "Esta terminal fue bloqueada por el administrador.",
        )),
        Some(_) => Err(ApiError::forbidden(
            "Esta terminal está pendiente de autorización del administrador.",
        )),
        None => Err(ApiError::forbidden(
            "Este equipo no está registrado. Cierre sesión y vuelva a entrar.",
        )),
    }
}
