use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ServiceType {
    pub id: i64,
    pub name: String,
    pub price_adult: f64,
    pub price_child: f64,
    pub active: bool,
    pub sort_order: i64,
    pub created_at: String,
}

impl ServiceType {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            price_adult: row.get("price_adult")?,
            price_child: row.get("price_child")?,
            active: row.get::<_, i64>("active")? != 0,
            sort_order: row.get("sort_order")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Area {
    pub id: i64,
    pub name: String,
    pub active: bool,
    pub sort_order: i64,
    pub created_at: String,
}

impl Area {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            active: row.get::<_, i64>("active")? != 0,
            sort_order: row.get("sort_order")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PaymentMethod {
    pub id: i64,
    pub name: String,
    pub active: bool,
    pub sort_order: i64,
    pub created_at: String,
}

impl PaymentMethod {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            active: row.get::<_, i64>("active")? != 0,
            sort_order: row.get("sort_order")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CatalogBundle {
    pub services: Vec<ServiceType>,
    pub areas: Vec<Area>,
    pub payment_methods: Vec<PaymentMethod>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServiceInput {
    pub name: String,
    pub price_adult: f64,
    pub price_child: f64,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AreaInput {
    pub name: String,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaymentMethodInput {
    pub name: String,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub sort_order: i64,
}

fn default_true() -> bool {
    true
}
