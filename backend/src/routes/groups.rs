use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{balances::member_has_balance, require_admin, require_member};
use crate::{
    AppState,
    auth::AuthUser,
    error::{AppError, AppResult},
    models::{Group, GroupDetail, GroupRole, Member},
};

#[derive(Deserialize, ToSchema)]
pub struct CreateGroup {
    pub name: String,
}

#[derive(Deserialize, ToSchema)]
pub struct SetRole {
    pub role: GroupRole,
}

#[derive(Deserialize, ToSchema)]
pub struct AddMember {
    /// Email of an existing FareShare user (they must have signed in once).
    pub email: String,
}

/// Groups the caller belongs to.
#[utoipa::path(get, path = "/v1/groups", tag = "groups", security(("bearer" = [])),
    responses((status = 200, body = [Group])))]
pub async fn list_groups(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
) -> AppResult<Json<Vec<Group>>> {
    let groups = sqlx::query_as(
        "SELECT g.id, g.name, g.created_by, g.created_at
         FROM groups g JOIN group_members m ON m.group_id = g.id
         WHERE m.user_id = $1 ORDER BY g.created_at DESC",
    )
    .bind(uid)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(groups))
}

/// Create a group; the creator becomes its first member.
#[utoipa::path(post, path = "/v1/groups", tag = "groups", security(("bearer" = [])),
    request_body = CreateGroup, responses((status = 201, body = GroupDetail)))]
pub async fn create_group(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Json(body): Json<CreateGroup>,
) -> AppResult<(StatusCode, Json<GroupDetail>)> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::invalid("invalid_name", "name must not be empty"));
    }
    let mut tx = state.db.begin().await?;
    let group: Group = sqlx::query_as(
        "INSERT INTO groups (name, created_by) VALUES ($1, $2)
         RETURNING id, name, created_by, created_at",
    )
    .bind(name)
    .bind(uid)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO group_members (group_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(group.id)
        .bind(uid)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(load_detail(&state, group.id).await?),
    ))
}

/// A group and its members.
#[utoipa::path(get, path = "/v1/groups/{group_id}", tag = "groups", security(("bearer" = [])),
    params(("group_id" = Uuid, Path)),
    responses((status = 200, body = GroupDetail), (status = 404, body = crate::error::ErrorBody)))]
pub async fn get_group(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
) -> AppResult<Json<GroupDetail>> {
    require_member(&state.db, group_id, uid).await?;
    Ok(Json(load_detail(&state, group_id).await?))
}

/// Add an existing user to the group by email.
#[utoipa::path(post, path = "/v1/groups/{group_id}/members", tag = "groups",
    security(("bearer" = [])), params(("group_id" = Uuid, Path)), request_body = AddMember,
    responses((status = 200, body = GroupDetail), (status = 404, body = crate::error::ErrorBody)))]
pub async fn add_member(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
    Json(body): Json<AddMember>,
) -> AppResult<Json<GroupDetail>> {
    require_member(&state.db, group_id, uid).await?;
    let new_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM users WHERE lower(email) = lower($1) ORDER BY created_at LIMIT 1",
    )
    .bind(body.email.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::invalid("user_not_found", "no user with that email has signed up"))?;
    sqlx::query(
        "INSERT INTO group_members (group_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(group_id)
    .bind(new_id)
    .execute(&state.db)
    .await?;
    Ok(Json(load_detail(&state, group_id).await?))
}

/// Remove a member (admins), or leave the group (anyone removing themselves).
/// 409 if the member has a non-zero balance, or is the last admin of a group with other members.
#[utoipa::path(delete, path = "/v1/groups/{group_id}/members/{user_id}", tag = "groups",
    security(("bearer" = [])), params(("group_id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = crate::error::ErrorBody),
        (status = 404, body = crate::error::ErrorBody), (status = 409, body = crate::error::ErrorBody)))]
