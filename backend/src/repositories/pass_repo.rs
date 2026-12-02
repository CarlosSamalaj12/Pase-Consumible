use rusqlite::{named_params, params, Connection, OptionalExtension};

use crate::error::ApiError;
use crate::models::pass::{
    NewPass, Pass, PassFilters, PassTotals, Reprint, SellerOption,
};
use crate::utils::time::now_string;

const FILTER_WHERE: &str = r#"
    business_date >= ?1 AND business_date <= ?2
    AND (?3 IS NULL OR status = ?3)
    AND (?4 IS NULL OR service_type_id = ?4)
    AND (?5 IS NULL OR area_id = ?5)
    AND (?6 IS NULL OR payment_method_id = ?6)
    AND (?7 IS NULL OR seller_id = ?7)
    AND (
        ?8 IS NULL
        OR customer_name LIKE ?8
        OR CAST(folio AS TEXT) LIKE ?8
        OR COALESCE(no_chk, '') LIKE ?8
        OR seller_name LIKE ?8
    )
    AND (?9 IS NULL OR substr(created_at, 12, 5) >= ?9)
    AND (?10 IS NULL OR substr(created_at, 12, 5) <= ?10)
    AND (?11 IS NULL OR COALESCE(verified, 0) = ?11)
"#;

const TOTALS_SELECT: &str = r#"
    SELECT COUNT(*),
           COALESCE(SUM(adults), 0),
           COALESCE(SUM(children), 0),
           COALESCE(SUM(total), 0),
           COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' THEN COALESCE(monto_cuenta, 0) ELSE 0 END), 0)
    FROM passes
"#;

