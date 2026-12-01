use chrono::{DateTime, Duration, Local, NaiveDate, NaiveTime, Timelike};

pub fn now_string() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Fecha operativa: antes de la hora de corte pertenece al dia anterior.
pub fn business_date_for(now: &DateTime<Local>, start_hour: u32) -> String {
    let date = if now.hour() < start_hour.min(23) {
        now.date_naive() - Duration::days(1)
    } else {
        now.date_naive()
    };
    date.format("%Y-%m-%d").to_string()
}

pub fn current_business_date(start_hour: u32) -> String {
    business_date_for(&Local::now(), start_hour)
}

pub fn validate_date(value: &str, field: &str) -> Result<String, crate::error::ApiError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| {
        crate::error::ApiError::bad_request(format!(
            "La fecha {field} no es valida. Use el formato AAAA-MM-DD."
        ))
    })?;
    Ok(value.trim().to_string())
}

pub fn validate_time(value: &str, field: &str) -> Result<String, crate::error::ApiError> {
    NaiveTime::parse_from_str(value.trim(), "%H:%M").map_err(|_| {
        crate::error::ApiError::bad_request(format!(
            "La hora {field} no es valida. Use el formato HH:MM."
        ))
    })?;
    Ok(value.trim().to_string())
}
