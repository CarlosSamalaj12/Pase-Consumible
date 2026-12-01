use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::error::ApiError;
use crate::models::auth::AuthUser;
use crate::repositories::user_repo;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub username: String,
    pub role: String,
    pub exp: usize,
}

pub fn issue_token(
    secret: &str,
    user_id: i64,
    username: &str,
    role: &str,
) -> Result<String, ApiError> {
    let exp = (Utc::now() + Duration::hours(24)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        role: role.to_string(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|err| ApiError::internal(format!("No se pudo crear la sesion: {err}")))
}

pub fn verify_token(secret: &str, token: &str) -> Result<Claims, ApiError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| ApiError::unauthorized("Sesion invalida o expirada. Inicie sesion de nuevo."))
}

#[async_trait::async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("Debe iniciar sesion."))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| ApiError::unauthorized("El token de sesion no es valido."))?;
        let claims = verify_token(&state.jwt_secret, token)?;
        let conn = state.db.get()?;
        let user = user_repo::find_user_by_id(&conn, claims.sub)?.ok_or_else(|| {
            ApiError::unauthorized("La sesion ya no es valida. Inicie sesion de nuevo.")
        })?;
        if !user.active {
            return Err(ApiError::unauthorized(
                "El usuario fue desactivado. Contacte al administrador.",
            ));
        }
        Ok(AuthUser {
            id: user.id,
            username: user.username,
            full_name: user.full_name,
            role: user.role,
        })
    }
}
