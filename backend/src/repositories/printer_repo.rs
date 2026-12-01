use rusqlite::{params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::printer::{PrintAgent, Printer, PrinterInput};
use crate::utils::time::now_string;

pub fn list_printers(conn: &Connection) -> Result<Vec<Printer>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM printers ORDER BY is_default DESC, active DESC, name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], Printer::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn find_printer(conn: &Connection, id: i64) -> Result<Option<Printer>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM printers WHERE id = ?1")?;
    Ok(stmt.query_row([id], Printer::from_row).optional()?)
}

pub fn find_default_printer(conn: &Connection) -> Result<Option<Printer>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM printers WHERE active = 1 ORDER BY is_default DESC, id ASC LIMIT 1",
    )?;
    Ok(stmt.query_row([], Printer::from_row).optional()?)
}

pub fn create_printer(conn: &Connection, input: &PrinterInput) -> Result<Printer, ApiError> {
    if input.is_default {
        conn.execute("UPDATE printers SET is_default = 0", [])?;
    }
    conn.execute(
        "INSERT INTO printers (
            name, connection_type, delivery_mode, host, port, local_printer_name,
            bridge_agent_id, print_logo, cut_mode, open_cash_drawer, active, is_default, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            input.name,
            input.connection_type,
            input.delivery_mode,
            input.host,
            input.port as i64,
            input.local_printer_name,
            input.bridge_agent_id,
            if input.print_logo { 1 } else { 0 },
            input.cut_mode,
            if input.open_cash_drawer { 1 } else { 0 },
            if input.active { 1 } else { 0 },
            if input.is_default { 1 } else { 0 },
            now_string(),
        ],
    )?;
    let id = conn.last_insert_rowid();
    find_printer(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer la impresora creada."))
}

pub fn update_printer(
    conn: &Connection,
    id: i64,
    input: &PrinterInput,
) -> Result<Printer, ApiError> {
    if input.is_default {
        conn.execute("UPDATE printers SET is_default = 0 WHERE id <> ?1", [id])?;
    }
    let affected = conn.execute(
        "UPDATE printers SET
            name = ?2,
            connection_type = ?3,
            delivery_mode = ?4,
            host = ?5,
            port = ?6,
            local_printer_name = ?7,
            bridge_agent_id = ?8,
            print_logo = ?9,
            cut_mode = ?10,
            open_cash_drawer = ?11,
            active = ?12,
            is_default = ?13
         WHERE id = ?1",
        params![
            id,
            input.name,
            input.connection_type,
            input.delivery_mode,
            input.host,
            input.port as i64,
            input.local_printer_name,
            input.bridge_agent_id,
            if input.print_logo { 1 } else { 0 },
            input.cut_mode,
            if input.open_cash_drawer { 1 } else { 0 },
            if input.active { 1 } else { 0 },
            if input.is_default { 1 } else { 0 },
        ],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Impresora no encontrada."));
    }
    find_printer(conn, id)?.ok_or_else(|| ApiError::not_found("Impresora no encontrada."))
}

pub fn delete_printer(conn: &Connection, id: i64) -> Result<(), ApiError> {
    conn.execute("UPDATE terminals SET printer_id = NULL WHERE printer_id = ?1", [id])?;
    let affected = conn.execute("DELETE FROM printers WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(ApiError::not_found("Impresora no encontrada."));
    }
    Ok(())
}

pub fn list_agents(conn: &Connection) -> Result<Vec<PrintAgent>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM print_agents ORDER BY name COLLATE NOCASE")?;
    let rows = stmt
        .query_map([], PrintAgent::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn find_agent(conn: &Connection, id: i64) -> Result<Option<PrintAgent>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM print_agents WHERE id = ?1")?;
    Ok(stmt.query_row([id], PrintAgent::from_row).optional()?)
}

pub fn find_agent_by_token(conn: &Connection, token: &str) -> Result<Option<PrintAgent>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM print_agents WHERE token = ?1")?;
    Ok(stmt.query_row([token], PrintAgent::from_row).optional()?)
}

pub fn create_agent(conn: &Connection, name: &str, token: &str) -> Result<PrintAgent, ApiError> {
    conn.execute(
        "INSERT INTO print_agents (name, token, active, reported_printers_json, created_at)
         VALUES (?1, ?2, 1, '[]', ?3)",
        params![name, token, now_string()],
    )?;
    let id = conn.last_insert_rowid();
    find_agent(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer el agente puente creado."))
}

pub fn rotate_agent_token(
    conn: &Connection,
    id: i64,
    token: &str,
) -> Result<PrintAgent, ApiError> {
    let affected = conn.execute(
        "UPDATE print_agents SET token = ?2 WHERE id = ?1",
        params![id, token],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Agente puente no encontrado."));
    }
    find_agent(conn, id)?.ok_or_else(|| ApiError::not_found("Agente puente no encontrado."))
}

pub fn delete_agent(conn: &Connection, id: i64) -> Result<(), ApiError> {
    conn.execute(
        "UPDATE printers SET bridge_agent_id = NULL WHERE bridge_agent_id = ?1",
        [id],
    )?;
    let affected = conn.execute("DELETE FROM print_agents WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(ApiError::not_found("Agente puente no encontrado."));
    }
    Ok(())
}

pub fn update_agent_presence(
    conn: &Connection,
    id: i64,
    reported_printers: Option<&[String]>,
) -> Result<(), ApiError> {
    let now = now_string();
    if let Some(list) = reported_printers {
        let json = serde_json::to_string(list).unwrap_or_else(|_| "[]".into());
        conn.execute(
            "UPDATE print_agents SET last_seen_at = ?2, reported_printers_json = ?3 WHERE id = ?1",
            params![id, now, json],
        )?;
    } else {
        conn.execute(
            "UPDATE print_agents SET last_seen_at = ?2 WHERE id = ?1",
            params![id, now],
        )?;
    }
    Ok(())
}
