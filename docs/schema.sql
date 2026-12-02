-- Esquema SQLite de referencia · Pases Jardines del Lago
-- El backend aplica esta estructura automáticamente al abrir o cambiar la base
-- (backend/src/db/migrations.rs). Este archivo sirve como documentación y para
-- inspección manual con sqlite3.

PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version    INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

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
    verified          INTEGER NOT NULL DEFAULT 0,
    verified_at       TEXT,
    verified_by       TEXT,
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
    printer_id    INTEGER REFERENCES printers(id) ON DELETE SET NULL,
    last_seen_at  TEXT NOT NULL,
    approved_at   TEXT,
    approved_by   TEXT,
    created_at    TEXT NOT NULL
);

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

CREATE INDEX IF NOT EXISTS idx_passes_business_date ON passes(business_date);
CREATE INDEX IF NOT EXISTS idx_passes_status ON passes(status);
CREATE INDEX IF NOT EXISTS idx_passes_created_at ON passes(created_at);
CREATE INDEX IF NOT EXISTS idx_passes_customer ON passes(customer_name);
CREATE INDEX IF NOT EXISTS idx_passes_seller ON passes(seller_id);
CREATE INDEX IF NOT EXISTS idx_pass_reprints_pass ON pass_reprints(pass_id);
CREATE INDEX IF NOT EXISTS idx_terminals_status ON terminals(status);
CREATE INDEX IF NOT EXISTS idx_terminals_last_seen ON terminals(last_seen_at);

-- Catálogos iniciales -------------------------------------------------------

INSERT OR IGNORE INTO service_types (id, name, price_adult, price_child, active, sort_order, created_at) VALUES
    (1, 'PASE CONSUMIBLE', 50.00, 0.00, 1, 1, datetime('now', 'localtime')),
    (2, 'DESAYUNO', 65.00, 45.00, 1, 2, datetime('now', 'localtime')),
    (3, 'PASE CONSUMIBLE & DESAYUNO', 65.00, 45.00, 1, 3, datetime('now', 'localtime')),
    (4, 'DESAYUNO DOMINICAL', 95.00, 65.00, 1, 4, datetime('now', 'localtime')),
    (5, 'PASE CONSUMIBLE & DESAYUNO D', 95.00, 65.00, 1, 5, datetime('now', 'localtime'));

INSERT OR IGNORE INTO areas (id, name, active, sort_order, created_at) VALUES
    (1, 'FLOR DE CAFÉ', 1, 1, datetime('now', 'localtime')),
    (2, 'RESTAURANTE', 1, 2, datetime('now', 'localtime')),
    (3, 'ELDECK', 1, 3, datetime('now', 'localtime'));

INSERT OR IGNORE INTO payment_methods (id, name, active, sort_order, created_at) VALUES
    (1, 'EFECTIVO', 1, 1, datetime('now', 'localtime')),
    (2, 'TARJETA', 1, 2, datetime('now', 'localtime'));

INSERT OR IGNORE INTO folio_counters (id, last_folio) VALUES (1, 14797);

-- Los permisos por rol y el usuario admin inicial se insertan desde Rust:
-- admin / admin123 (Argon2). Cambie la contraseña después del primer acceso.
