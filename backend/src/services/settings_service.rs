use std::fs;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use base64::Engine;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::realtime;
use crate::repositories::pass_repo;
use crate::state::AppState;
use crate::utils::validation;

const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct SettingsView {
    pub database_path: String,
    pub database_size_bytes: u64,
    pub port: u16,
    pub bind_address: String,
    pub printer_name: String,
    pub open_browser: bool,
    pub business_day_start_hour: u32,
    pub hotel_name: String,
    pub hotel_subtitle: String,
    pub copies_per_print: u32,
    pub ticket_font_scale: u32,
    pub has_logo: bool,
    pub logo_url: Option<String>,
    pub deployment_mode: String,
    pub auto_print_on_create: bool,
    pub next_folio: i64,
    pub config_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicBranding {
    pub hotel_name: String,
    pub hotel_subtitle: String,
    pub has_logo: bool,
    pub logo_url: Option<String>,
    pub ticket_font_scale: u32,
    pub copies_per_print: u32,
    pub deployment_mode: String,
    pub auto_print_on_create: bool,
}

fn default_font_scale() -> u32 {
    100
}

fn default_deployment_mode() -> String {
    "LOCAL".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingsInput {
    pub printer_name: String,
    pub open_browser: bool,
    pub business_day_start_hour: u32,
    pub hotel_name: String,
    pub hotel_subtitle: String,
    pub copies_per_print: u32,
    #[serde(default = "default_font_scale")]
    pub ticket_font_scale: u32,
    #[serde(default = "default_deployment_mode")]
    pub deployment_mode: String,
    #[serde(default)]
    pub auto_print_on_create: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UploadLogoInput {
    pub content_type: String,
    pub data_base64: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabasePathInput {
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatabaseCheck {
    pub absolute_path: String,
    pub exists: bool,
    pub is_file: bool,
    pub size_bytes: u64,
    pub users: i64,
    pub passes: i64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DatabaseSwitchResponse {
    pub message: String,
    pub settings: SettingsView,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FolioInput {
    pub next_folio: i64,
}

pub fn logo_status(state: &AppState) -> (bool, Option<String>) {
    let config = state.config_snapshot();
    let Some(filename) = config.logo_filename.as_deref() else {
        return (false, None);
    };
    let Some(path) = state.paths.logo_path(filename) else {
        return (false, None);
    };
    if !path.is_file() {
        return (false, None);
    }
    let version = fs::metadata(&path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(1);
    (true, Some(format!("/api/public/logo?v={version}")))
}

pub fn branding(state: &AppState) -> PublicBranding {
    let config = state.config_snapshot();
    let (has_logo, logo_url) = logo_status(state);
    PublicBranding {
        hotel_name: config.hotel_name,
        hotel_subtitle: config.hotel_subtitle,
        has_logo,
        logo_url,
        ticket_font_scale: config.ticket_font_scale.clamp(80, 135),
        copies_per_print: config.copies_per_print,
        deployment_mode: config.deployment_mode,
        auto_print_on_create: config.auto_print_on_create,
    }
}

pub fn view(state: &AppState) -> Result<SettingsView, ApiError> {
    let config = state.config_snapshot();
    let path = state.db.path();
    let size = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let conn = state.db.get()?;
    let next_folio = pass_repo::current_next_folio(&conn)?;
    let (has_logo, logo_url) = logo_status(state);
    Ok(SettingsView {
        database_path: path.display().to_string(),
        database_size_bytes: size,
        port: config.port,
        bind_address: config.bind_address,
        printer_name: config.printer_name,
        open_browser: config.open_browser,
        business_day_start_hour: config.business_day_start_hour,
        hotel_name: config.hotel_name,
        hotel_subtitle: config.hotel_subtitle,
        copies_per_print: config.copies_per_print,
        ticket_font_scale: config.ticket_font_scale.clamp(80, 135),
        has_logo,
        logo_url,
        deployment_mode: config.deployment_mode,
        auto_print_on_create: config.auto_print_on_create,
        next_folio,
        config_path: state.paths.config_path.display().to_string(),
    })
}

pub fn update(state: &AppState, input: UpdateSettingsInput) -> Result<SettingsView, ApiError> {
    let mut config = state.config_snapshot();
    if input.business_day_start_hour > 23 {
        return Err(ApiError::bad_request(
            "La hora de corte debe estar entre 0 y 23.",
        ));
    }
    if input.copies_per_print < 1 || input.copies_per_print > 5 {
        return Err(ApiError::bad_request(
            "Las copias por impresion deben estar entre 1 y 5.",
        ));
    }
    if input.ticket_font_scale < 80 || input.ticket_font_scale > 135 {
        return Err(ApiError::bad_request(
            "La escala tipografica del ticket debe estar entre 80% y 135%.",
        ));
    }
    let deployment_mode = input.deployment_mode.trim().to_uppercase();
    if deployment_mode != "LOCAL" && deployment_mode != "VPS" {
        return Err(ApiError::bad_request(
            "El modo de despliegue debe ser LOCAL o VPS.",
        ));
    }
    config.printer_name = input
        .printer_name
        .trim()
        .chars()
        .take(120)
        .collect::<String>();
    config.open_browser = input.open_browser;
    config.business_day_start_hour = input.business_day_start_hour;
    config.hotel_name = validation::required_upper(&input.hotel_name, "nombre del hotel", 40)?;
    config.hotel_subtitle =
        validation::required_upper(&input.hotel_subtitle, "subtitulo del hotel", 60)?;
    config.copies_per_print = input.copies_per_print;
    config.ticket_font_scale = input.ticket_font_scale;
    config.deployment_mode = deployment_mode;
    config.auto_print_on_create = input.auto_print_on_create;
    config.save(&state.paths)?;
    state.replace_config(config)?;
    realtime::emit(state, "settings.changed", serde_json::json!({}));
    view(state)
}

fn extension_for_mime(mime: &str) -> Result<&'static str, ApiError> {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/png" => Ok("png"),
        "image/jpeg" | "image/jpg" => Ok("jpg"),
        "image/svg+xml" => Ok("svg"),
        "image/webp" => Ok("webp"),
        _ => Err(ApiError::bad_request(
            "Formato de logo no soportado. Use PNG, JPG, SVG o WebP.",
        )),
    }
}

fn mime_for_filename(filename: &str) -> &'static str {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        "application/octet-stream"
    }
}

pub fn upload_logo(state: &AppState, input: UploadLogoInput) -> Result<SettingsView, ApiError> {
    let ext = extension_for_mime(&input.content_type)?;
    let encoded = input
        .data_base64
        .trim()
        .split_once(',')
        .map(|(_, rest)| rest)
        .unwrap_or(input.data_base64.trim());
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| ApiError::bad_request("La imagen enviada no es valida."))?;

    if bytes.is_empty() {
        return Err(ApiError::bad_request("El archivo de imagen esta vacio."));
    }
    if bytes.len() > MAX_LOGO_BYTES {
        return Err(ApiError::bad_request(
            "El logo no puede superar los 2 MB.",
        ));
    }

    if ext == "svg" {
        let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        if text.contains("<script") || text.contains("onload=") || text.contains("onerror=") {
            return Err(ApiError::bad_request(
                "El archivo SVG contiene scripts no permitidos.",
            ));
        }
        if !text.contains("<svg") {
            return Err(ApiError::bad_request("El archivo SVG no es valido."));
        }
    }

    let mut config = state.config_snapshot();
    if let Some(old_name) = config.logo_filename.as_deref() {
        if let Some(old_path) = state.paths.logo_path(old_name) {
            let _ = fs::remove_file(old_path);
        }
    }

    let filename = format!("hotel-logo.{ext}");
    fs::create_dir_all(&state.paths.data_dir)?;
    let target = state
        .paths
        .logo_path(&filename)
        .ok_or_else(|| ApiError::internal("No se pudo resolver la ruta del logo."))?;
    fs::write(&target, &bytes)?;

    config.logo_filename = Some(filename);
    config.save(&state.paths)?;
    state.replace_config(config)?;
    realtime::emit(state, "settings.changed", serde_json::json!({ "logo": true }));
    view(state)
}

pub fn delete_logo(state: &AppState) -> Result<SettingsView, ApiError> {
    let mut config = state.config_snapshot();
    if let Some(old_name) = config.logo_filename.take() {
        if let Some(old_path) = state.paths.logo_path(&old_name) {
            let _ = fs::remove_file(old_path);
        }
    }
    config.save(&state.paths)?;
    state.replace_config(config)?;
    realtime::emit(state, "settings.changed", serde_json::json!({ "logo": false }));
    view(state)
}

pub fn read_logo(state: &AppState) -> Result<(Vec<u8>, &'static str), ApiError> {
    let config = state.config_snapshot();
    let filename = config
        .logo_filename
        .as_deref()
        .ok_or_else(|| ApiError::not_found("No hay un logo personalizado configurado."))?;
    let path = state
        .paths
        .logo_path(filename)
        .ok_or_else(|| ApiError::not_found("Logo no encontrado."))?;
    if !path.is_file() {
        return Err(ApiError::not_found("Logo no encontrado."));
    }
    let bytes = fs::read(&path)?;
    Ok((bytes, mime_for_filename(filename)))
}

fn resolve_input_path(state: &AppState, path: &str) -> Result<PathBuf, ApiError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(ApiError::bad_request(
            "Indique la ruta del archivo de base de datos.",
        ));
    }
    Ok(state.paths.resolve_db_path(trimmed))
}

pub fn check_database(state: &AppState, input: DatabasePathInput) -> Result<DatabaseCheck, ApiError> {
    let absolute = resolve_input_path(state, &input.path)?;
    if absolute.is_dir() {
        return Err(ApiError::bad_request(
            "La ruta indicada es una carpeta. Indique un archivo .sqlite o .db.",
        ));
    }
    if !absolute.exists() {
        return Ok(DatabaseCheck {
            absolute_path: absolute.display().to_string(),
            exists: false,
            is_file: false,
            size_bytes: 0,
            users: 0,
            passes: 0,
            message: "El archivo no existe. Al activar esta ruta se creara y se inicializara automaticamente.".into(),
        });
    }

    let size_bytes = fs::metadata(&absolute)?.len();
    let conn = Connection::open_with_flags(&absolute, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|err| {
        ApiError::bad_request(format!(
            "No se pudo abrir el archivo como base SQLite: {err}"
        ))
    })?;

    let table_exists = |name: &str| -> bool {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .unwrap_or(0)
            > 0
    };

    let users = if table_exists("users") {
        conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))
            .unwrap_or(0)
    } else {
        0
    };
    let passes = if table_exists("passes") {
        conn.query_row("SELECT COUNT(*) FROM passes", [], |row| row.get(0))
            .unwrap_or(0)
    } else {
        0
    };

    let message = if table_exists("users") && table_exists("passes") {
        "La base de datos es valida y contiene el esquema del sistema.".to_string()
    } else {
        "El archivo existe pero no tiene el esquema completo; se inicializara al activarlo."
            .to_string()
    };

    Ok(DatabaseCheck {
        absolute_path: absolute.display().to_string(),
        exists: true,
        is_file: absolute.is_file(),
        size_bytes,
        users,
        passes,
        message,
    })
}

