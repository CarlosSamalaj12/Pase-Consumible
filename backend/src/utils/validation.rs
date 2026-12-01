use crate::error::ApiError;

/// Limpia espacios repetidos y convierte a mayusculas (nombres de ticket).
pub fn clean_upper(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase()
}

pub fn required_upper(value: &str, field: &str, max: usize) -> Result<String, ApiError> {
    let cleaned = clean_upper(value);
    if cleaned.is_empty() {
        return Err(ApiError::bad_request(format!(
            "El campo {field} es obligatorio."
        )));
    }
    if cleaned.chars().count() > max {
        return Err(ApiError::bad_request(format!(
            "El campo {field} no puede superar {max} caracteres."
        )));
    }
    Ok(cleaned)
}

pub fn optional_upper(value: Option<&str>, field: &str, max: usize) -> Result<Option<String>, ApiError> {
    match value.map(clean_upper).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(cleaned) => {
            if cleaned.chars().count() > max {
                Err(ApiError::bad_request(format!(
                    "El campo {field} no puede superar {max} caracteres."
                )))
            } else {
                Ok(Some(cleaned))
            }
        }
    }
}

pub fn count(value: i64, field: &str, min: i64, max: i64) -> Result<i64, ApiError> {
    if value < min || value > max {
        return Err(ApiError::bad_request(format!(
            "La cantidad de {field} debe estar entre {min} y {max}."
        )));
    }
    Ok(value)
}

pub fn money(value: f64, field: &str) -> Result<f64, ApiError> {
    if !value.is_finite() || value < 0.0 || value > 1_000_000.0 {
        return Err(ApiError::bad_request(format!(
            "El monto de {field} no es valido."
        )));
    }
    Ok(round_money(value))
}

pub fn round_money(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn password(value: &str) -> Result<(), ApiError> {
    if value.chars().count() < 6 {
        return Err(ApiError::bad_request(
            "La contrasena debe tener al menos 6 caracteres.",
        ));
    }
    if value.chars().count() > 128 {
        return Err(ApiError::bad_request(
            "La contrasena no puede superar 128 caracteres.",
        ));
    }
    Ok(())
}

pub fn username(value: &str) -> Result<String, ApiError> {
    let cleaned = value.trim().to_lowercase();
    let valid_chars = cleaned
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
    if cleaned.len() < 3 || cleaned.len() > 30 || !valid_chars {
        return Err(ApiError::bad_request(
            "El usuario debe tener entre 3 y 30 caracteres y solo puede usar letras, numeros, punto, guion o guion bajo.",
        ));
    }
    Ok(cleaned)
}

pub fn status(value: &str) -> Result<String, ApiError> {
    let normalized = value.trim().to_uppercase();
    match normalized.as_str() {
        "EMITIDO" | "LIQUIDADO" | "ANULADO" => Ok(normalized),
        _ => Err(ApiError::bad_request(
            "El estado debe ser EMITIDO, LIQUIDADO o ANULADO.",
        )),
    }
}
