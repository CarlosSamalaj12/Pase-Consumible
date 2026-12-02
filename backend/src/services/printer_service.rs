use serde_json::json;

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::models::pass::{HotelInfo, Pass, PassTotals, PrintTicket};
use crate::models::printer::{
    AgentPrintersGroup, CreatePrintAgentInput, DirectPrintInput, DirectPrintResponse,
    LocalDevicesResponse, PrintAgent, Printer, PrinterInput,
};
use crate::printing::{escpos, transport};
use crate::realtime;
use crate::repositories::{printer_repo, terminal_repo};
use crate::services::{pass_service, settings_service};
use crate::state::AppState;
use crate::utils::time::now_string;
use crate::utils::validation;

fn normalize_printer_input(input: PrinterInput) -> Result<PrinterInput, ApiError> {
    let name = validation::required_upper(&input.name, "nombre de la impresora", 80)?;
    let connection_type = input.connection_type.trim().to_uppercase();
    if !matches!(connection_type.as_str(), "LOCAL" | "NETWORK" | "BROWSER") {
        return Err(ApiError::bad_request(
            "Tipo de conexion invalido. Use LOCAL, NETWORK o BROWSER.",
        ));
    }

    let delivery_mode = if connection_type == "BROWSER" {
        "DIRECT".to_string()
    } else {
        let mode = input.delivery_mode.trim().to_uppercase();
        if !matches!(mode.as_str(), "DIRECT" | "BRIDGE") {
            return Err(ApiError::bad_request(
                "Modo de envio invalido. Use DIRECT o BRIDGE.",
            ));
        }
        mode
    };

    let host = input.host.trim().chars().take(120).collect::<String>();
    let local_printer_name = input
        .local_printer_name
        .trim()
        .chars()
        .take(160)
        .collect::<String>();

    if connection_type == "NETWORK" {
        if host.is_empty() {
            return Err(ApiError::bad_request(
                "Indique la direccion IP o host de la impresora de red (ej. 192.168.1.50).",
            ));
        }
        if input.port == 0 {
            return Err(ApiError::bad_request(
                "El puerto TCP debe estar entre 1 y 65535 (por defecto 9100).",
            ));
        }
    }

    if connection_type == "LOCAL" && local_printer_name.is_empty() {
        return Err(ApiError::bad_request(
            "Indique el nombre exacto de la impresora instalada en Windows.",
        ));
    }

    let cut_mode = input.cut_mode.trim().to_uppercase();
    let cut_mode = match cut_mode.as_str() {
        "FULL" | "NONE" | "PARTIAL" => cut_mode,
        _ => "PARTIAL".to_string(),
    };

    Ok(PrinterInput {
        name,
        connection_type,
        delivery_mode,
        host,
        port: if input.port == 0 { 9100 } else { input.port },
        local_printer_name,
        bridge_agent_id: input.bridge_agent_id,
        print_logo: input.print_logo,
        cut_mode,
        open_cash_drawer: input.open_cash_drawer,
        active: input.active,
        is_default: input.is_default,
    })
}

pub fn list_printers(state: &AppState) -> Result<Vec<Printer>, ApiError> {
    let conn = state.db.get()?;
    printer_repo::list_printers(&conn)
}

pub fn create_printer(state: &AppState, input: PrinterInput) -> Result<Printer, ApiError> {
    let normalized = normalize_printer_input(input)?;
    let conn = state.db.get()?;
    if let Some(agent_id) = normalized.bridge_agent_id {
        if printer_repo::find_agent(&conn, agent_id)?.is_none() {
            return Err(ApiError::not_found("El agente puente seleccionado no existe."));
        }
    }
    let created = printer_repo::create_printer(&conn, &normalized)?;
    realtime::emit(state, "printers.changed", json!({ "printer": &created }));
    Ok(created)
}

pub fn update_printer(
    state: &AppState,
    id: i64,
    input: PrinterInput,
) -> Result<Printer, ApiError> {
    let normalized = normalize_printer_input(input)?;
    let conn = state.db.get()?;
    if let Some(agent_id) = normalized.bridge_agent_id {
        if printer_repo::find_agent(&conn, agent_id)?.is_none() {
            return Err(ApiError::not_found("El agente puente seleccionado no existe."));
        }
    }
    let updated = printer_repo::update_printer(&conn, id, &normalized)?;
    realtime::emit(state, "printers.changed", json!({ "printer": &updated }));
    Ok(updated)
}

pub fn delete_printer(state: &AppState, id: i64) -> Result<(), ApiError> {
    let conn = state.db.get()?;
    printer_repo::delete_printer(&conn, id)?;
    realtime::emit(state, "printers.changed", json!({ "deleted_id": id }));
    Ok(())
}

