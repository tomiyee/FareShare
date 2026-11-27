use axum::{
    Json,
    extract::{Path, State},
};
use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::require_member;
use crate::{AppState, auth::AuthUser, error::AppResult, models::Balance};

/// Net per (user, currency): paid minus owed. Settlements need no special case.
const BALANCES_SQL: &str = "
    SELECT user_id, currency, SUM(amt)::BIGINT AS net_cents FROM (
        SELECT payer_id AS user_id, currency, amount_cents AS amt
        FROM expenses WHERE group_id = $1
        UNION ALL
        SELECT s.debtor_id, e.currency, -s.share_cents
        FROM splits s JOIN expenses e ON e.id = s.expense_id
        WHERE e.group_id = $1
    ) t
    GROUP BY user_id, currency
    HAVING SUM(amt) <> 0
    ORDER BY currency, user_id";

pub async fn group_balances<'e>(
    db: impl PgExecutor<'e>,
    group_id: Uuid,
) -> AppResult<Vec<Balance>> {
    Ok(sqlx::query_as(BALANCES_SQL)
        .bind(group_id)
        .fetch_all(db)
        .await?)
}

pub async fn member_has_balance(
    conn: &mut PgConnection,
    group_id: Uuid,
    user_id: Uuid,
) -> AppResult<bool> {
    Ok(group_balances(&mut *conn, group_id)
        .await?
        .iter()
        .any(|b| b.user_id == user_id))
}

/// Non-zero net balances per member and currency. Members not listed are settled up.
#[utoipa::path(get, path = "/v1/groups/{group_id}/balances", tag = "balances",
    security(("bearer" = [])), params(("group_id" = Uuid, Path)),
    responses((status = 200, body = [Balance]), (status = 404, body = crate::error::ErrorBody)))]
pub async fn get_balances(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
) -> AppResult<Json<Vec<Balance>>> {
    require_member(&state.db, group_id, uid).await?;
    Ok(Json(group_balances(&state.db, group_id).await?))
}
