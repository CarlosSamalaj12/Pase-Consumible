use axum::extract::State;
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::services::settings_service::{
    self, DatabaseCheck, DatabasePathInput, DatabaseSwitchResponse, FolioInput, PublicBranding,
    SettingsView, UpdateSettingsInput, UploadLogoInput,
};
use crate::state::AppState;

pub async fn branding(State(state): State<AppState>) -> Json<PublicBranding> {
    Json(settings_service::branding(&state))
}

pub async fn get_logo(State(state): State<AppState>) -> Result<Response, ApiError> {
    let (bytes, content_type) = settings_service::read_logo(&state)?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        bytes,
    )
        .into_response())
}

pub async fn view(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<SettingsView>, ApiError> {
    state.require(&user, "settings.view")?;
    Ok(Json(settings_service::view(&state)?))
}

pub async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<UpdateSettingsInput>,
) -> Result<Json<SettingsView>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(settings_service::update(&state, input)?))
}

pub async fn upload_logo(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<UploadLogoInput>,
) -> Result<Json<SettingsView>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(settings_service::upload_logo(&state, input)?))
}

pub async fn delete_logo(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<SettingsView>, ApiError> {
    state.require(&user, "settings.manage")?;
    Ok(Json(settings_service::delete_logo(&state)?))
}

pub async fn check_database(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<DatabasePathInput>,
) -> Result<Json<DatabaseCheck>, ApiError> {
    state.require(&user, "database.manage")?;
    Ok(Json(settings_service::check_database(&state, input)?))
}

pub async fn switch_database(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<DatabasePathInput>,
) -> Result<Json<DatabaseSwitchResponse>, ApiError> {
    state.require(&user, "database.manage")?;
    Ok(Json(settings_service::switch_database(&state, input)?))
}

pub async fn set_folio(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<FolioInput>,
) -> Result<Json<Value>, ApiError> {
    state.require(&user, "settings.manage")?;
    let next_folio = settings_service::set_folio(&state, input)?;
    Ok(Json(json!({
        "message": "Correlativo actualizado.",
        "next_folio": next_folio
    })))
}
