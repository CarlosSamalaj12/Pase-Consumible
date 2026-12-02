use rusqlite::Connection;

use crate::db::DbConn;
use crate::error::ApiError;
use crate::models::permission::{default_allowed, PERMISSIONS, ROLES};
use crate::utils::password::hash_password;
use crate::utils::time::now_string;

const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    username      TEXT NOT NULL COLLATE NOCASE UNIQUE,
    full_name     TEXT NOT NULL,
    role          TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    active        INTEGER NOT NULL DEFAULT 1,
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS service_types (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL COLLATE NOCASE UNIQUE,
    price_adult REAL NOT NULL DEFAULT 0,
    price_child REAL NOT NULL DEFAULT 0,
    active      INTEGER NOT NULL DEFAULT 1,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS areas (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE,
    active     INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS payment_methods (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE,
    active     INTEGER NOT NULL DEFAULT 1,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS role_permissions (
    role       TEXT NOT NULL,
    permission TEXT NOT NULL,
    allowed    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (role, permission)
);

CREATE TABLE IF NOT EXISTS folio_counters (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    last_folio INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS passes (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    folio             INTEGER NOT NULL UNIQUE,
    service_type_id   INTEGER NOT NULL REFERENCES service_types(id),
    service_name      TEXT NOT NULL,
    area_id           INTEGER NOT NULL REFERENCES areas(id),
    area_name         TEXT NOT NULL,
    payment_method_id INTEGER NOT NULL REFERENCES payment_methods(id),
    payment_name      TEXT NOT NULL,
    adults            INTEGER NOT NULL,
    children          INTEGER NOT NULL DEFAULT 0,
    price_adult       REAL NOT NULL,
    price_child       REAL NOT NULL,
    total             REAL NOT NULL,
    customer_name     TEXT NOT NULL,
    requires_invoice  INTEGER NOT NULL DEFAULT 0,
    status            TEXT NOT NULL DEFAULT 'EMITIDO'
                      CHECK (status IN ('EMITIDO', 'LIQUIDADO', 'ANULADO')),
    seller_id         INTEGER REFERENCES users(id),
    seller_name       TEXT NOT NULL,
    area_consumo      TEXT,
    monto_cuenta      REAL,
    no_chk            TEXT,
    liquidated_at     TEXT,
    liquidated_by     TEXT,
    cancelled_at      TEXT,
    cancelled_by      TEXT,
    cancel_reason     TEXT,
    print_count       INTEGER NOT NULL DEFAULT 0,
    reprint_count     INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL,
    business_date     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pass_reprints (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    pass_id    INTEGER NOT NULL REFERENCES passes(id) ON DELETE CASCADE,
    reprint_no INTEGER NOT NULL,
    printed_by TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_passes_business_date ON passes(business_date);
CREATE INDEX IF NOT EXISTS idx_passes_status ON passes(status);
CREATE INDEX IF NOT EXISTS idx_passes_created_at ON passes(created_at);
CREATE INDEX IF NOT EXISTS idx_passes_customer ON passes(customer_name);
CREATE INDEX IF NOT EXISTS idx_passes_seller ON passes(seller_id);
CREATE INDEX IF NOT EXISTS idx_pass_reprints_pass ON pass_reprints(pass_id);

CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);
"#;

const SCHEMA_V2_TERMINALS: &str = r#"
CREATE TABLE IF NOT EXISTS terminals (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    terminal_key  TEXT NOT NULL UNIQUE,
    name          TEXT NOT NULL,
    platform      TEXT NOT NULL DEFAULT '',
    browser       TEXT NOT NULL DEFAULT '',
    user_agent    TEXT NOT NULL DEFAULT '',
    ip_address    TEXT NOT NULL DEFAULT '',
    screen        TEXT NOT NULL DEFAULT '',
    language      TEXT NOT NULL DEFAULT '',
    timezone      TEXT NOT NULL DEFAULT '',
    cpu_cores     INTEGER,
    memory_gb     REAL,
    status        TEXT NOT NULL DEFAULT 'PENDING'
                  CHECK (status IN ('PENDING', 'ACTIVE', 'BLOCKED')),
    printer_name  TEXT NOT NULL DEFAULT '',
    last_seen_at  TEXT NOT NULL,
    approved_at   TEXT,
    approved_by   TEXT,
    created_at    TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_terminals_status ON terminals(status);
CREATE INDEX IF NOT EXISTS idx_terminals_last_seen ON terminals(last_seen_at);
"#;

const SCHEMA_V3_PRINTERS: &str = r#"
CREATE TABLE IF NOT EXISTS print_agents (
    id                     INTEGER PRIMARY KEY AUTOINCREMENT,
    name                   TEXT NOT NULL COLLATE NOCASE UNIQUE,
    token                  TEXT NOT NULL UNIQUE,
    active                 INTEGER NOT NULL DEFAULT 1,
    last_seen_at           TEXT,
    reported_printers_json TEXT NOT NULL DEFAULT '[]',
    created_at             TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS printers (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    name               TEXT NOT NULL COLLATE NOCASE UNIQUE,
    connection_type    TEXT NOT NULL DEFAULT 'NETWORK'
                       CHECK (connection_type IN ('LOCAL', 'NETWORK', 'BROWSER')),
    delivery_mode      TEXT NOT NULL DEFAULT 'DIRECT'
                       CHECK (delivery_mode IN ('DIRECT', 'BRIDGE')),
    host               TEXT NOT NULL DEFAULT '',
    port               INTEGER NOT NULL DEFAULT 9100,
    local_printer_name TEXT NOT NULL DEFAULT '',
    bridge_agent_id    INTEGER REFERENCES print_agents(id) ON DELETE SET NULL,
    print_logo         INTEGER NOT NULL DEFAULT 1,
    cut_mode           TEXT NOT NULL DEFAULT 'PARTIAL'
                       CHECK (cut_mode IN ('PARTIAL', 'FULL', 'NONE')),
    open_cash_drawer   INTEGER NOT NULL DEFAULT 0,
    active             INTEGER NOT NULL DEFAULT 1,
    is_default         INTEGER NOT NULL DEFAULT 0,
    created_at         TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_printers_active ON printers(active);
CREATE INDEX IF NOT EXISTS idx_print_agents_token ON print_agents(token);
"#;

pub fn run(conn: &mut DbConn) -> Result<(), ApiError> {
    let tx = conn.transaction()?;
    tx.execute_batch(SCHEMA_V1)?;
    tx.execute_batch(SCHEMA_V2_TERMINALS)?;
    tx.execute_batch(SCHEMA_V3_PRINTERS)?;

    // Agrega printer_id a terminals si aun no existe (bases creadas en v2).
    let has_printer_id: bool = tx
        .prepare("PRAGMA table_info(terminals)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .filter_map(Result::ok)
        .any(|col| col == "printer_id");
    if !has_printer_id {
        tx.execute(
            "ALTER TABLE terminals ADD COLUMN printer_id INTEGER REFERENCES printers(id) ON DELETE SET NULL",
            [],
        )?;
    }

    // Agrega columnas de verificacion a passes si aun no existen (bases creadas en v1-v3).
    let pass_cols: Vec<String> = tx
        .prepare("PRAGMA table_info(passes)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .filter_map(Result::ok)
        .collect();
    if !pass_cols.iter().any(|col| col == "verified") {
        tx.execute(
            "ALTER TABLE passes ADD COLUMN verified INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }
    if !pass_cols.iter().any(|col| col == "verified_at") {
        tx.execute("ALTER TABLE passes ADD COLUMN verified_at TEXT", [])?;
    }
    if !pass_cols.iter().any(|col| col == "verified_by") {
        tx.execute("ALTER TABLE passes ADD COLUMN verified_by TEXT", [])?;
    }

    let applied: i64 = tx.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    if applied < 1 {
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            [now_string()],
        )?;
    }
    if applied < 2 {
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (2, ?1)",
            [now_string()],
        )?;
    }
    if applied < 3 {
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (3, ?1)",
            [now_string()],
        )?;
    }
    if applied < 4 {
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (4, ?1)",
            [now_string()],
        )?;
    }
    seed_catalogs(&tx)?;
    seed_admin(&tx)?;
    seed_permissions(&tx)?;
    seed_default_printer(&tx)?;
    tx.execute(
        "INSERT OR IGNORE INTO folio_counters (id, last_folio) VALUES (1, 14797)",
        [],
    )?;
    tx.commit()?;
    Ok(())
}

fn seed_default_printer(conn: &Connection) -> Result<(), ApiError> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM printers", [], |row| row.get(0))?;
    if count == 0 {
        conn.execute(
            "INSERT INTO printers (
                name, connection_type, delivery_mode, host, port, local_printer_name,
                bridge_agent_id, print_logo, cut_mode, open_cash_drawer, active, is_default, created_at
             ) VALUES (
                'NAVEGADOR WEB (80 MM)', 'BROWSER', 'DIRECT', '', 9100, '',
                NULL, 1, 'PARTIAL', 0, 1, 1, ?1
             )",
            [now_string()],
        )?;
    }
    Ok(())
}

fn seed_catalogs(conn: &Connection) -> Result<(), ApiError> {
    let now = now_string();

    let services: i64 =
        conn.query_row("SELECT COUNT(*) FROM service_types", [], |row| row.get(0))?;
    if services == 0 {
        let defaults = [
            ("PASE CONSUMIBLE", 50.0, 0.0, 1),
            ("DESAYUNO", 65.0, 45.0, 2),
            ("PASE CONSUMIBLE & DESAYUNO", 65.0, 45.0, 3),
            ("DESAYUNO DOMINICAL", 95.0, 65.0, 4),
            ("PASE CONSUMIBLE & DESAYUNO D", 95.0, 65.0, 5),
        ];
        for (name, adult, child, order) in defaults {
            conn.execute(
                "INSERT INTO service_types (name, price_adult, price_child, active, sort_order, created_at)
                 VALUES (?1, ?2, ?3, 1, ?4, ?5)",
                rusqlite::params![name, adult, child, order, now],
            )?;
        }
    }

    let areas: i64 = conn.query_row("SELECT COUNT(*) FROM areas", [], |row| row.get(0))?;
    if areas == 0 {
        for (index, name) in ["FLOR DE CAFÉ", "RESTAURANTE", "ELDECK"].iter().enumerate() {
            conn.execute(
                "INSERT INTO areas (name, active, sort_order, created_at) VALUES (?1, 1, ?2, ?3)",
                rusqlite::params![name, index as i64 + 1, now],
            )?;
        }
    }

    let payments: i64 =
        conn.query_row("SELECT COUNT(*) FROM payment_methods", [], |row| row.get(0))?;
    if payments == 0 {
        for (index, name) in ["EFECTIVO", "TARJETA"].iter().enumerate() {
            conn.execute(
                "INSERT INTO payment_methods (name, active, sort_order, created_at)
                 VALUES (?1, 1, ?2, ?3)",
                rusqlite::params![name, index as i64 + 1, now],
            )?;
        }
    }
    Ok(())
}

fn seed_admin(conn: &Connection) -> Result<(), ApiError> {
    let users: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))?;
    if users == 0 {
        let hash = hash_password("admin123")?;
        conn.execute(
            "INSERT INTO users (username, full_name, role, password_hash, active, created_at)
             VALUES ('admin', 'ADMINISTRADOR', 'ADMIN', ?1, 1, ?2)",
            rusqlite::params![hash, now_string()],
        )?;
    }
    Ok(())
}

fn seed_permissions(conn: &Connection) -> Result<(), ApiError> {
    for role in ROLES {
        for permission in PERMISSIONS {
            let allowed = default_allowed(role, permission.key);
            conn.execute(
                "INSERT OR IGNORE INTO role_permissions (role, permission, allowed)
                 VALUES (?1, ?2, ?3)",
                rusqlite::params![role, permission.key, if allowed { 1 } else { 0 }],
            )?;
        }
    }
    Ok(())
}
