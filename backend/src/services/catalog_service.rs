use crate::error::ApiError;
use crate::models::catalog::{
    Area, AreaInput, CatalogBundle, PaymentMethod, PaymentMethodInput, ServiceInput, ServiceType,
};
use crate::repositories::catalog_repo;
use crate::state::AppState;
use crate::utils::validation;

pub fn bundle(state: &AppState) -> Result<CatalogBundle, ApiError> {
    let conn = state.db.get()?;
    Ok(CatalogBundle {
        services: catalog_repo::list_services(&conn)?,
        areas: catalog_repo::list_areas(&conn)?,
        payment_methods: catalog_repo::list_payment_methods(&conn)?,
    })
}

fn service_input(mut input: ServiceInput) -> Result<ServiceInput, ApiError> {
    input.name = validation::required_upper(&input.name, "nombre del servicio", 60)?;
    input.price_adult = validation::money(input.price_adult, "adulto")?;
    input.price_child = validation::money(input.price_child, "nino")?;
    input.sort_order = input.sort_order.clamp(0, 999);
    Ok(input)
}

fn area_input(mut input: AreaInput) -> Result<AreaInput, ApiError> {
    input.name = validation::required_upper(&input.name, "nombre del area", 60)?;
    input.sort_order = input.sort_order.clamp(0, 999);
    Ok(input)
}

fn payment_input(mut input: PaymentMethodInput) -> Result<PaymentMethodInput, ApiError> {
    input.name = validation::required_upper(&input.name, "forma de pago", 40)?;
    input.sort_order = input.sort_order.clamp(0, 999);
    Ok(input)
}

pub fn create_service(state: &AppState, input: ServiceInput) -> Result<ServiceType, ApiError> {
    let input = service_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::create_service(&conn, &input)
}

pub fn update_service(
    state: &AppState,
    id: i64,
    input: ServiceInput,
) -> Result<ServiceType, ApiError> {
    let input = service_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::update_service(&conn, id, &input)
}

pub fn delete_service(state: &AppState, id: i64) -> Result<(), ApiError> {
    let conn = state.db.get()?;
    if catalog_repo::find_service(&conn, id)?.is_none() {
        return Err(ApiError::not_found("Tipo de servicio no encontrado."));
    }
    if catalog_repo::service_in_use(&conn, id)? {
        return Err(ApiError::conflict(
            "No se puede eliminar este tipo de servicio porque tiene pases emitidos. Desactívelo para conservar el historial.",
        ));
    }
    catalog_repo::delete_service(&conn, id)
}

pub fn create_area(state: &AppState, input: AreaInput) -> Result<Area, ApiError> {
    let input = area_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::create_area(&conn, &input)
}

pub fn update_area(state: &AppState, id: i64, input: AreaInput) -> Result<Area, ApiError> {
    let input = area_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::update_area(&conn, id, &input)
}

pub fn delete_area(state: &AppState, id: i64) -> Result<(), ApiError> {
    let conn = state.db.get()?;
    if catalog_repo::find_area(&conn, id)?.is_none() {
        return Err(ApiError::not_found("Area no encontrada."));
    }
    if catalog_repo::area_in_use(&conn, id)? {
        return Err(ApiError::conflict(
            "No se puede eliminar esta area porque tiene pases emitidos. Desactívela para conservar el historial.",
        ));
    }
    catalog_repo::delete_area(&conn, id)
}

pub fn create_payment(
    state: &AppState,
    input: PaymentMethodInput,
) -> Result<PaymentMethod, ApiError> {
    let input = payment_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::create_payment(&conn, &input)
}

pub fn update_payment(
    state: &AppState,
    id: i64,
    input: PaymentMethodInput,
) -> Result<PaymentMethod, ApiError> {
    let input = payment_input(input)?;
    let conn = state.db.get()?;
    catalog_repo::update_payment(&conn, id, &input)
}

pub fn delete_payment(state: &AppState, id: i64) -> Result<(), ApiError> {
    let conn = state.db.get()?;
    if catalog_repo::find_payment(&conn, id)?.is_none() {
        return Err(ApiError::not_found("Forma de pago no encontrada."));
    }
    if catalog_repo::payment_in_use(&conn, id)? {
        return Err(ApiError::conflict(
            "No se puede eliminar esta forma de pago porque tiene pases emitidos. Desactívela para conservar el historial.",
        ));
    }
    catalog_repo::delete_payment(&conn, id)
}

