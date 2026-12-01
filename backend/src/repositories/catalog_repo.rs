use rusqlite::{params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::catalog::{
    Area, AreaInput, PaymentMethod, PaymentMethodInput, ServiceInput, ServiceType,
};
use crate::utils::time::now_string;

// ---------- Tipos de servicio ----------

pub fn list_services(conn: &Connection) -> Result<Vec<ServiceType>, ApiError> {
    let mut stmt =
        conn.prepare("SELECT * FROM service_types ORDER BY sort_order, name COLLATE NOCASE")?;
    let rows = stmt
        .query_map([], ServiceType::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn find_service(conn: &Connection, id: i64) -> Result<Option<ServiceType>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM service_types WHERE id = ?1")?;
    Ok(stmt.query_row([id], ServiceType::from_row).optional()?)
}

pub fn create_service(conn: &Connection, input: &ServiceInput) -> Result<ServiceType, ApiError> {
    conn.execute(
        "INSERT INTO service_types (name, price_adult, price_child, active, sort_order, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.name,
            input.price_adult,
            input.price_child,
            if input.active { 1 } else { 0 },
            input.sort_order,
            now_string()
        ],
    )?;
    let id = conn.last_insert_rowid();
    find_service(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer el tipo de servicio creado."))
}

pub fn update_service(
    conn: &Connection,
    id: i64,
    input: &ServiceInput,
) -> Result<ServiceType, ApiError> {
    let affected = conn.execute(
        "UPDATE service_types
         SET name = ?2, price_adult = ?3, price_child = ?4, active = ?5, sort_order = ?6
         WHERE id = ?1",
        params![
            id,
            input.name,
            input.price_adult,
            input.price_child,
            if input.active { 1 } else { 0 },
            input.sort_order
        ],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Tipo de servicio no encontrado."));
    }
    find_service(conn, id)?
        .ok_or_else(|| ApiError::not_found("Tipo de servicio no encontrado."))
}

pub fn service_in_use(conn: &Connection, id: i64) -> Result<bool, ApiError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM passes WHERE service_type_id = ?1",
        [id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn delete_service(conn: &Connection, id: i64) -> Result<(), ApiError> {
    let affected = conn.execute("DELETE FROM service_types WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(ApiError::not_found("Tipo de servicio no encontrado."));
    }
    Ok(())
}

// ---------- Areas ----------

pub fn list_areas(conn: &Connection) -> Result<Vec<Area>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM areas ORDER BY sort_order, name COLLATE NOCASE")?;
    let rows = stmt
        .query_map([], Area::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn find_area(conn: &Connection, id: i64) -> Result<Option<Area>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM areas WHERE id = ?1")?;
    Ok(stmt.query_row([id], Area::from_row).optional()?)
}

pub fn find_area_by_name(conn: &Connection, name: &str) -> Result<Option<Area>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM areas WHERE name = ?1")?;
    Ok(stmt.query_row([name], Area::from_row).optional()?)
}

pub fn create_area(conn: &Connection, input: &AreaInput) -> Result<Area, ApiError> {
    conn.execute(
        "INSERT INTO areas (name, active, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            input.name,
            if input.active { 1 } else { 0 },
            input.sort_order,
            now_string()
        ],
    )?;
    let id = conn.last_insert_rowid();
    find_area(conn, id)?.ok_or_else(|| ApiError::internal("No se pudo leer el area creada."))
}

pub fn update_area(conn: &Connection, id: i64, input: &AreaInput) -> Result<Area, ApiError> {
    let affected = conn.execute(
        "UPDATE areas SET name = ?2, active = ?3, sort_order = ?4 WHERE id = ?1",
        params![
            id,
            input.name,
            if input.active { 1 } else { 0 },
            input.sort_order
        ],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Area no encontrada."));
    }
    find_area(conn, id)?.ok_or_else(|| ApiError::not_found("Area no encontrada."))
}

pub fn area_in_use(conn: &Connection, id: i64) -> Result<bool, ApiError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM passes WHERE area_id = ?1",
        [id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn delete_area(conn: &Connection, id: i64) -> Result<(), ApiError> {
    let affected = conn.execute("DELETE FROM areas WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(ApiError::not_found("Area no encontrada."));
    }
    Ok(())
}

// ---------- Formas de pago ----------

pub fn list_payment_methods(conn: &Connection) -> Result<Vec<PaymentMethod>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM payment_methods ORDER BY sort_order, name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], PaymentMethod::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn find_payment(conn: &Connection, id: i64) -> Result<Option<PaymentMethod>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM payment_methods WHERE id = ?1")?;
    Ok(stmt.query_row([id], PaymentMethod::from_row).optional()?)
}

pub fn create_payment(
    conn: &Connection,
    input: &PaymentMethodInput,
) -> Result<PaymentMethod, ApiError> {
    conn.execute(
        "INSERT INTO payment_methods (name, active, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            input.name,
            if input.active { 1 } else { 0 },
            input.sort_order,
            now_string()
        ],
    )?;
    let id = conn.last_insert_rowid();
    find_payment(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer la forma de pago creada."))
}

pub fn update_payment(
    conn: &Connection,
    id: i64,
    input: &PaymentMethodInput,
) -> Result<PaymentMethod, ApiError> {
    let affected = conn.execute(
        "UPDATE payment_methods SET name = ?2, active = ?3, sort_order = ?4 WHERE id = ?1",
        params![
            id,
            input.name,
            if input.active { 1 } else { 0 },
            input.sort_order
        ],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Forma de pago no encontrada."));
    }
    find_payment(conn, id)?
        .ok_or_else(|| ApiError::not_found("Forma de pago no encontrada."))
}

pub fn payment_in_use(conn: &Connection, id: i64) -> Result<bool, ApiError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM passes WHERE payment_method_id = ?1",
        [id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn delete_payment(conn: &Connection, id: i64) -> Result<(), ApiError> {
    let affected = conn.execute("DELETE FROM payment_methods WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(ApiError::not_found("Forma de pago no encontrada."));
    }
    Ok(())
}