pub async fn remove_member(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path((group_id, user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    // Lock the group so no expense or role change lands between the checks and the delete.
    lock_group(&mut tx, group_id).await?;
    if user_id == uid {
        require_member(&mut *tx, group_id, uid).await?;
    } else {
        require_admin(&mut *tx, group_id, uid).await?;
    }
    let target_role = require_member(&mut *tx, group_id, user_id).await?;
    if member_has_balance(&mut tx, group_id, user_id).await? {
        return Err(AppError::Conflict(
            "outstanding_balance",
            "member must settle up before leaving".into(),
        ));
    }
    if target_role == GroupRole::Admin {
        ensure_not_last_admin(&mut tx, group_id, user_id, true).await?;
    }
    sqlx::query("DELETE FROM group_members WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Delete a group with all its expenses and memberships. Admins only.
#[utoipa::path(delete, path = "/v1/groups/{group_id}", tag = "groups",
    security(("bearer" = [])), params(("group_id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = crate::error::ErrorBody),
        (status = 404, body = crate::error::ErrorBody)))]
pub async fn delete_group(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    lock_group(&mut tx, group_id).await?;
    require_admin(&mut *tx, group_id, uid).await?;
    // Splits cascade from expenses; memberships cascade from the group.
    sqlx::query("DELETE FROM expenses WHERE group_id = $1")
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM groups WHERE id = $1")
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Promote or demote a member. Admins only.
#[utoipa::path(patch, path = "/v1/groups/{group_id}/members/{user_id}", tag = "groups",
    security(("bearer" = [])), params(("group_id" = Uuid, Path), ("user_id" = Uuid, Path)),
    request_body = SetRole,
    responses((status = 200, body = GroupDetail), (status = 403, body = crate::error::ErrorBody),
        (status = 404, body = crate::error::ErrorBody), (status = 409, body = crate::error::ErrorBody)))]
pub async fn set_role(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path((group_id, user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<SetRole>,
) -> AppResult<Json<GroupDetail>> {
    let mut tx = state.db.begin().await?;
    lock_group(&mut tx, group_id).await?;
    require_admin(&mut *tx, group_id, uid).await?;
    let current = require_member(&mut *tx, group_id, user_id).await?;
    if current == GroupRole::Admin && body.role == GroupRole::Member {
        ensure_not_last_admin(&mut tx, group_id, user_id, false).await?;
    }
    sqlx::query("UPDATE group_members SET role = $3 WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .bind(body.role)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(load_detail(&state, group_id).await?))
}

async fn lock_group(conn: &mut sqlx::PgConnection, group_id: Uuid) -> AppResult<()> {
    sqlx::query("SELECT id FROM groups WHERE id = $1 FOR UPDATE")
        .bind(group_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(())
}

/// A group with members must keep at least one admin. The last member may
/// leave (`leaving`), which leaves an empty group behind.
async fn ensure_not_last_admin(
    conn: &mut sqlx::PgConnection,
    group_id: Uuid,
    user_id: Uuid,
    leaving: bool,
) -> AppResult<()> {
    let (other_admins, other_members): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE role = 'admin'), count(*)
         FROM group_members WHERE group_id = $1 AND user_id <> $2",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    if other_admins == 0 && (other_members > 0 || !leaving) {
        return Err(AppError::Conflict(
            "last_admin",
            "promote another member to admin first".into(),
        ));
    }
    Ok(())
}

async fn load_detail(state: &AppState, group_id: Uuid) -> AppResult<GroupDetail> {
    let group: Group =
        sqlx::query_as("SELECT id, name, created_by, created_at FROM groups WHERE id = $1")
            .bind(group_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or(AppError::NotFound)?;
    let members: Vec<Member> = sqlx::query_as(
        "SELECT u.id AS user_id, m.role, u.email, u.name, u.avatar_url, m.joined_at
         FROM group_members m JOIN users u ON u.id = m.user_id
         WHERE m.group_id = $1 ORDER BY m.joined_at, u.name",
    )
    .bind(group_id)
    .fetch_all(&state.db)
    .await?;
    Ok(GroupDetail { group, members })
}
