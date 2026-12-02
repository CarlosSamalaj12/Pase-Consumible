use chrono::{Local, NaiveDate};
use rusqlite::TransactionBehavior;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::pass::{
    CancelInput, CreatePassInput, HotelInfo, LiquidateInput, NewPass, PassDetail, PassFilters,
    PassListResponse, PassWithDaily, PrintTicket, SetStatusInput, UpdatePassInput, VerifyInput,
};
use crate::realtime;
use crate::repositories::{catalog_repo, pass_repo};
use crate::state::AppState;
use crate::utils::time::{
    business_date_for, current_business_date, now_string, validate_date, validate_time,
};
use crate::utils::validation;

pub fn create(
    state: &AppState,
    auth: &AuthUser,
    input: CreatePassInput,
) -> Result<PassWithDaily, ApiError> {
    let customer_name = validation::required_upper(&input.customer_name, "nombre del cliente", 90)?;
    let adults = validation::count(input.adults, "adultos", 1, 99)?;
    let children = validation::count(input.children, "ninos", 0, 99)?;

    let conn = state.db.get()?;
    let service = catalog_repo::find_service(&conn, input.service_type_id)?
        .ok_or_else(|| ApiError::not_found("Tipo de servicio no encontrado."))?;
    if !service.active {
        return Err(ApiError::bad_request(
            "El tipo de servicio seleccionado esta inactivo.",
        ));
    }
    let area = catalog_repo::find_area(&conn, input.area_id)?
        .ok_or_else(|| ApiError::not_found("Area no encontrada."))?;
    if !area.active {
        return Err(ApiError::bad_request("El area seleccionada esta inactiva."));
    }
    let payment = catalog_repo::find_payment(&conn, input.payment_method_id)?
        .ok_or_else(|| ApiError::not_found("Forma de pago no encontrada."))?;
    if !payment.active {
        return Err(ApiError::bad_request(
            "La forma de pago seleccionada esta inactiva.",
        ));
    }

    let total = validation::round_money(
        adults as f64 * service.price_adult + children as f64 * service.price_child,
    );
    let config = state.config_snapshot();
    let now = Local::now();
    let created_at = now.format("%Y-%m-%d %H:%M:%S").to_string();
    let business_date = business_date_for(&now, config.business_day_start_hour);

    let mut conn = state.db.get()?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let folio = pass_repo::next_folio(&tx)?;
    let new_pass = NewPass {
        folio,
        service_type_id: service.id,
        service_name: service.name.clone(),
        area_id: area.id,
        area_name: area.name.clone(),
        payment_method_id: payment.id,
        payment_name: payment.name.clone(),
        adults,
        children,
        price_adult: service.price_adult,
        price_child: service.price_child,
        total,
        customer_name,
        requires_invoice: input.requires_invoice,
        seller_id: auth.id,
        seller_name: auth.full_name.clone(),
        created_at,
        business_date: business_date.clone(),
    };
    let id = pass_repo::insert(&tx, &new_pass)?;
    let pass = pass_repo::find(&tx, id)?
        .ok_or_else(|| ApiError::internal("No se pudo leer el pase recien emitido."))?;
    let daily = pass_repo::daily(&tx, &business_date)?;
    tx.commit()?;

    realtime::emit(
        state,
        "pass.created",
        serde_json::json!({ "pass": &pass, "daily": &daily }),
    );
    Ok(PassWithDaily { pass, daily })
}

fn normalize_filters(filters: PassFilters, today: &str) -> Result<PassFilters, ApiError> {
    let mut filters = filters;
    let date_from = validate_date(
        filters.date_from.as_deref().unwrap_or(today),
        "inicial",
    )?;
    let date_to = validate_date(filters.date_to.as_deref().unwrap_or(today), "final")?;
    if NaiveDate::parse_from_str(&date_from, "%Y-%m-%d").unwrap()
        > NaiveDate::parse_from_str(&date_to, "%Y-%m-%d").unwrap()
    {
        return Err(ApiError::bad_request(
            "La fecha inicial no puede ser mayor que la fecha final.",
        ));
    }
    filters.date_from = Some(date_from);
    filters.date_to = Some(date_to);

    if let Some(value) = filters.time_from.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        filters.time_from = Some(validate_time(value, "inicial")?);
    }
    if let Some(value) = filters.time_to.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        filters.time_to = Some(validate_time(value, "final")?);
    }
    if let (Some(from), Some(to)) = (filters.time_from.as_deref(), filters.time_to.as_deref()) {
        if from > to {
            return Err(ApiError::bad_request(
                "La hora inicial no puede ser mayor que la hora final.",
            ));
        }
    }

    filters.status = match filters
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("TODOS"))
    {
        Some(value) => Some(validation::status(value)?),
        None => None,
    };
    Ok(filters.normalized(today))
}