pub fn list_agents(state: &AppState) -> Result<Vec<PrintAgent>, ApiError> {
    let conn = state.db.get()?;
    let mut rows = printer_repo::list_agents(&conn)?;
    for row in &mut rows {
        row.online = state.print_bridge.is_online(row.id);
        if let Some(live_printers) = state.print_bridge.online_printers_for(row.id) {
            if !live_printers.is_empty() {
                row.reported_printers = live_printers;
            }
        }
    }
    Ok(rows)
}

pub fn create_agent(
    state: &AppState,
    input: CreatePrintAgentInput,
) -> Result<PrintAgent, ApiError> {
    let name = validation::required_upper(&input.name, "nombre del agente puente", 60)?;
    let token = format!(
        "pa_{}{}",
        uuid::Uuid::new_v4().simple(),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    );
    let conn = state.db.get()?;
    let created = printer_repo::create_agent(&conn, &name, &token)?;
    realtime::emit(state, "printers.changed", json!({ "agent_id": created.id }));
    Ok(created)
}

pub fn rotate_agent_token(state: &AppState, id: i64) -> Result<PrintAgent, ApiError> {
    let token = format!(
        "pa_{}{}",
        uuid::Uuid::new_v4().simple(),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    );
    let conn = state.db.get()?;
    let mut updated = printer_repo::rotate_agent_token(&conn, id, &token)?;
    updated.online = state.print_bridge.is_online(updated.id);
    realtime::emit(state, "printers.changed", json!({ "agent_id": updated.id }));
    Ok(updated)
}

pub fn delete_agent(state: &AppState, id: i64) -> Result<(), ApiError> {
    let conn = state.db.get()?;
    printer_repo::delete_agent(&conn, id)?;
    realtime::emit(state, "printers.changed", json!({ "deleted_agent_id": id }));
    Ok(())
}

pub async fn detect_local_devices(state: &AppState) -> Result<LocalDevicesResponse, ApiError> {
    let server_printers =
        tokio::task::spawn_blocking(transport::list_local_windows_printers)
            .await
            .unwrap_or_default();

    let agents = list_agents(state)?;
    let agent_printers = agents
        .into_iter()
        .map(|a| AgentPrintersGroup {
            agent_id: a.id,
            agent_name: a.name,
            online: a.online,
            printers: a.reported_printers,
        })
        .collect();

    Ok(LocalDevicesResponse {
        server_printers,
        agent_printers,
    })
}

async fn send_payload(
    state: &AppState,
    printer: &Printer,
    doc_name: &str,
    payload: Vec<u8>,
) -> Result<(), ApiError> {
    if printer.delivery_mode == "BRIDGE" {
        return state.print_bridge.dispatch(printer, doc_name, &payload).await;
    }

    match printer.connection_type.as_str() {
        "NETWORK" => transport::send_tcp(&printer.host, printer.port, &payload)
            .await
            .map_err(ApiError::bad_request),
        "LOCAL" => transport::send_local_raw(&printer.local_printer_name, doc_name, payload)
            .await
            .map_err(ApiError::bad_request),
        _ => Err(ApiError::bad_request(
            "Esta impresora esta configurada para imprimir desde el navegador web.",
        )),
    }
}

