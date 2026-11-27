pub mod auth;
pub mod balances;
pub mod expenses;
pub mod groups;

use sqlx::PgExecutor;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::GroupRole,
};

/// Returns the caller's role in the group. Responds 404 (not 403) for
/// non-members so they can't probe which groups exist.
pub async fn require_member<'e>(
    db: impl PgExecutor<'e>,
    group_id: Uuid,
    user_id: Uuid,
) -> AppResult<GroupRole> {
    sqlx::query_scalar("SELECT role FROM group_members WHERE group_id = $1 AND user_id = $2")
        .bind(group_id)
        .bind(user_id)
        .fetch_optional(db)
        .await?
        .ok_or(AppError::NotFound)
}

pub async fn require_admin<'e>(
    db: impl PgExecutor<'e>,
    group_id: Uuid,
    user_id: Uuid,
) -> AppResult<()> {
    match require_member(db, group_id, user_id).await? {
        GroupRole::Admin => Ok(()),
        GroupRole::Member => Err(AppError::Forbidden("only a group admin can do this".into())),
    }
}
