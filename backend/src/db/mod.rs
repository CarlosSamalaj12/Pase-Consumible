pub mod migrations;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::Duration;

use r2d2_sqlite::SqliteConnectionManager;

use crate::error::ApiError;

pub type DbPool = r2d2::Pool<SqliteConnectionManager>;
pub type DbConn = r2d2::PooledConnection<SqliteConnectionManager>;

/// Administra el pool activo y permite cambiar de archivo SQLite en caliente.
pub struct DbManager {
    pool: RwLock<DbPool>,
    path: RwLock<PathBuf>,
}

impl DbManager {
    pub fn open(path: &Path) -> Result<Self, ApiError> {
        if path.is_dir() {
            return Err(ApiError::bad_request(format!(
                "La ruta {} es una carpeta. Indique el archivo .sqlite o .db.",
                path.display()
            )));
        }
        let pool = build_pool(path)?;
        let manager = Self {
            pool: RwLock::new(pool),
            path: RwLock::new(path.to_path_buf()),
        };
        {
            let mut conn = manager.get()?;
            migrations::run(&mut conn)?;
        }
        Ok(manager)
    }

    pub fn get(&self) -> Result<DbConn, ApiError> {
        self.pool
            .read()
            .map_err(|_| ApiError::internal("El pool de base de datos no esta disponible."))?
            .get()
            .map_err(ApiError::from)
    }

    pub fn path(&self) -> PathBuf {
        self.path
            .read()
            .map(|p| p.clone())
            .unwrap_or_else(|_| PathBuf::new())
    }

    /// Crea (si hace falta) e inicializa un nuevo archivo y lo deja como activo.
    pub fn switch(&self, path: &Path) -> Result<(), ApiError> {
        if path.is_dir() {
            return Err(ApiError::bad_request(format!(
                "La ruta {} es una carpeta. Indique el archivo .sqlite o .db.",
                path.display()
            )));
        }
        let pool = build_pool(path)?;
        {
            let mut conn = pool.get().map_err(ApiError::from)?;
            migrations::run(&mut conn)?;
        }
        *self
            .pool
            .write()
            .map_err(|_| ApiError::internal("No se pudo cambiar la base de datos."))? = pool;
        *self
            .path
            .write()
            .map_err(|_| ApiError::internal("No se pudo actualizar la ruta de la base de datos."))? =
            path.to_path_buf();
        Ok(())
    }
}

fn build_pool(path: &Path) -> Result<DbPool, ApiError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    // WAL queda grabado en el archivo: se activa una sola vez antes de abrir el
    // pool. Asi las conexiones concurrentes no compiten por cambiar el modo.
    {
        let conn = rusqlite::Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;")?;
    }

    let manager = SqliteConnectionManager::file(path).with_init(|conn| {
        conn.execute_batch(
            "PRAGMA busy_timeout = 5000;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )
    });
    r2d2::Pool::builder()
        .max_size(8)
        .connection_timeout(Duration::from_secs(15))
        .build(manager)
        .map_err(ApiError::from)
}
