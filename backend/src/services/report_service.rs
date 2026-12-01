use crate::error::ApiError;
use crate::models::pass::{PassFilters, PassListResponse, SellerOption};
use crate::repositories::pass_repo;
use crate::state::AppState;

use super::pass_service;

pub fn query(state: &AppState, filters: PassFilters) -> Result<PassListResponse, ApiError> {
    pass_service::list(state, filters)
}

pub fn sellers(state: &AppState) -> Result<Vec<SellerOption>, ApiError> {
    let conn = state.db.get()?;
    pass_repo::list_sellers(&conn)
}
