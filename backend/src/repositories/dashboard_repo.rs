use rusqlite::Connection;

use crate::error::ApiError;
use crate::models::dashboard::{
    AreaBreakdown, DashboardSummary, PaymentBreakdown, ServiceBreakdown,
};
use crate::models::pass::Pass;
use crate::utils::validation::round_money;

pub fn summary(conn: &Connection, business_date: &str) -> Result<DashboardSummary, ApiError> {
    let row = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN status <> 'ANULADO' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'EMITIDO' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'ANULADO' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status <> 'ANULADO' THEN adults ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status <> 'ANULADO' THEN children ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status <> 'ANULADO' THEN total ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' THEN COALESCE(monto_cuenta, 0) ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' AND COALESCE(monto_cuenta, 0) < total THEN total - COALESCE(monto_cuenta, 0) ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' AND COALESCE(monto_cuenta, 0) > total THEN COALESCE(monto_cuenta, 0) - total ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN status <> 'ANULADO' AND requires_invoice = 1 THEN 1 ELSE 0 END), 0)
         FROM passes
         WHERE business_date = ?1",
        [business_date],
        |r| {
            let charged: f64 = r.get(6)?;
            let consumed: f64 = r.get(7)?;
            Ok(DashboardSummary {
                passes: r.get(0)?,
                emitted: r.get(1)?,
                liquidated: r.get(2)?,
                cancelled: r.get(3)?,
                adults: r.get(4)?,
                children: r.get(5)?,
                charged_total: round_money(charged),
                consumption_total: round_money(consumed),
                difference: round_money(consumed - charged),
                refunds_due: round_money(r.get(8)?),
                extra_paid: round_money(r.get(9)?),
                invoice_count: r.get(10)?,
            })
        },
    )?;
    Ok(row)
}

pub fn by_area(conn: &Connection, business_date: &str) -> Result<Vec<AreaBreakdown>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT
            area_name,
            COUNT(*) AS passes,
            COALESCE(SUM(adults), 0) AS adults,
            COALESCE(SUM(children), 0) AS children,
            COALESCE(SUM(total), 0) AS charged_total,
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' THEN 1 ELSE 0 END), 0) AS liquidated_passes,
            COALESCE(SUM(CASE WHEN status = 'LIQUIDADO' THEN COALESCE(monto_cuenta, 0) ELSE 0 END), 0) AS consumption_total
         FROM passes
         WHERE business_date = ?1 AND status <> 'ANULADO'
         GROUP BY area_name
         ORDER BY charged_total DESC, area_name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([business_date], |r| {
            Ok(AreaBreakdown {
                area_name: r.get(0)?,
                passes: r.get(1)?,
                adults: r.get(2)?,
                children: r.get(3)?,
                charged_total: round_money(r.get(4)?),
                liquidated_passes: r.get(5)?,
                consumption_total: round_money(r.get(6)?),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn by_service(
    conn: &Connection,
    business_date: &str,
) -> Result<Vec<ServiceBreakdown>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT
            service_name,
            COUNT(*) AS passes,
            COALESCE(SUM(adults), 0) AS adults,
            COALESCE(SUM(children), 0) AS children,
            COALESCE(SUM(total), 0) AS charged_total
         FROM passes
         WHERE business_date = ?1 AND status <> 'ANULADO'
         GROUP BY service_name
         ORDER BY charged_total DESC, service_name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([business_date], |r| {
            Ok(ServiceBreakdown {
                service_name: r.get(0)?,
                passes: r.get(1)?,
                adults: r.get(2)?,
                children: r.get(3)?,
                charged_total: round_money(r.get(4)?),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn by_payment(
    conn: &Connection,
    business_date: &str,
) -> Result<Vec<PaymentBreakdown>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT
            payment_name,
            COUNT(*) AS passes,
            COALESCE(SUM(total), 0) AS charged_total
         FROM passes
         WHERE business_date = ?1 AND status <> 'ANULADO'
         GROUP BY payment_name
         ORDER BY charged_total DESC, payment_name COLLATE NOCASE",
    )?;
    let rows = stmt
        .query_map([business_date], |r| {
            Ok(PaymentBreakdown {
                payment_name: r.get(0)?,
                passes: r.get(1)?,
                charged_total: round_money(r.get(2)?),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn recent(conn: &Connection, business_date: &str, limit: i64) -> Result<Vec<Pass>, ApiError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM passes
         WHERE business_date = ?1
         ORDER BY id DESC
         LIMIT ?2",
    )?;
    let rows = stmt
        .query_map(rusqlite::params![business_date, limit], Pass::from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
