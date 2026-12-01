use rusqlite::{params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::permission::{RolePermission, PERMISSIONS};

pub fn is_allowed(conn: &Connection, role: &str, permission: &str) -> Result<bool, ApiError> {
    let allowed: Option<i64> = conn
        .query_row(
            "SELECT allowed FROM role_permissions WHERE role = ?1 AND permission = ?2",
            params![role, permission],
            |row| row.get(0),
        )
        .optional()?;
    Ok(allowed.unwrap_or(0) != 0)
}

pub fn allowed_for_role(conn: &Connection, role: &str) -> Result<Vec<String>, ApiError> {
    if role == "ADMIN" {
        return Ok(PERMISSIONS.iter().map(|p| p.key.to_string()).collect());
    }
    let mut stmt = conn.prepare(
        "SELECT permission FROM role_permissions WHERE role = ?1 AND allowed = 1 ORDER BY permission",
    )?;
    let rows = stmt
        .query_map([role], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn list(conn: &Connection) -> Result<Vec<RolePermission>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT role, permission, allowed FROM role_permissions ORDER BY role, permission",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(RolePermission {
                role: row.get("role")?,
                permission: row.get("permission")?,
                allowed: row.get::<_, i64>("allowed")? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn set(conn: &Connection, role: &str, permission: &str, allowed: bool) -> Result<(), ApiError> {
    conn.execute(
        "INSERT INTO role_permissions (role, permission, allowed)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(role, permission) DO UPDATE SET allowed = excluded.allowed",
        params![role, permission, if allowed { 1 } else { 0 }],
    )?;
    Ok(())
}
