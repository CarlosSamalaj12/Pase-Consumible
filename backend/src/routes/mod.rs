use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::handlers;
use crate::state::AppState;

fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/me", get(handlers::auth::me))
        .route("/auth/logout", post(handlers::auth::logout))
        .route("/auth/password", put(handlers::auth::change_password))
}

fn pass_routes() -> Router<AppState> {
    Router::new()
        .route("/passes", get(handlers::passes::list).post(handlers::passes::create))
        .route(
            "/passes/:id",
            get(handlers::passes::detail).patch(handlers::passes::update),
        )
        .route("/passes/:id/cancel", post(handlers::passes::cancel))
        .route("/passes/:id/cashier", patch(handlers::passes::liquidate))
        .route("/passes/:id/status", patch(handlers::passes::set_status))
        .route("/passes/:id/verify", patch(handlers::passes::verify))
        .route("/passes/:id/print", post(handlers::passes::print))
        .route("/passes/:id/print-direct", post(handlers::passes::print_direct))
}

fn catalog_routes() -> Router<AppState> {
    Router::new()
        .route("/catalogs", get(handlers::catalogs::bundle))
        .route("/catalogs/services", post(handlers::catalogs::create_service))
        .route(
            "/catalogs/services/:id",
            put(handlers::catalogs::update_service).delete(handlers::catalogs::delete_service),
        )
        .route("/catalogs/areas", post(handlers::catalogs::create_area))
        .route(
            "/catalogs/areas/:id",
            put(handlers::catalogs::update_area).delete(handlers::catalogs::delete_area),
        )
        .route(
            "/catalogs/payment-methods",
            post(handlers::catalogs::create_payment),
        )
        .route(
            "/catalogs/payment-methods/:id",
            put(handlers::catalogs::update_payment).delete(handlers::catalogs::delete_payment),
        )
}

fn report_routes() -> Router<AppState> {
    Router::new()
        .route("/reports", get(handlers::reports::query))
        .route("/reports/sellers", get(handlers::reports::sellers))
}

fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/public/branding", get(handlers::settings::branding))
        .route("/public/logo", get(handlers::settings::get_logo))
}

fn dashboard_routes() -> Router<AppState> {
    Router::new().route("/dashboard/today", get(handlers::dashboard::today))
}

fn settings_routes() -> Router<AppState> {
    Router::new()
        .route("/settings", get(handlers::settings::view))
        .route("/settings", patch(handlers::settings::update))
        .route(
            "/settings/logo",
            post(handlers::settings::upload_logo).delete(handlers::settings::delete_logo),
        )
        .route("/settings/database/check", post(handlers::settings::check_database))
        .route("/settings/database", post(handlers::settings::switch_database))
        .route("/settings/folio", put(handlers::settings::set_folio))
}

fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/users", get(handlers::users::list).post(handlers::users::create))
        .route(
            "/users/:id",
            put(handlers::users::update).delete(handlers::users::delete),
        )
        .route("/users/:id/password", put(handlers::users::reset_password))
}

fn terminal_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/terminals",
            get(handlers::terminals::list),
        )
        .route("/terminals/register", post(handlers::terminals::register))
        .route("/terminals/:id", put(handlers::terminals::update))
        .route("/terminals/:id/approve", post(handlers::terminals::approve))
        .route("/terminals/:id/block", post(handlers::terminals::block))
}

fn permission_routes() -> Router<AppState> {
    Router::new()
        .route("/permissions", get(handlers::permissions::matrix))
        .route("/permissions", put(handlers::permissions::update))
}

fn printer_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/printers",
            get(handlers::printers::list_printers).post(handlers::printers::create_printer),
        )
        .route("/printers/local-devices", get(handlers::printers::local_devices))
        .route(
            "/printers/:id",
            put(handlers::printers::update_printer).delete(handlers::printers::delete_printer),
        )
        .route("/printers/:id/test", post(handlers::printers::test_printer))
        .route(
            "/print-agents",
            get(handlers::printers::list_agents).post(handlers::printers::create_agent),
        )
        .route(
            "/print-agents/:id",
            axum::routing::delete(handlers::printers::delete_agent),
        )
        .route(
            "/print-agents/:id/rotate-token",
            post(handlers::printers::rotate_agent_token),
        )
}

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(handlers::health::health))
        .merge(public_routes())
        .merge(auth_routes())
        .merge(dashboard_routes())
        .merge(pass_routes())
        .merge(catalog_routes())
        .merge(report_routes())
        .merge(settings_routes())
        .merge(printer_routes())
        .merge(user_routes())
        .merge(permission_routes())
        .merge(terminal_routes())
}
