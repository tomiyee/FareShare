//! Session tokens (HS256 JWTs we issue) and Google ID-token verification.

use std::time::{Duration, Instant};

use axum::{extract::FromRequestParts, http::header::AUTHORIZATION, http::request::Parts};
use chrono::Utc;
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, decode_header, encode,
    jwk::JwkSet,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    AppState,
    error::{AppError, AppResult},
};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    iat: i64,
    exp: i64,
}

pub fn issue_token(secret: &str, user_id: Uuid, ttl_days: i64) -> AppResult<String> {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id,
        iat: now,
        exp: now + ttl_days * 86_400,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("token encode: {e}")))
}

/// Extractor: the authenticated caller's user ID. Rejects with 401, or 403
/// when access is restricted and the account isn't on the access list.
pub struct AuthUser(pub Uuid);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> AppResult<Self> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|_| AppError::Unauthorized)?;
        // A session is only as good as its account: deleted accounts (removed or
        // anonymized by DELETE /v1/me) are rejected even with an unexpired token.
        let email: String = sqlx::query_scalar(
            "SELECT email FROM users WHERE id = $1 AND google_sub NOT LIKE 'deleted:%'",
        )
        .bind(data.claims.sub)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::Unauthorized)?;
        if state.config.restrict_access {
            crate::access::check_email(&state.db, &email).await?;
        }
        Ok(AuthUser(data.claims.sub))
    }
}

#[derive(Debug, Deserialize)]
pub struct GoogleClaims {
    pub sub: String,
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    pub name: Option<String>,
    pub picture: Option<String>,
}

const GOOGLE_CERTS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
const KEY_CACHE_TTL: Duration = Duration::from_secs(3600);

/// Verifies Google ID tokens against Google's published signing keys (cached for an hour).
pub struct GoogleVerifier {
    http: reqwest::Client,
    client_ids: Vec<String>,
    keys: RwLock<Option<(Instant, JwkSet)>>,
}

impl GoogleVerifier {
    pub fn new(client_ids: Vec<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            client_ids,
            keys: RwLock::new(None),
        }
    }

    pub async fn verify(&self, id_token: &str) -> AppResult<GoogleClaims> {
        if self.client_ids.is_empty() {
            return Err(AppError::Internal(
                "GOOGLE_CLIENT_IDS is not configured".into(),
            ));
        }
        let kid = decode_header(id_token)
            .map_err(|_| AppError::Unauthorized)?
            .kid
            .ok_or(AppError::Unauthorized)?;
        let jwk = self.key(&kid).await?;
        let key = DecodingKey::from_jwk(&jwk).map_err(|_| AppError::Unauthorized)?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&self.client_ids);
        validation.set_issuer(&["accounts.google.com", "https://accounts.google.com"]);
        let claims = decode::<GoogleClaims>(id_token, &key, &validation)
            .map_err(|_| AppError::Unauthorized)?
            .claims;
        if !claims.email_verified {
            return Err(AppError::Unauthorized);
        }
        Ok(claims)
    }

    async fn key(&self, kid: &str) -> AppResult<jsonwebtoken::jwk::Jwk> {
        if let Some((fetched, set)) = &*self.keys.read().await
            && fetched.elapsed() < KEY_CACHE_TTL
            && let Some(k) = set.find(kid)
        {
            return Ok(k.clone());
        }
        // Cache miss, stale, or rotated key: refetch.
        let set: JwkSet = self
            .http
            .get(GOOGLE_CERTS_URL)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| AppError::Internal(format!("fetch google certs: {e}")))?
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("parse google certs: {e}")))?;
        let found = set.find(kid).cloned();
        *self.keys.write().await = Some((Instant::now(), set));
        found.ok_or(AppError::Unauthorized)
    }
}
