use std::sync::{Arc, RwLock};

use socketioxide::SocketIo;
use tokio::sync::broadcast;

use crate::config::{AppConfig, Paths};
use crate::db::DbManager;
use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::printing::bridge::PrintBridgeHub;
use crate::realtime::RealtimeEvent;
use crate::repositories::permission_repo;

#[derive(Clone)]
pub struct AppState {
    pub paths: Paths,
    pub db: Arc<DbManager>,
    pub config: Arc<RwLock<AppConfig>>,
    pub bus: broadcast::Sender<RealtimeEvent>,
    pub io: SocketIo,
    pub print_bridge: Arc<PrintBridgeHub>,
    pub jwt_secret: Arc<String>,
}

impl AppState {
    pub fn new(paths: Paths, config: AppConfig, io: SocketIo) -> Result<Self, ApiError> {
        let db_path = paths.resolve_db_path(&config.database_path);
        let db = Arc::new(DbManager::open(&db_path)?);
        let (bus, _) = broadcast::channel(512);
        let jwt_secret = Arc::new(config.jwt_secret.clone());
        Ok(Self {
            paths,
            db,
            config: Arc::new(RwLock::new(config)),
            bus,
            io,
            print_bridge: PrintBridgeHub::new(),
            jwt_secret,
        })
    }

    pub fn config_snapshot(&self) -> AppConfig {
        self.config
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn replace_config(&self, config: AppConfig) -> Result<(), ApiError> {
        *self
            .config
            .write()
            .map_err(|_| ApiError::internal("No se pudo actualizar la configuracion."))? = config;
        Ok(())
    }

    pub fn permission_allowed(&self, role: &str, permission: &str) -> Result<bool, ApiError> {
        if role == "ADMIN" {
            return Ok(true);
        }
        let conn = self.db.get()?;
        permission_repo::is_allowed(&conn, role, permission)
    }

    pub fn require(&self, user: &AuthUser, permission: &str) -> Result<(), ApiError> {
        if self.permission_allowed(&user.role, permission)? {
            Ok(())
        } else {
            Err(ApiError::forbidden(format!(
                "No tiene permiso para realizar esta accion ({permission})."
            )))
        }
    }

    pub fn require_any(&self, user: &AuthUser, permissions: &[&str]) -> Result<(), ApiError> {
        for permission in permissions {
            if self.permission_allowed(&user.role, permission)? {
                return Ok(());
            }
        }
        Err(ApiError::forbidden(
            "No tiene permiso para acceder a este modulo.",
        ))
    }
}
