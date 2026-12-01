use serde::{Deserialize, Serialize};

use crate::models::pass::Pass;

#[derive(Debug, Clone, Default, Serialize)]
pub struct DashboardSummary {
    pub passes: i64,
    pub emitted: i64,
    pub liquidated: i64,
    pub cancelled: i64,
    pub adults: i64,
    pub children: i64,
    pub charged_total: f64,
    pub consumption_total: f64,
    pub difference: f64,
    pub refunds_due: f64,
    pub extra_paid: f64,
    pub invoice_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AreaBreakdown {
    pub area_name: String,
    pub passes: i64,
    pub adults: i64,
    pub children: i64,
    pub charged_total: f64,
    pub liquidated_passes: i64,
    pub consumption_total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceBreakdown {
    pub service_name: String,
    pub passes: i64,
    pub adults: i64,
    pub children: i64,
    pub charged_total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PaymentBreakdown {
    pub payment_name: String,
    pub passes: i64,
    pub charged_total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardResponse {
    pub business_date: String,
    pub summary: DashboardSummary,
    pub by_area: Vec<AreaBreakdown>,
    pub by_service: Vec<ServiceBreakdown>,
    pub by_payment: Vec<PaymentBreakdown>,
    pub recent: Vec<Pass>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DashboardQuery {
    pub date: Option<String>,
}
