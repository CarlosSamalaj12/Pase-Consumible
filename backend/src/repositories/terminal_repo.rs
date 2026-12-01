use rusqlite::{params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::terminal::{RegisterTerminalInput, Terminal};
use crate::utils::time::now_string;

pub fn find_by_key(conn: &Connection, key: &str) -> Result<Option<Terminal>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM terminals WHERE terminal_key = ?1")?;
    let found = stmt
        .query_row([key], Terminal::from_row)
        .optional()?
        .map(Terminal::with_presence);
    Ok(found)
}

pub fn find_by_id(conn: &Connection, id: i64) -> Result<Option<Terminal>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM terminals WHERE id = ?1")?;
    let found = stmt
        .query_row([id], Terminal::from_row)
        .optional()?
        .map(Terminal::with_presence);
    Ok(found)
}

pub fn list(conn: &Connection) -> Result<Vec<Terminal>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM terminals
         ORDER BY CASE status WHEN 'PENDING' THEN 0 WHEN 'ACTIVE' THEN 1 ELSE 2 END,
                  last_seen_at DESC, name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], Terminal::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows.into_iter().map(Terminal::with_presence).collect())
}

pub fn create(
    conn: &Connection,
    input: &RegisterTerminalInput,
    ip_address: &str,
) -> Result<Terminal, ApiError> {
    let now = now_string();
    let default_name = if input.name.trim().is_empty() {
        "TERMINAL".to_string()
    } else {
        input.name.trim().to_uppercase()
    };
    conn.execute(
        "INSERT INTO terminals
         (terminal_key, name, platform, browser, user_agent, ip_address, screen,
          language, timezone, cpu_cores, memory_gb, status, printer_name,
          last_seen_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'PENDING', '', ?12, ?12)",
        params![
            input.key.trim(),
            default_name,
            input.platform.trim(),
            input.browser.trim(),
            input.user_agent.trim(),
            ip_address,
            input.screen.trim(),
            input.language.trim(),
            input.timezone.trim(),
            input.cpu_cores,
            input.memory_gb,
            now
        ],
    )?;
    let id = conn.last_insert_rowid();
    if input.name.trim().is_empty() {
        conn.execute(
            "UPDATE terminals SET name = ?2 WHERE id = ?1",
            params![id, format!("TERMINAL {id}")],
        )?;
    }
    find_by_id(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer la terminal registrada."))
}

pub fn touch(
    conn: &Connection,
    input: &RegisterTerminalInput,
    ip_address: &str,
) -> Result<(), ApiError> {
    conn.execute(
        "UPDATE terminals
         SET platform = ?2, browser = ?3, user_agent = ?4, ip_address = ?5,
             screen = ?6, language = ?7, timezone = ?8, cpu_cores = ?9,
             memory_gb = ?10, last_seen_at = ?11
         WHERE terminal_key = ?1",
        params![
            input.key.trim(),
            input.platform.trim(),
            input.browser.trim(),
            input.user_agent.trim(),
            ip_address,
            input.screen.trim(),
            input.language.trim(),
            input.timezone.trim(),
            input.cpu_cores,
            input.memory_gb,
            now_string()
        ],
    )?;
    Ok(())
}

pub fn update_details(
    conn: &Connection,
    id: i64,
    name: &str,
    printer_name: &str,
    printer_id: Option<i64>,
) -> Result<Terminal, ApiError> {
    let affected = conn.execute(
        "UPDATE terminals SET name = ?2, printer_name = ?3, printer_id = ?4 WHERE id = ?1",
        params![id, name, printer_name, printer_id],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Terminal no encontrada."));
    }
    find_by_id(conn, id)?.ok_or_else(|| ApiError::not_found("Terminal no encontrada."))
}

pub fn set_active(
    conn: &Connection,
    id: i64,
    approved_by: &str,
) -> Result<Terminal, ApiError> {
    let affected = conn.execute(
        "UPDATE terminals
         SET status = 'ACTIVE', approved_at = ?2, approved_by = ?3
         WHERE id = ?1",
        params![id, now_string(), approved_by],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Terminal no encontrada."));
    }
    find_by_id(conn, id)?.ok_or_else(|| ApiError::not_found("Terminal no encontrada."))
}

pub fn set_blocked(conn: &Connection, id: i64) -> Result<Terminal, ApiError> {
    let affected = conn.execute(
        "UPDATE terminals SET status = 'BLOCKED' WHERE id = ?1",
        [id],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Terminal no encontrada."));
    }
    find_by_id(conn, id)?.ok_or_else(|| ApiError::not_found("Terminal no encontrada."))
}