pub fn switch_database(
    state: &AppState,
    input: DatabasePathInput,
) -> Result<DatabaseSwitchResponse, ApiError> {
    let absolute = resolve_input_path(state, &input.path)?;
    state.db.switch(&absolute)?;

    let mut config = state.config_snapshot();
    config.database_path = absolute.display().to_string();
    config.save(&state.paths)?;
    state.replace_config(config)?;

    realtime::emit(
        state,
        "database.changed",
        serde_json::json!({ "database_path": absolute.display().to_string() }),
    );

    Ok(DatabaseSwitchResponse {
        message: format!(
            "Base de datos activa: {}. Si la nueva base no tenia usuarios, ingrese con admin / admin123.",
            absolute.display()
        ),
        settings: view(state)?,
    })
}

pub fn set_folio(state: &AppState, input: FolioInput) -> Result<i64, ApiError> {
    if input.next_folio < 1 || input.next_folio > 999_999_999 {
        return Err(ApiError::bad_request(
            "El correlativo debe estar entre 1 y 999,999,999.",
        ));
    }
    let conn = state.db.get()?;
    let max_folio = pass_repo::max_folio(&conn)?;
    if input.next_folio <= max_folio {
        return Err(ApiError::conflict(format!(
            "El correlativo debe ser mayor que el ultimo folio emitido ({max_folio})."
        )));
    }
    pass_repo::set_next_folio(&conn, input.next_folio)?;
    realtime::emit(
        state,
        "settings.folio",
        serde_json::json!({ "next_folio": input.next_folio }),
    );
    Ok(input.next_folio)
}
