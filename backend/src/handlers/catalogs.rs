use axum::extract::{Path, State};
use axum::Json;
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::catalog::{
    Area, AreaInput, CatalogBundle, PaymentMethod, PaymentMethodInput, ServiceInput, ServiceType,
};
use crate::realtime;
use crate::services::catalog_service;
use crate::state::AppState;

pub async fn bundle(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<CatalogBundle>, ApiError> {
    Ok(Json(catalog_service::bundle(&state)?))
}

pub async fn create_service(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ServiceInput>,
) -> Result<Json<ServiceType>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let created = catalog_service::create_service(&state, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "service" }));
    Ok(Json(created))
}

pub async fn update_service(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ServiceInput>,
) -> Result<Json<ServiceType>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let updated = catalog_service::update_service(&state, id, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "service" }));
    Ok(Json(updated))
}

pub async fn delete_service(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    catalog_service::delete_service(&state, id)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "service" }));
    Ok(Json(json!({ "message": "Tipo de servicio eliminado." })))
}

pub async fn create_area(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<AreaInput>,
) -> Result<Json<Area>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let created = catalog_service::create_area(&state, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "area" }));
    Ok(Json(created))
}

pub async fn update_area(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<AreaInput>,
) -> Result<Json<Area>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let updated = catalog_service::update_area(&state, id, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "area" }));
    Ok(Json(updated))
}

pub async fn delete_area(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    catalog_service::delete_area(&state, id)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "area" }));
    Ok(Json(json!({ "message": "Area eliminada." })))
}

pub async fn create_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<PaymentMethodInput>,
) -> Result<Json<PaymentMethod>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let created = catalog_service::create_payment(&state, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "payment" }));
    Ok(Json(created))
}

pub async fn update_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<PaymentMethodInput>,
) -> Result<Json<PaymentMethod>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    let updated = catalog_service::update_payment(&state, id, input)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "payment" }));
    Ok(Json(updated))
}

pub async fn delete_payment(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "catalogs.manage")?;
    catalog_service::delete_payment(&state, id)?;
    realtime::emit(&state, "catalog.changed", json!({ "kind": "payment" }));
    Ok(Json(json!({ "message": "Forma de pago eliminada." })))
}