pub fn list(state: &AppState, filters: PassFilters) -> Result<PassListResponse, ApiError> {
    let config = state.config_snapshot();
    let today = current_business_date(config.business_day_start_hour);
    let filters = normalize_filters(filters, &today)?;
    let conn = state.db.get()?;
    let rows = pass_repo::list(&conn, &filters)?;
    let totals = pass_repo::totals(&conn, &filters)?;
    let daily = pass_repo::daily(&conn, &today)?;
    Ok(PassListResponse {
        rows,
        totals,
        daily,
    })
}

pub fn detail(state: &AppState, id: i64) -> Result<PassDetail, ApiError> {
    let conn = state.db.get()?;
    let pass = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let reprints = pass_repo::list_reprints(&conn, id)?;
    let daily = pass_repo::daily(&conn, &pass.business_date)?;
    Ok(PassDetail {
        pass,
        daily,
        reprints,
    })
}

pub fn update(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
    input: UpdatePassInput,
) -> Result<PassWithDaily, ApiError> {
    let conn = state.db.get()?;
    let mut pass = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    if pass.status == "ANULADO" {
        return Err(ApiError::conflict("No se puede editar un pase anulado."));
    }

    if let Some(service_id) = input.service_type_id {
        let service = catalog_repo::find_service(&conn, service_id)?
            .ok_or_else(|| ApiError::not_found("Tipo de servicio no encontrado."))?;
        if !service.active {
            return Err(ApiError::bad_request(
                "El tipo de servicio seleccionado esta inactivo.",
            ));
        }
        pass.service_type_id = service.id;
        pass.service_name = service.name;
        pass.price_adult = service.price_adult;
        pass.price_child = service.price_child;
    }
    if let Some(area_id) = input.area_id {
        let area = catalog_repo::find_area(&conn, area_id)?
            .ok_or_else(|| ApiError::not_found("Area no encontrada."))?;
        if !area.active {
            return Err(ApiError::bad_request("El area seleccionada esta inactiva."));
        }
        pass.area_id = area.id;
        pass.area_name = area.name;
    }
    if let Some(payment_id) = input.payment_method_id {
        let payment = catalog_repo::find_payment(&conn, payment_id)?
            .ok_or_else(|| ApiError::not_found("Forma de pago no encontrada."))?;
        if !payment.active {
            return Err(ApiError::bad_request(
                "La forma de pago seleccionada esta inactiva.",
            ));
        }
        pass.payment_method_id = payment.id;
        pass.payment_name = payment.name;
    }
    if let Some(adults) = input.adults {
        pass.adults = validation::count(adults, "adultos", 1, 99)?;
    }
    if let Some(children) = input.children {
        pass.children = validation::count(children, "ninos", 0, 99)?;
    }
    if let Some(name) = input.customer_name.as_deref() {
        pass.customer_name = validation::required_upper(name, "nombre del cliente", 90)?;
    }
    if let Some(invoice) = input.requires_invoice {
        pass.requires_invoice = invoice;
    }
    pass.total = validation::round_money(
        pass.adults as f64 * pass.price_adult + pass.children as f64 * pass.price_child,
    );

    pass_repo::update_editable(&conn, &pass)?;
    let updated = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&conn, &updated.business_date)?;

    realtime::emit(
        state,
        "pass.updated",
        serde_json::json!({
            "pass": &updated,
            "daily": &daily,
            "edited_by": &auth.full_name,
        }),
    );
    Ok(PassWithDaily {
        pass: updated,
        daily,
    })
}

fn ensure_can_modify_liquidation(
    state: &AppState,
    auth: &AuthUser,
    business_date: &str,
) -> Result<(), ApiError> {
    if auth.role == "ADMIN" {
        return Ok(());
    }
    let config = state.config_snapshot();
    let today = current_business_date(config.business_day_start_hour);
    if business_date != today {
        return Err(ApiError::forbidden(
            "Solo un administrador puede modificar o liquidar pases de dias anteriores.",
        ));
    }
    Ok(())
}

pub fn liquidate(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
    input: LiquidateInput,
) -> Result<PassWithDaily, ApiError> {
    let area_consumo = validation::required_upper(&input.area_consumo, "area de consumo", 60)?;
    let monto = validation::money(input.monto_cuenta, "la cuenta")?;
    let no_chk = validation::optional_upper(input.no_chk.as_deref(), "No. CHK", 40)?;

    let conn = state.db.get()?;
    let pass = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    if pass.status == "ANULADO" {
        return Err(ApiError::conflict("No se puede liquidar un pase anulado."));
    }
    ensure_can_modify_liquidation(state, auth, &pass.business_date)?;
    if catalog_repo::find_area_by_name(&conn, &area_consumo)?.is_none() {
        return Err(ApiError::bad_request(
            "El area de consumo no existe en el catalogo. Actualice las areas en Configuracion.",
        ));
    }

    let liquidated_at = now_string();
    pass_repo::set_cashier(
        &conn,
        id,
        &area_consumo,
        monto,
        no_chk.as_deref(),
        &auth.full_name,
        &liquidated_at,
    )?;
    let updated = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&conn, &updated.business_date)?;

    realtime::emit(
        state,
        "pass.liquidated",
        serde_json::json!({
            "pass": &updated,
            "daily": &daily,
            "liquidated_by": &auth.full_name,
        }),
    );
    Ok(PassWithDaily {
        pass: updated,
        daily,
    })
}