pub async fn test_printer(state: &AppState, auth: &AuthUser, id: i64) -> Result<String, ApiError> {
    let printer = {
        let conn = state.db.get()?;
        printer_repo::find_printer(&conn, id)?
            .ok_or_else(|| ApiError::not_found("Impresora no encontrada."))?
    };

    if printer.connection_type == "BROWSER" {
        return Ok("Esta impresora usa el navegador web. Abra la vista de prueba de 80 mm.".into());
    }

    let config = state.config_snapshot();
    let (has_logo, logo_url) = settings_service::logo_status(state);
    let stamp = now_string();
    let test_ticket = PrintTicket {
        pass: Pass {
            id: 0,
            folio: 14798,
            service_type_id: 1,
            service_name: "PASE CONSUMIBLE".into(),
            area_id: 2,
            area_name: "RESTAURANTE".into(),
            payment_method_id: 1,
            payment_name: "EFECTIVO".into(),
            adults: 2,
            children: 0,
            price_adult: 50.0,
            price_child: 0.0,
            total: 100.0,
            customer_name: "PRUEBA DE IMPRESORA 80MM".into(),
            requires_invoice: false,
            status: "EMITIDO".into(),
            seller_id: Some(auth.id),
            seller_name: auth.full_name.clone(),
            area_consumo: None,
            monto_cuenta: None,
            no_chk: None,
            liquidated_at: None,
            liquidated_by: None,
            cancelled_at: None,
            cancelled_by: None,
            cancel_reason: None,
            verified: false,
            verified_at: None,
            verified_by: None,
            print_count: 0,
            reprint_count: 0,
            created_at: stamp.clone(),
            business_date: stamp.chars().take(10).collect(),
        },
        daily: PassTotals {
            passes: 1,
            adults: 2,
            children: 0,
            charged_total: 100.0,
            consumption_total: 0.0,
        },
        is_reprint: false,
        reprint_no: None,
        copies: 1,
        printed_at: stamp,
        printed_by: auth.full_name.clone(),
        hotel: HotelInfo {
            name: config.hotel_name,
            subtitle: config.hotel_subtitle,
            has_logo,
            logo_url,
            ticket_font_scale: config.ticket_font_scale.clamp(80, 135),
        },
    };

    let logo_path = if printer.print_logo {
        let cfg = state.config_snapshot();
        cfg.logo_filename
            .as_deref()
            .and_then(|f| state.paths.logo_path(f))
            .filter(|p| p.is_file())
    } else {
        None
    };
    let escpos_bytes = escpos::build_ticket_escpos(&test_ticket, &printer, logo_path.as_deref());
    send_payload(state, &printer, "Prueba Pase Consumible 80mm", escpos_bytes).await?;

    let via = if printer.delivery_mode == "BRIDGE" {
        "vía Agente Puente"
    } else if printer.connection_type == "NETWORK" {
        "por red TCP"
    } else {
        "en impresora local"
    };
    Ok(format!(
        "Ticket de prueba enviado correctamente a {} ({via}).",
        printer.name
    ))
}

fn resolve_printer(
    state: &AppState,
    explicit_printer_id: Option<i64>,
    terminal_key: Option<&str>,
) -> Result<Option<Printer>, ApiError> {
    let conn = state.db.get()?;
    if let Some(pid) = explicit_printer_id {
        let p = printer_repo::find_printer(&conn, pid)?
            .ok_or_else(|| ApiError::not_found("La impresora seleccionada no existe."))?;
        if !p.active {
            return Err(ApiError::bad_request("La impresora seleccionada esta inactiva."));
        }
        return Ok(Some(p));
    }

    if let Some(key) = terminal_key.filter(|k| !k.trim().is_empty()) {
        if let Some(term) = terminal_repo::find_by_key(&conn, key.trim())? {
            if let Some(pid) = term.printer_id {
                if let Some(p) = printer_repo::find_printer(&conn, pid)? {
                    if p.active {
                        return Ok(Some(p));
                    }
                }
            }
        }
    }

    printer_repo::find_default_printer(&conn)
}

pub async fn print_pass_direct(
    state: &AppState,
    auth: &AuthUser,
    pass_id: i64,
    input: DirectPrintInput,
    terminal_key: Option<&str>,
) -> Result<DirectPrintResponse, ApiError> {
    let printer = resolve_printer(state, input.printer_id, terminal_key)?;
    let ticket = pass_service::print_ticket(state, auth, pass_id)?;

    let Some(printer) = printer else {
        return Ok(DirectPrintResponse {
            mode: "BROWSER".into(),
            printer_id: None,
            printer_name: "NAVEGADOR WEB (80 MM)".into(),
            message: "No hay impresora directa configurada; use la vista web de 80 mm.".into(),
            ticket,
        });
    };

    if printer.connection_type == "BROWSER" {
        return Ok(DirectPrintResponse {
            mode: "BROWSER".into(),
            printer_id: Some(printer.id),
            printer_name: printer.name,
            message: "Impresora configurada en modo navegador web.".into(),
            ticket,
        });
    }

    let logo_path = if printer.print_logo {
        let cfg = state.config_snapshot();
        cfg.logo_filename
            .as_deref()
            .and_then(|f| state.paths.logo_path(f))
            .filter(|p| p.is_file())
    } else {
        None
    };
    let escpos_bytes = escpos::build_ticket_escpos(&ticket, &printer, logo_path.as_deref());
    let doc_name = format!("Pase N° {}", ticket.pass.folio);
    send_payload(state, &printer, &doc_name, escpos_bytes).await?;

    let mode = if printer.delivery_mode == "BRIDGE" {
        "BRIDGE"
    } else {
        "DIRECT"
    };
    Ok(DirectPrintResponse {
        mode: mode.into(),
        printer_id: Some(printer.id),
        printer_name: printer.name.clone(),
        message: format!(
            "Pase N° {} enviado a {} ({} copias).",
            ticket.pass.folio, printer.name, ticket.copies
        ),
        ticket,
    })
}
