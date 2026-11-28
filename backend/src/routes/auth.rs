use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    AppState,
    auth::{AuthUser, issue_token},
    error::{AppError, AppResult},
    models::User,
};

#[derive(Deserialize, ToSchema)]
pub struct GoogleLogin {
    pub id_token: String,
}

#[derive(Deserialize, ToSchema)]
pub struct DevLogin {
    pub email: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

async fn upsert_user(
    state: &AppState,
    google_sub: &str,
    email: &str,
    name: &str,
    avatar_url: Option<&str>,
) -> AppResult<AuthResponse> {
    if state.config.restrict_access {
        crate::access::check_email(&state.db, email).await?;
    }
    let user: User = sqlx::query_as(
        "INSERT INTO users (google_sub, email, name, avatar_url) VALUES ($1, $2, $3, $4)
         ON CONFLICT (google_sub) DO UPDATE
           SET email = EXCLUDED.email, name = EXCLUDED.name, avatar_url = EXCLUDED.avatar_url
         RETURNING id, email, name, avatar_url, created_at",
    )
    .bind(google_sub)
    .bind(email)
    .bind(name)
    .bind(avatar_url)
    .fetch_one(&state.db)
    .await?;
    let token = issue_token(
        &state.config.jwt_secret,
        user.id,
        state.config.token_ttl_days,
    )?;
    Ok(AuthResponse { token, user })
}

/// Exchange a Google ID token for a FareShare session token.
#[utoipa::path(post, path = "/v1/auth/google", tag = "auth", request_body = GoogleLogin,
    responses((status = 200, body = AuthResponse), (status = 401, body = crate::error::ErrorBody)))]
pub async fn google_login(
    State(state): State<AppState>,
    Json(body): Json<GoogleLogin>,
) -> AppResult<Json<AuthResponse>> {
    let c = state.google.verify(&body.id_token).await?;
    let name = c.name.as_deref().unwrap_or(&c.email).to_string();
    Ok(Json(
        upsert_user(&state, &c.sub, &c.email, &name, c.picture.as_deref()).await?,
    ))
}

/// Local-development login without Google. Only enabled when `DEV_AUTH=true`.
#[utoipa::path(post, path = "/v1/auth/dev", tag = "auth", request_body = DevLogin,
    responses((status = 200, body = AuthResponse), (status = 404, description = "Dev auth disabled")))]
pub async fn dev_login(
    State(state): State<AppState>,
    Json(body): Json<DevLogin>,
) -> AppResult<Json<AuthResponse>> {
    if !state.config.dev_auth {
        return Err(AppError::NotFound);
    }
    let email = body.email.trim().to_lowercase();
    if email.is_empty() || body.name.trim().is_empty() {
        return Err(AppError::BadRequest("email and name are required".into()));
    }
    let sub = format!("dev:{email}");
    Ok(Json(
        upsert_user(&state, &sub, &email, body.name.trim(), None).await?,
    ))
}

/// The current user.
#[utoipa::path(get, path = "/v1/me", tag = "auth", security(("bearer" = [])),
    responses((status = 200, body = User), (status = 401, body = crate::error::ErrorBody)))]
pub async fn me(State(state): State<AppState>, AuthUser(uid): AuthUser) -> AppResult<Json<User>> {
    let user =
        sqlx::query_as("SELECT id, email, name, avatar_url, created_at FROM users WHERE id = $1")
            .bind(uid)
            .fetch_optional(&state.db)
            .await?
            .ok_or(AppError::Unauthorized)?;
    Ok(Json(user))
}

/// Delete the caller's account. 409 `in_groups` while they still belong to any
/// group (leave or delete those first). If old expenses in groups they left still
/// reference them, the account is anonymized instead of removed, so that history
/// stays consistent. Signing in with Google again creates a fresh account.
#[utoipa::path(delete, path = "/v1/me", tag = "auth", security(("bearer" = [])),
    responses((status = 204), (status = 401, body = crate::error::ErrorBody),
        (status = 409, body = crate::error::ErrorBody)))]
pub async fn delete_me(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
) -> AppResult<axum::http::StatusCode> {
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id = $1 FOR UPDATE")
        .bind(uid)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::Unauthorized)?;
    let in_groups: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM group_members WHERE user_id = $1)")
            .bind(uid)
            .fetch_one(&mut *tx)
            .await?;
    if in_groups {
        return Err(AppError::Conflict(
            "in_groups",
            "leave or delete all your groups first".into(),
        ));
    }
    let referenced: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM groups WHERE created_by = $1)
             OR EXISTS (SELECT 1 FROM expenses WHERE payer_id = $1 OR created_by = $1)
             OR EXISTS (SELECT 1 FROM splits WHERE debtor_id = $1)",
    )
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    if referenced {
        sqlx::query(
            "UPDATE users SET google_sub = 'deleted:' || id, email = 'deleted+' || id || '@invalid',
                 name = 'Deleted user', avatar_url = NULL WHERE id = $1",
        )
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(uid)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}
