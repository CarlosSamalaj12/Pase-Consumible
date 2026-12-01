use chrono::{Local, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Terminal {
    pub id: i64,
    pub terminal_key: String,
    pub name: String,
    pub platform: String,
    pub browser: String,
    pub user_agent: String,
    pub ip_address: String,
    pub screen: String,
    pub language: String,
    pub timezone: String,
    pub cpu_cores: Option<i64>,
    pub memory_gb: Option<f64>,
    pub status: String,
    pub printer_name: String,
    pub printer_id: Option<i64>,
    pub last_seen_at: String,
    pub approved_at: Option<String>,
    pub approved_by: Option<String>,
    pub created_at: String,
    pub online: bool,
}

impl Terminal {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            terminal_key: row.get("terminal_key")?,
            name: row.get("name")?,
            platform: row.get("platform")?,
            browser: row.get("browser")?,
            user_agent: row.get("user_agent")?,
            ip_address: row.get("ip_address")?,
            screen: row.get("screen")?,
            language: row.get("language")?,
            timezone: row.get("timezone")?,
            cpu_cores: row.get("cpu_cores")?,
            memory_gb: row.get("memory_gb")?,
            status: row.get("status")?,
            printer_name: row.get("printer_name")?,
            printer_id: row.get("printer_id").unwrap_or(None),
            last_seen_at: row.get("last_seen_at")?,
            approved_at: row.get("approved_at")?,
            approved_by: row.get("approved_by")?,
            created_at: row.get("created_at")?,
            online: false,
        })
    }

    /// Un equipo se considera en linea si reporto actividad en los ultimos 2 minutos.
    pub fn with_presence(mut self) -> Self {
        self.online = NaiveDateTime::parse_from_str(&self.last_seen_at, "%Y-%m-%d %H:%M:%S")
            .map(|seen| {
                (Local::now().naive_local() - seen)
                    .num_seconds()
                    .abs()
                    <= 120
            })
            .unwrap_or(false);
        self
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterTerminalInput {
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub browser: String,
    #[serde(default)]
    pub user_agent: String,
    #[serde(default)]
    pub screen: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub timezone: String,
    #[serde(default)]
    pub cpu_cores: Option<i64>,
    #[serde(default)]
    pub memory_gb: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTerminalInput {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub printer_name: String,
    #[serde(default)]
    pub printer_id: Option<i64>,
}
