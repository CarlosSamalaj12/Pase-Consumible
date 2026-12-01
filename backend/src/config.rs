use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::ApiError;

/// Configuracion persistente del servicio (data/config.json).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_bind")]
    pub bind_address: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_db_path")]
    pub database_path: String,
    #[serde(default)]
    pub printer_name: String,
    #[serde(default)]
    pub open_browser: bool,
    #[serde(default)]
    pub business_day_start_hour: u32,
    #[serde(default = "default_hotel_name")]
    pub hotel_name: String,
    #[serde(default = "default_hotel_subtitle")]
    pub hotel_subtitle: String,
    #[serde(default = "default_copies")]
    pub copies_per_print: u32,
    #[serde(default = "default_ticket_font_scale")]
    pub ticket_font_scale: u32,
    #[serde(default)]
    pub logo_filename: Option<String>,
    #[serde(default = "default_deployment_mode")]
    pub deployment_mode: String,
    #[serde(default)]
    pub auto_print_on_create: bool,
    #[serde(default = "default_secret")]
    pub jwt_secret: String,
}

fn default_bind() -> String {
    "0.0.0.0".into()
}
fn default_port() -> u16 {
    8090
}
fn default_db_path() -> String {
    "data/pases.sqlite".into()
}
fn default_hotel_name() -> String {
    "JARDINES DEL LAGO".into()
}
fn default_hotel_subtitle() -> String {
    "Pase Consumible".into()
}
fn default_copies() -> u32 {
    2
}
fn default_ticket_font_scale() -> u32 {
    100
}
fn default_deployment_mode() -> String {
    "LOCAL".into()
}
fn default_secret() -> String {
    uuid::Uuid::new_v4().to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            bind_address: default_bind(),
            port: default_port(),
            database_path: default_db_path(),
            printer_name: String::new(),
            open_browser: true,
            business_day_start_hour: 0,
            hotel_name: default_hotel_name(),
            hotel_subtitle: default_hotel_subtitle(),
            copies_per_print: default_copies(),
            ticket_font_scale: default_ticket_font_scale(),
            logo_filename: None,
            deployment_mode: default_deployment_mode(),
            auto_print_on_create: false,
            jwt_secret: default_secret(),
        }
    }
}

impl AppConfig {
    pub fn load_or_create(paths: &Paths) -> Result<Self, ApiError> {
        if paths.config_path.exists() {
            let raw = fs::read_to_string(&paths.config_path)?;
            let mut cfg: AppConfig = serde_json::from_str(&raw).map_err(|err| {
                ApiError::internal(format!(
                    "El archivo de configuracion {} no es valido: {err}",
                    paths.config_path.display()
                ))
            })?;
            if cfg.jwt_secret.trim().is_empty() {
                cfg.jwt_secret = default_secret();
            }
            if cfg.copies_per_print == 0 {
                cfg.copies_per_print = 2;
            }
            if cfg.ticket_font_scale < 80 || cfg.ticket_font_scale > 135 {
                cfg.ticket_font_scale = 100;
            }
            if cfg.deployment_mode != "LOCAL" && cfg.deployment_mode != "VPS" {
                cfg.deployment_mode = "LOCAL".into();
            }
            if cfg.business_day_start_hour > 23 {
                cfg.business_day_start_hour = 0;
            }
            Ok(cfg)
        } else {
            let cfg = Self::default();
            cfg.save(paths)?;
            Ok(cfg)
        }
    }

    pub fn save(&self, paths: &Paths) -> Result<(), ApiError> {
        fs::create_dir_all(&paths.data_dir)?;
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(&paths.config_path, raw)?;
        Ok(())
    }
}

/// Rutas del proyecto resueltas al arrancar.
#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub data_dir: PathBuf,
    pub config_path: PathBuf,
    pub log_dir: PathBuf,
    pub frontend_dir: Option<PathBuf>,
}

impl Paths {
    pub fn discover() -> Result<Self, ApiError> {
        let cwd = env::current_dir()?;
        let exe_dir = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));

        let root = if cwd.join("frontend").join("package.json").exists() {
            cwd.clone()
        } else if cwd.file_name().map(|n| n == "backend").unwrap_or(false) {
            cwd.parent().unwrap_or(&cwd).to_path_buf()
        } else {
            cwd.clone()
        };

        let data_dir = root.join("data");
        fs::create_dir_all(&data_dir)?;

        let frontend_dir = [
            root.join("frontend").join("dist"),
            root.join("dist"),
        ]
        .into_iter()
        .chain(exe_dir.iter().map(|dir| dir.join("dist")))
        .find(|candidate| candidate.join("index.html").exists());

        Ok(Self {
            data_dir,
            config_path: root.join("data").join("config.json"),
            log_dir: root.join("logs"),
            root,
            frontend_dir,
        })
    }

    /// Convierte la ruta configurada (posiblemente relativa) en absoluta.
    pub fn resolve_db_path(&self, configured: &str) -> PathBuf {
        let candidate = PathBuf::from(configured.trim());
        if candidate.is_absolute() {
            candidate
        } else {
            self.root.join(candidate)
        }
    }

    /// Resuelve un archivo de logo dentro de data/ sin permitir rutas relativas peligrosas.
    pub fn logo_path(&self, filename: &str) -> Option<PathBuf> {
        let name = Path::new(filename).file_name()?.to_str()?;
        if name.is_empty() {
            return None;
        }
        Some(self.data_dir.join(name))
    }
}