pub fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
    input: CancelInput,
) -> Result<PassWithDaily, ApiError> {
    let reason = validation::optional_upper(input.reason.as_deref(), "motivo de anulacion", 140)?;
    let conn = state.db.get()?;
    let pass = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    if pass.status == "ANULADO" {
        return Err(ApiError::conflict("El pase ya esta anulado."));
    }
    let cancelled_at = now_string();
    pass_repo::cancel(
        &conn,
        id,
        &auth.full_name,
        &cancelled_at,
        reason.as_deref(),
    )?;
    let updated = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&conn, &updated.business_date)?;

    realtime::emit(
        state,
        "pass.cancelled",
        serde_json::json!({
            "pass": &updated,
            "daily": &daily,
            "cancelled_by": &auth.full_name,
        }),
    );
    Ok(PassWithDaily {
        pass: updated,
        daily,
    })
}

pub fn set_status(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
    input: SetStatusInput,
) -> Result<PassWithDaily, ApiError> {
    let normalized = input.status.trim().to_uppercase();
    let consumed = match normalized.as_str() {
        "LIQUIDADO" | "CONSUMIDO" => true,
        "EMITIDO" | "NO CONSUMIDO" | "NO_CONSUMIDO" => false,
        _ => {
            return Err(ApiError::bad_request(
                "Estado invalido. Use No consumido (EMITIDO) o Consumido (LIQUIDADO).",
            ));
        }
    };

    let conn = state.db.get()?;
    let pass = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    if pass.status == "ANULADO" {
        return Err(ApiError::conflict(
            "No se puede cambiar el estado de un pase anulado.",
        ));
    }
    ensure_can_modify_liquidation(state, auth, &pass.business_date)?;

    let now = now_string();
    pass_repo::set_consumption_status(&conn, id, consumed, &auth.full_name, &now)?;
    let updated = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&conn, &updated.business_date)?;

    realtime::emit(
        state,
        if consumed { "pass.liquidated" } else { "pass.updated" },
        serde_json::json!({
            "pass": &updated,
            "daily": &daily,
            "updated_by": &auth.full_name,
        }),
    );
    Ok(PassWithDaily {
        pass: updated,
        daily,
    })
}

pub fn verify(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
    input: VerifyInput,
) -> Result<PassWithDaily, ApiError> {
    let conn = state.db.get()?;
    let _ = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;

    let now = now_string();
    let (v_by, v_at) = if input.verified {
        (Some(auth.full_name.as_str()), Some(now.as_str()))
    } else {
        (None, None)
    };
    pass_repo::set_verified(&conn, id, input.verified, v_by, v_at)?;
    let updated = pass_repo::find(&conn, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&conn, &updated.business_date)?;

    realtime::emit(
        state,
        "pass.updated",
        serde_json::json!({
            "pass": &updated,
            "daily": &daily,
            "verified_by": v_by,
        }),
    );
    Ok(PassWithDaily {
        pass: updated,
        daily,
    })
}

pub fn print_ticket(
    state: &AppState,
    auth: &AuthUser,
    id: i64,
) -> Result<PrintTicket, ApiError> {
    let initial = {
        let conn = state.db.get()?;
        pass_repo::find(&conn, id)?
            .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?
    };
    if initial.print_count > 0 {
        state.require(auth, "passes.reprint")?;
    }

    let config = state.config_snapshot();
    let mut conn = state.db.get()?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (is_reprint, reprint_no) = pass_repo::register_print(&tx, id, &auth.full_name)?;
    let pass = pass_repo::find(&tx, id)?
        .ok_or_else(|| ApiError::not_found("Pase no encontrado."))?;
    let daily = pass_repo::daily(&tx, &pass.business_date)?;
    tx.commit()?;

    realtime::emit(
        state,
        "pass.printed",
        serde_json::json!({
            "pass": &pass,
            "is_reprint": is_reprint,
            "reprint_no": reprint_no,
        }),
    );

    let (has_logo, logo_url) = crate::services::settings_service::logo_status(state);

    Ok(PrintTicket {
        pass,
        daily,
        is_reprint,
        reprint_no,
        copies: config.copies_per_print,
        printed_at: now_string(),
        printed_by: auth.full_name.clone(),
        hotel: HotelInfo {
            name: config.hotel_name,
            subtitle: config.hotel_subtitle,
            has_logo,
            logo_url,
            ticket_font_scale: config.ticket_font_scale.clamp(80, 135),
        },
    })
}

