use rusqlite::{params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::user::{User, UserWithHash};
use crate::utils::time::now_string;

pub fn find_by_username(conn: &Connection, username: &str) -> Result<Option<UserWithHash>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM users WHERE username = ?1")?;
    let found = stmt
        .query_row([username.trim()], |row| {
            let user = User::from_row(row)?;
            let password_hash: String = row.get("password_hash")?;
            Ok(UserWithHash {
                user,
                password_hash,
            })
        })
        .optional()?;
    Ok(found)
}

pub fn find_user_by_id(conn: &Connection, id: i64) -> Result<Option<User>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM users WHERE id = ?1")?;
    Ok(stmt.query_row([id], User::from_row).optional()?)
}

pub fn list(conn: &Connection) -> Result<Vec<User>, ApiError> {
    let mut stmt =
        conn.prepare("SELECT * FROM users ORDER BY active DESC, role, full_name COLLATE NOCASE")?;
    let rows = stmt
        .query_map([], User::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn username_taken(conn: &Connection, username: &str) -> Result<bool, ApiError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM users WHERE username = ?1",
        [username],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn create(
    conn: &Connection,
    username: &str,
    full_name: &str,
    role: &str,
    password_hash: &str,
) -> Result<User, ApiError> {
    conn.execute(
        "INSERT INTO users (username, full_name, role, password_hash, active, created_at)
         VALUES (?1, ?2, ?3, ?4, 1, ?5)",
        params![username, full_name, role, password_hash, now_string()],
    )?;
    let id = conn.last_insert_rowid();
    find_user_by_id(conn, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer el usuario recien creado."))
}

pub fn update(
    conn: &Connection,
    id: i64,
    full_name: &str,
    role: &str,
    active: bool,
) -> Result<User, ApiError> {
    let affected = conn.execute(
        "UPDATE users SET full_name = ?2, role = ?3, active = ?4 WHERE id = ?1",
        params![id, full_name, role, if active { 1 } else { 0 }],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Usuario no encontrado."));
    }
    find_user_by_id(conn, id)?.ok_or_else(|| ApiError::not_found("Usuario no encontrado."))
}

pub fn update_password(conn: &Connection, id: i64, password_hash: &str) -> Result<(), ApiError> {
    let affected = conn.execute(
        "UPDATE users SET password_hash = ?2 WHERE id = ?1",
        params![id, password_hash],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Usuario no encontrado."));
    }
    Ok(())
}

pub fn count_active_admins(conn: &Connection) -> Result<i64, ApiError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM users WHERE role = 'ADMIN' AND active = 1",
        [],
        |row| row.get(0),
    )?;
    Ok(count)
}
