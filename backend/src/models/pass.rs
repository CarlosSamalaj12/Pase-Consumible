use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct Pass {
    pub id: i64,
    pub folio: i64,
    pub service_type_id: i64,
    pub service_name: String,
    pub area_id: i64,
    pub area_name: String,
    pub payment_method_id: i64,
    pub payment_name: String,
    pub adults: i64,
    pub children: i64,
    pub price_adult: f64,
    pub price_child: f64,
    pub total: f64,
    pub customer_name: String,
    pub requires_invoice: bool,
    pub status: String,
    pub seller_id: Option<i64>,
    pub seller_name: String,
    pub area_consumo: Option<String>,
    pub monto_cuenta: Option<f64>,
    pub no_chk: Option<String>,
    pub liquidated_at: Option<String>,
    pub liquidated_by: Option<String>,
    pub cancelled_at: Option<String>,
    pub cancelled_by: Option<String>,
    pub cancel_reason: Option<String>,
    pub verified: bool,
    pub verified_at: Option<String>,
    pub verified_by: Option<String>,
    pub print_count: i64,
    pub reprint_count: i64,
    pub created_at: String,
    pub business_date: String,
}

impl Pass {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            folio: row.get("folio")?,
            service_type_id: row.get("service_type_id")?,
            service_name: row.get("service_name")?,
            area_id: row.get("area_id")?,
            area_name: row.get("area_name")?,
            payment_method_id: row.get("payment_method_id")?,
            payment_name: row.get("payment_name")?,
            adults: row.get("adults")?,
            children: row.get("children")?,
            price_adult: row.get("price_adult")?,
            price_child: row.get("price_child")?,
            total: row.get("total")?,
            customer_name: row.get("customer_name")?,
            requires_invoice: row.get::<_, i64>("requires_invoice")? != 0,
            status: row.get("status")?,
            seller_id: row.get("seller_id")?,
            seller_name: row.get("seller_name")?,
            area_consumo: row.get("area_consumo")?,
            monto_cuenta: row.get("monto_cuenta")?,
            no_chk: row.get("no_chk")?,
            liquidated_at: row.get("liquidated_at")?,
            liquidated_by: row.get("liquidated_by")?,
            cancelled_at: row.get("cancelled_at")?,
            cancelled_by: row.get("cancelled_by")?,
            cancel_reason: row.get("cancel_reason")?,
            verified: row.get::<_, i64>("verified").unwrap_or(0) != 0,
            verified_at: row.get("verified_at").ok().flatten(),
            verified_by: row.get("verified_by").ok().flatten(),
            print_count: row.get("print_count")?,
            reprint_count: row.get("reprint_count")?,
            created_at: row.get("created_at")?,
            business_date: row.get("business_date")?,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Reprint {
    pub id: i64,
    pub pass_id: i64,
    pub reprint_no: i64,
    pub printed_by: String,
    pub created_at: String,
}

impl Reprint {
    pub fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            pass_id: row.get("pass_id")?,
            reprint_no: row.get("reprint_no")?,
            printed_by: row.get("printed_by")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PassTotals {
    pub passes: i64,
    pub adults: i64,
    pub children: i64,
    pub charged_total: f64,
    pub consumption_total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PassWithDaily {
    pub pass: Pass,
    pub daily: PassTotals,
}

#[derive(Debug, Clone, Serialize)]
pub struct PassListResponse {
    pub rows: Vec<Pass>,
    pub totals: PassTotals,
    pub daily: PassTotals,
}

#[derive(Debug, Clone, Serialize)]
pub struct PassDetail {
    pub pass: Pass,
    pub daily: PassTotals,
    pub reprints: Vec<Reprint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HotelInfo {
    pub name: String,
    pub subtitle: String,
    pub has_logo: bool,
    pub logo_url: Option<String>,
    pub ticket_font_scale: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PrintTicket {
    pub pass: Pass,
    pub daily: PassTotals,
    pub is_reprint: bool,
    pub reprint_no: Option<i64>,
    pub copies: u32,
    pub printed_at: String,
    pub printed_by: String,
    pub hotel: HotelInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePassInput {
    pub service_type_id: i64,
    pub area_id: i64,
    pub payment_method_id: i64,
    pub adults: i64,
    #[serde(default)]
    pub children: i64,
    pub customer_name: String,
    #[serde(default)]
    pub requires_invoice: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePassInput {
    pub service_type_id: Option<i64>,
    pub area_id: Option<i64>,
    pub payment_method_id: Option<i64>,
    pub adults: Option<i64>,
    pub children: Option<i64>,
    pub customer_name: Option<String>,
    pub requires_invoice: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiquidateInput {
    pub area_consumo: String,
    pub monto_cuenta: f64,
    pub no_chk: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CancelInput {
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VerifyInput {
    pub verified: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SetStatusInput {
    pub status: String,
}

/// Filtros compartidos por la bandeja de caja/recepcion y reportes.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PassFilters {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub time_from: Option<String>,
    pub time_to: Option<String>,
    pub status: Option<String>,
    pub verified: Option<String>,
    pub service_type_id: Option<i64>,
    pub area_id: Option<i64>,
    pub payment_method_id: Option<i64>,
    pub seller_id: Option<i64>,
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl PassFilters {
    pub fn verified_flag(&self) -> Option<i64> {
        match self.verified.as_deref().map(str::trim) {
            Some(v) if v.eq_ignore_ascii_case("1") || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("SI") => Some(1),
            Some(v) if v.eq_ignore_ascii_case("0") || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("NO") => Some(0),
            _ => None,
        }
    }

    pub fn normalized(mut self, default_date: &str) -> Self {
        self.date_from = clean_date(self.date_from, default_date);
        self.date_to = clean_date(self.date_to, default_date);
        self.status = self
            .status
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty() && s != "TODOS");
        self.time_from = self
            .time_from
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.time_to = self
            .time_to
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.q = self
            .q
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{s}%"));
        self.limit = Some(self.limit.unwrap_or(200).clamp(1, 10_000));
        self.offset = Some(self.offset.unwrap_or(0).max(0));
        self
    }
}

fn clean_date(value: Option<String>, default: &str) -> Option<String> {
    value
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(default.to_string()))
}

#[derive(Debug, Clone)]
pub struct NewPass {
    pub folio: i64,
    pub service_type_id: i64,
    pub service_name: String,
    pub area_id: i64,
    pub area_name: String,
    pub payment_method_id: i64,
    pub payment_name: String,
    pub adults: i64,
    pub children: i64,
    pub price_adult: f64,
    pub price_child: f64,
    pub total: f64,
    pub customer_name: String,
    pub requires_invoice: bool,
    pub seller_id: i64,
    pub seller_name: String,
    pub created_at: String,
    pub business_date: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SellerOption {
    pub id: i64,
    pub name: String,
}
