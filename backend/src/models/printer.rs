use serde::{Deserialize, Serialize};

use crate::models::pass::PrintTicket;

#[derive(Debug, Clone, Serialize)]
pub struct Printer {
    pub id: i64,
    pub name: String,
    pub connection_type: String,
    pub delivery_mode: String,
    pub host: String,
    pub port: u16,
    pub local_printer_name: String,
    pub bridge_agent_id: Option<i64>,
    pub print_logo: bool,
    pub cut_mode: String,
    pub open_cash_drawer: bool,
    pub active: bool,
    pub is_default: bool,
    pub created_at: String,
}

impl Printer {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let port_raw: i64 = row.get("port")?;
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            connection_type: row.get("connection_type")?,
            delivery_mode: row.get("delivery_mode")?,
            host: row.get("host")?,
            port: u16::try_from(port_raw).unwrap_or(9100),
            local_printer_name: row.get("local_printer_name")?,
            bridge_agent_id: row.get("bridge_agent_id")?,
            print_logo: row.get::<_, i64>("print_logo")? != 0,
            cut_mode: row.get("cut_mode")?,
            open_cash_drawer: row.get::<_, i64>("open_cash_drawer")? != 0,
            active: row.get::<_, i64>("active")? != 0,
            is_default: row.get::<_, i64>("is_default")? != 0,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrinterInput {
    pub name: String,
    pub connection_type: String,
    pub delivery_mode: String,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub local_printer_name: String,
    #[serde(default)]
    pub bridge_agent_id: Option<i64>,
    #[serde(default = "default_true")]
    pub print_logo: bool,
    #[serde(default = "default_cut_mode")]
    pub cut_mode: String,
    #[serde(default)]
    pub open_cash_drawer: bool,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub is_default: bool,
}

fn default_port() -> u16 {
    9100
}

fn default_true() -> bool {
    true
}

fn default_cut_mode() -> String {
    "PARTIAL".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct PrintAgent {
    pub id: i64,
    pub name: String,
    pub token: String,
    pub active: bool,
    pub last_seen_at: Option<String>,
    pub reported_printers: Vec<String>,
    pub created_at: String,
    pub online: bool,
}

impl PrintAgent {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let json_str: String = row.get("reported_printers_json")?;
        let reported_printers =
            serde_json::from_str::<Vec<String>>(&json_str).unwrap_or_default();
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            token: row.get("token")?,
            active: row.get::<_, i64>("active")? != 0,
            last_seen_at: row.get("last_seen_at")?,
            reported_printers,
            created_at: row.get("created_at")?,
            online: false,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePrintAgentInput {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DirectPrintInput {
    #[serde(default)]
    pub printer_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectPrintResponse {
    pub mode: String,
    pub printer_id: Option<i64>,
    pub printer_name: String,
    pub message: String,
    pub ticket: PrintTicket,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocalDevicesResponse {
    pub server_printers: Vec<String>,
    pub agent_printers: Vec<AgentPrintersGroup>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentPrintersGroup {
    pub agent_id: i64,
    pub agent_name: String,
    pub online: bool,
    pub printers: Vec<String>,
}
