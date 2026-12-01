use serde_json::json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::terminal::{RegisterTerminalInput, Terminal, UpdateTerminalInput};
use crate::realtime;
use crate::repositories::terminal_repo;
use crate::state::AppState;
use crate::utils::validation;

fn clipped(value: &str, max: usize) -> String {
    value.trim().chars().take(max).collect()
}

fn validate_key(value: &str) -> Result<String, ApiError> {
    let key = value.trim();
    let valid = key.len() >= 8
        && key.len() <= 80
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        return Err(ApiError::bad_request(
            "El identificador de la terminal no es valido.",
        ));
    }
    Ok(key.to_string())
}

pub fn register(
    state: &AppState,
    input: RegisterTerminalInput,
    ip_address: &str,
) -> Result<Terminal, ApiError> {
    let key = validate_key(&input.key)?;
    let name = validation::clean_upper(&clipped(&input.name, 60));
    let cpu_cores = input.cpu_cores.map(|value| value.clamp(1, 256));
    let memory_gb = input
        .memory_gb
        .filter(|value| value.is_finite() && *value >= 0.1 && *value <= 4096.0)
        .map(|value| (value * 10.0).round() / 10.0);

    let sanitized = RegisterTerminalInput {
        key: key.clone(),
        name,
        platform: clipped(&input.platform, 120),
        browser: clipped(&input.browser, 80),
        user_agent: clipped(&input.user_agent, 500),
        screen: clipped(&input.screen, 60),
        language: clipped(&input.language, 40),
        timezone: clipped(&input.timezone, 80),
        cpu_cores,
        memory_gb,
    };

    let conn = state.db.get()?;
    let existing = terminal_repo::find_by_key(&conn, &key)?;
    let terminal = if existing.is_some() {
        terminal_repo::touch(&conn, &sanitized, ip_address)?;
        terminal_repo::find_by_key(&conn, &key)?
            .ok_or_else(|| ApiError::internal("No se pudo actualizar la terminal."))?
    } else {
        let created = terminal_repo::create(&conn, &sanitized, ip_address)?;
        realtime::emit(state, "terminals.changed", json!({ "terminal": created }));
        created
    };
    Ok(terminal)
}

pub fn list(state: &AppState) -> Result<Vec<Terminal>, ApiError> {
    let conn = state.db.get()?;
    terminal_repo::list(&conn)
}

pub fn update(
    state: &AppState,
    id: i64,
    input: UpdateTerminalInput,
) -> Result<Terminal, ApiError> {
    let name = validation::required_upper(&input.name, "nombre de la terminal", 60)?;
    let conn = state.db.get()?;
    let mut printer_name = clipped(&input.printer_name, 120);
    if let Some(pid) = input.printer_id {
        let printer = crate::repositories::printer_repo::find_printer(&conn, pid)?
            .ok_or_else(|| ApiError::not_found("La impresora asignada no existe."))?;
        if printer_name.is_empty() {
            printer_name = printer.name;
        }
    }
    let terminal =
        terminal_repo::update_details(&conn, id, &name, &printer_name, input.printer_id)?;
    realtime::emit(state, "terminals.changed", json!({ "terminal": terminal }));
    Ok(terminal)
}

pub fn approve(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
) -> Result<Terminal, ApiError> {
    let conn = state.db.get()?;
    let terminal = terminal_repo::set_active(&conn, id, &auth.full_name)?;
    realtime::emit(state, "terminals.changed", json!({ "terminal": terminal }));
    Ok(terminal)
}

pub fn block(state: &AppState, id: i64) -> Result<Terminal, ApiError> {
    let conn = state.db.get()?;
    let terminal = terminal_repo::set_blocked(&conn, id)?;
    realtime::emit(state, "terminals.changed", json!({ "terminal": terminal }));
    Ok(terminal)
}