pub fn list(conn: &Connection, filters: &PassFilters) -> Result<Vec<Pass>, ApiError> {
    let sql = format!(
        "SELECT * FROM passes WHERE {FILTER_WHERE} ORDER BY id DESC LIMIT ?12 OFFSET ?13"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(
            params![
                filters.date_from.as_deref(),
                filters.date_to.as_deref(),
                filters.status.as_deref(),
                filters.service_type_id,
                filters.area_id,
                filters.payment_method_id,
                filters.seller_id,
                filters.q.as_deref(),
                filters.time_from.as_deref(),
                filters.time_to.as_deref(),
                filters.verified_flag(),
                filters.limit.unwrap_or(200),
                filters.offset.unwrap_or(0),
            ],
            Pass::from_row,
        )?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn totals(conn: &Connection, filters: &PassFilters) -> Result<PassTotals, ApiError> {
    let sql = format!("{TOTALS_SELECT} WHERE {FILTER_WHERE}");
    let totals = conn.query_row(
        &sql,
        params![
            filters.date_from.as_deref(),
            filters.date_to.as_deref(),
            filters.status.as_deref(),
            filters.service_type_id,
            filters.area_id,
            filters.payment_method_id,
            filters.seller_id,
            filters.q.as_deref(),
            filters.time_from.as_deref(),
            filters.time_to.as_deref(),
            filters.verified_flag(),
        ],
        |row| {
            Ok(PassTotals {
                passes: row.get(0)?,
                adults: row.get(1)?,
                children: row.get(2)?,
                charged_total: row.get(3)?,
                consumption_total: row.get(4)?,
            })
        },
    )?;
    Ok(totals)
}

pub fn daily(conn: &Connection, business_date: &str) -> Result<PassTotals, ApiError> {
    let sql = format!(
        "{TOTALS_SELECT} WHERE business_date = ?1 AND status <> 'ANULADO'"
    );
    let totals = conn.query_row(&sql, [business_date], |row| {
        Ok(PassTotals {
            passes: row.get(0)?,
            adults: row.get(1)?,
            children: row.get(2)?,
            charged_total: row.get(3)?,
            consumption_total: row.get(4)?,
        })
    })?;
    Ok(totals)
}

pub fn find(conn: &Connection, id: i64) -> Result<Option<Pass>, ApiError> {
    let mut stmt = conn.prepare("SELECT * FROM passes WHERE id = ?1")?;
    Ok(stmt.query_row([id], Pass::from_row).optional()?)
}

pub fn insert(conn: &Connection, new_pass: &NewPass) -> Result<i64, ApiError> {
    conn.execute(
        "INSERT INTO passes (
            folio, service_type_id, service_name, area_id, area_name,
            payment_method_id, payment_name, adults, children, price_adult,
            price_child, total, customer_name, requires_invoice, seller_id,
            seller_name, created_at, business_date
         ) VALUES (
            :folio, :service_type_id, :service_name, :area_id, :area_name,
            :payment_method_id, :payment_name, :adults, :children, :price_adult,
            :price_child, :total, :customer_name, :requires_invoice, :seller_id,
            :seller_name, :created_at, :business_date
         )",
        named_params! {
            ":folio": new_pass.folio,
            ":service_type_id": new_pass.service_type_id,
            ":service_name": new_pass.service_name,
            ":area_id": new_pass.area_id,
            ":area_name": new_pass.area_name,
            ":payment_method_id": new_pass.payment_method_id,
            ":payment_name": new_pass.payment_name,
            ":adults": new_pass.adults,
            ":children": new_pass.children,
            ":price_adult": new_pass.price_adult,
            ":price_child": new_pass.price_child,
            ":total": new_pass.total,
            ":customer_name": new_pass.customer_name,
            ":requires_invoice": if new_pass.requires_invoice { 1 } else { 0 },
            ":seller_id": new_pass.seller_id,
            ":seller_name": new_pass.seller_name,
            ":created_at": new_pass.created_at,
            ":business_date": new_pass.business_date,
        },
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update_editable(conn: &Connection, pass: &Pass) -> Result<(), ApiError> {
    let affected = conn.execute(
        "UPDATE passes SET
            service_type_id = :service_type_id,
            service_name = :service_name,
            area_id = :area_id,
            area_name = :area_name,
            payment_method_id = :payment_method_id,
            payment_name = :payment_name,
            adults = :adults,
            children = :children,
            price_adult = :price_adult,
            price_child = :price_child,
            total = :total,
            customer_name = :customer_name,
            requires_invoice = :requires_invoice
         WHERE id = :id AND status <> 'ANULADO'",
        named_params! {
            ":id": pass.id,
            ":service_type_id": pass.service_type_id,
            ":service_name": pass.service_name,
            ":area_id": pass.area_id,
            ":area_name": pass.area_name,
            ":payment_method_id": pass.payment_method_id,
            ":payment_name": pass.payment_name,
            ":adults": pass.adults,
            ":children": pass.children,
            ":price_adult": pass.price_adult,
            ":price_child": pass.price_child,
            ":total": pass.total,
            ":customer_name": pass.customer_name,
            ":requires_invoice": if pass.requires_invoice { 1 } else { 0 },
        },
    )?;
    if affected == 0 {
        return Err(ApiError::conflict(
            "No se puede editar un pase anulado o inexistente.",
        ));
    }
    Ok(())
}

pub fn set_cashier(
    conn: &Connection,
    id: i64,
    area_consumo: &str,
    monto_cuenta: f64,
    no_chk: Option<&str>,
    liquidated_by: &str,
    liquidated_at: &str,
) -> Result<(), ApiError> {
    let affected = conn.execute(
        "UPDATE passes SET
            area_consumo = ?2,
            monto_cuenta = ?3,
            no_chk = ?4,
            status = 'LIQUIDADO',
            liquidated_at = ?5,
            liquidated_by = ?6
         WHERE id = ?1 AND status <> 'ANULADO'",
        params![id, area_consumo, monto_cuenta, no_chk, liquidated_at, liquidated_by],
    )?;
    if affected == 0 {
        return Err(ApiError::conflict(
            "No se puede liquidar un pase anulado o inexistente.",
        ));
    }
    Ok(())
}

pub fn cancel(
    conn: &Connection,
    id: i64,
    cancelled_by: &str,
    cancelled_at: &str,
    reason: Option<&str>,
) -> Result<(), ApiError> {
    let affected = conn.execute(
        "UPDATE passes SET
            status = 'ANULADO',
            cancelled_by = ?2,
            cancelled_at = ?3,
            cancel_reason = ?4
         WHERE id = ?1 AND status <> 'ANULADO'",
        params![id, cancelled_by, cancelled_at, reason],
    )?;
    if affected == 0 {
        return Err(ApiError::conflict("El pase ya estaba anulado o no existe."));
    }
    Ok(())
}

pub fn set_consumption_status(
    conn: &Connection,
    id: i64,
    consumed: bool,
    actor_name: &str,
    now: &str,
) -> Result<(), ApiError> {
    let affected = if consumed {
        conn.execute(
            "UPDATE passes SET
                status = 'LIQUIDADO',
                area_consumo = COALESCE(area_consumo, area_name),
                monto_cuenta = COALESCE(monto_cuenta, total),
                liquidated_at = COALESCE(liquidated_at, ?2),
                liquidated_by = COALESCE(liquidated_by, ?3)
             WHERE id = ?1 AND status <> 'ANULADO'",
            params![id, now, actor_name],
        )?
    } else {
        conn.execute(
            "UPDATE passes SET
                status = 'EMITIDO',
                area_consumo = NULL,
                monto_cuenta = NULL,
                no_chk = NULL,
                liquidated_at = NULL,
                liquidated_by = NULL
             WHERE id = ?1 AND status <> 'ANULADO'",
            params![id],
        )?
    };
    if affected == 0 {
        return Err(ApiError::conflict(
            "No se puede cambiar el estado de un pase anulado o inexistente.",
        ));
    }
    Ok(())
}

pub fn set_verified(
    conn: &Connection,
    id: i64,
    verified: bool,
    verified_by: Option<&str>,
    verified_at: Option<&str>,
) -> Result<(), ApiError> {
    let affected = conn.execute(
        "UPDATE passes SET
            verified = ?2,
            verified_by = ?3,
            verified_at = ?4
         WHERE id = ?1",
        params![id, if verified { 1 } else { 0 }, verified_by, verified_at],
    )?;
    if affected == 0 {
        return Err(ApiError::not_found("Pase no encontrado."));
    }
    Ok(())
}

/// Incrementa el correlativo dentro de una transaccion ya abierta.
pub fn next_folio(conn: &Connection) -> Result<i64, ApiError> {
    conn.execute(
        "INSERT OR IGNORE INTO folio_counters (id, last_folio) VALUES (1, 14797)",
        [],
    )?;
    let folio: i64 = conn.query_row(
        "UPDATE folio_counters SET last_folio = last_folio + 1 WHERE id = 1 RETURNING last_folio",
        [],
        |row| row.get(0),
    )?;
    Ok(folio)
}

pub fn current_next_folio(conn: &Connection) -> Result<i64, ApiError> {
    let last: Option<i64> = conn
        .query_row("SELECT last_folio FROM folio_counters WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(last.unwrap_or(14797) + 1)
}

pub fn max_folio(conn: &Connection) -> Result<i64, ApiError> {
    let max: i64 = conn.query_row("SELECT COALESCE(MAX(folio), 0) FROM passes", [], |row| {
        row.get(0)
    })?;
    Ok(max)
}

pub fn set_next_folio(conn: &Connection, next_folio: i64) -> Result<(), ApiError> {
    conn.execute(
        "INSERT INTO folio_counters (id, last_folio) VALUES (1, ?1)
         ON CONFLICT(id) DO UPDATE SET last_folio = excluded.last_folio",
        [next_folio - 1],
    )?;
    Ok(())
}

/// Registra la impresion. La primera vez no marca reimpresion; las siguientes si.
pub fn register_print(
    conn: &Connection,
    pass_id: i64,
    printed_by: &str,
) -> Result<(bool, Option<i64>), ApiError> {
    let (print_count, reprint_count): (i64, i64) = conn.query_row(
        "SELECT print_count, reprint_count FROM passes WHERE id = ?1",
        [pass_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    if print_count == 0 {
        conn.execute(
            "UPDATE passes SET print_count = print_count + 1 WHERE id = ?1",
            [pass_id],
        )?;
        Ok((false, None))
    } else {
        let next = reprint_count + 1;
        conn.execute(
            "UPDATE passes SET print_count = print_count + 1, reprint_count = ?2 WHERE id = ?1",
            params![pass_id, next],
        )?;
        conn.execute(
            "INSERT INTO pass_reprints (pass_id, reprint_no, printed_by, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![pass_id, next, printed_by, now_string()],
        )?;
        Ok((true, Some(next)))
    }
}

pub fn list_reprints(conn: &Connection, pass_id: i64) -> Result<Vec<Reprint>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM pass_reprints WHERE pass_id = ?1 ORDER BY reprint_no DESC",
    )?;
    let rows = stmt
        .query_map([pass_id], Reprint::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn list_sellers(conn: &Connection) -> Result<Vec<SellerOption>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT seller_id, seller_name
         FROM passes
         WHERE seller_id IS NOT NULL
         GROUP BY seller_id, seller_name
         ORDER BY seller_name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(SellerOption {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
