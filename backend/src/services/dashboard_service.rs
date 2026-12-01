use crate::error::ApiError;
use crate::models::dashboard::{DashboardQuery, DashboardResponse};
use crate::repositories::dashboard_repo;
use crate::state::AppState;
use crate::utils::time::{current_business_date, validate_date};

pub fn today(state: &AppState, query: DashboardQuery) -> Result<DashboardResponse, ApiError> {
    let config = state.config_snapshot();
    let business_date = match query.date.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(value) => validate_date(value, "del dashboard")?,
        None => current_business_date(config.business_day_start_hour),
    };

    let conn = state.db.get()?;
    let summary = dashboard_repo::summary(&conn, &business_date)?;
    let by_area = dashboard_repo::by_area(&conn, &business_date)?;
    let by_service = dashboard_repo::by_service(&conn, &business_date)?;
    let by_payment = dashboard_repo::by_payment(&conn, &business_date)?;
    let recent = dashboard_repo::recent(&conn, &business_date, 8)?;

    Ok(DashboardResponse {
        business_date,
        summary,
        by_area,
        by_service,
        by_payment,
        recent,
    })
}
