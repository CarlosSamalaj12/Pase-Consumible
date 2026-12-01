use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;
use crate::utils::time::now_string;

pub async fn health(State(_state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "pases-jardines",
        "version": env!("CARGO_PKG_VERSION"),
        "time": now_string(),
    }))
}
