use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::PgConnection;
use utoipa::IntoParams;
use uuid::Uuid;

use super::require_member;
use crate::{
    AppState,
    auth::AuthUser,
    error::{AppError, AppResult},
    models::{
        Expense, ExpenseInput, ExpenseKind, ExpensePage, ExpenseWithSplits, GroupRole, Split,
    },
};

const EXPENSE_COLS: &str = "id, group_id, kind, payer_id, created_by, amount_cents, currency, \
                            description, occurred_at, created_at";

#[derive(Deserialize, IntoParams)]
pub struct ListParams {
    /// Page size, 1–200 (default 50).
    pub limit: Option<i64>,
    /// Opaque cursor from a previous page's `next_cursor`.
    pub cursor: Option<String>,
}

/// Validation that needs no database access.
fn validate(input: &ExpenseInput) -> AppResult<()> {
    if input.amount_cents <= 0 {
        return Err(AppError::invalid(
            "invalid_amount",
            "amount_cents must be > 0",
        ));
    }
    if input.description.trim().is_empty() {
        return Err(AppError::invalid(
            "invalid_description",
            "description must not be empty",
        ));
    }
    let c = &input.currency;
    if c.len() != 3 || !c.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::invalid(
            "invalid_currency",
            "currency must be a 3-letter ISO 4217 code",
        ));
    }
    if input.splits.is_empty() {
        return Err(AppError::invalid(
            "no_splits",
            "at least one split is required",
        ));
    }
    let mut seen = HashSet::new();
    let mut total: i64 = 0;
    for s in &input.splits {
        if s.share_cents < 0 {
            return Err(AppError::invalid(
                "invalid_share",
                "share_cents must be >= 0",
            ));
        }
        if !seen.insert(s.debtor_id) {
            return Err(AppError::invalid(
                "duplicate_debtor",
                "each debtor may appear only once",
            ));
        }
        total = total
            .checked_add(s.share_cents)
            .ok_or_else(|| AppError::invalid("invalid_share", "shares overflow"))?;
    }
    if total != input.amount_cents {
        return Err(AppError::invalid(
            "splits_do_not_sum",
            format!("splits total {total} but amount is {}", input.amount_cents),
        ));
    }
    if input.kind == ExpenseKind::Settlement
        && (input.splits.len() != 1 || input.splits[0].debtor_id == input.payer_id)
    {
        return Err(AppError::invalid(
            "invalid_settlement",
            "a settlement has exactly one split whose debtor is not the payer",
        ));
    }
    Ok(())
}

/// Payer and all debtors must be members of the group.
async fn check_participants(
    conn: &mut PgConnection,
    group_id: Uuid,
    input: &ExpenseInput,
) -> AppResult<()> {
    let mut ids: Vec<Uuid> = input.splits.iter().map(|s| s.debtor_id).collect();
    ids.push(input.payer_id);
    ids.sort();
    ids.dedup();
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM group_members WHERE group_id = $1 AND user_id = ANY($2)",
    )
    .bind(group_id)
    .bind(&ids)
    .fetch_one(&mut *conn)
    .await?;
    if n as usize != ids.len() {
        return Err(AppError::invalid(
            "non_member",
            "payer and all debtors must be members of the group",
        ));
    }
    Ok(())
}

async fn insert_splits(
    conn: &mut PgConnection,
    expense_id: Uuid,
    splits: &[Split],
) -> AppResult<()> {
    let debtors: Vec<Uuid> = splits.iter().map(|s| s.debtor_id).collect();
    let shares: Vec<i64> = splits.iter().map(|s| s.share_cents).collect();
    sqlx::query(
        "INSERT INTO splits (expense_id, debtor_id, share_cents)
         SELECT $1, d, s FROM UNNEST($2::uuid[], $3::bigint[]) AS t(d, s)",
    )
    .bind(expense_id)
    .bind(&debtors)
    .bind(&shares)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn load_splits(conn: &mut PgConnection, expense_id: Uuid) -> AppResult<Vec<Split>> {
    Ok(sqlx::query_as(
        "SELECT debtor_id, share_cents FROM splits WHERE expense_id = $1 ORDER BY debtor_id",
    )
    .bind(expense_id)
    .fetch_all(&mut *conn)
    .await?)
}

/// Loads an expense the caller may modify: its creator or a group admin.
/// 404 if the caller can't see it, 403 if they can see it but not change it.
async fn load_editable(conn: &mut PgConnection, expense_id: Uuid, uid: Uuid) -> AppResult<Expense> {
    let (expense, role) = load_visible(conn, expense_id, uid, true).await?;
    if expense.created_by != uid && role != GroupRole::Admin {
        return Err(AppError::Forbidden(
            "only the expense's creator or a group admin can change it".into(),
        ));
    }
    Ok(expense)
}

/// Loads an expense the caller can see (404 otherwise), optionally locking it.
async fn load_visible(
    conn: &mut PgConnection,
    expense_id: Uuid,
    uid: Uuid,
    for_update: bool,
) -> AppResult<(Expense, GroupRole)> {
    let sql = format!(
        "SELECT {EXPENSE_COLS} FROM expenses WHERE id = $1{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    let e: Expense = sqlx::query_as(&sql)
        .bind(expense_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(AppError::NotFound)?;
    let role = require_member(&mut *conn, e.group_id, uid).await?;
    Ok((e, role))
}

fn encode_cursor(e: &Expense) -> String {
    format!("{}_{}", e.occurred_at.timestamp_micros(), e.id)
}

fn decode_cursor(c: &str) -> AppResult<(DateTime<Utc>, Uuid)> {
    let bad = || AppError::BadRequest("invalid cursor".into());
    let (ts, id) = c.split_once('_').ok_or_else(bad)?;
    let ts = DateTime::from_timestamp_micros(ts.parse().map_err(|_| bad())?).ok_or_else(bad)?;
    Ok((ts, id.parse().map_err(|_| bad())?))
}

/// Paginated expenses for a group, newest first.
#[utoipa::path(get, path = "/v1/groups/{group_id}/expenses", tag = "expenses",
    security(("bearer" = [])), params(("group_id" = Uuid, Path), ListParams),
    responses((status = 200, body = ExpensePage), (status = 404, body = crate::error::ErrorBody)))]
pub async fn list_expenses(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
    Query(p): Query<ListParams>,
) -> AppResult<Json<ExpensePage>> {
    require_member(&state.db, group_id, uid).await?;
    let limit = p.limit.unwrap_or(50).clamp(1, 200);
    let cursor = p.cursor.as_deref().map(decode_cursor).transpose()?;
    let sql = format!(
        "SELECT {EXPENSE_COLS} FROM expenses
         WHERE group_id = $1 AND ($2::timestamptz IS NULL OR (occurred_at, id) < ($2, $3))
         ORDER BY occurred_at DESC, id DESC LIMIT $4"
    );
    let mut rows: Vec<Expense> = sqlx::query_as(&sql)
        .bind(group_id)
        .bind(cursor.map(|c| c.0))
        .bind(cursor.map(|c| c.1))
        .bind(limit + 1)
        .fetch_all(&state.db)
        .await?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.truncate(limit as usize);
        rows.last().map(encode_cursor)
    } else {
        None
    };

    #[derive(sqlx::FromRow)]
    struct SplitRow {
        expense_id: Uuid,
        debtor_id: Uuid,
        share_cents: i64,
    }
    let ids: Vec<Uuid> = rows.iter().map(|e| e.id).collect();
    let splits: Vec<SplitRow> = sqlx::query_as(
        "SELECT expense_id, debtor_id, share_cents FROM splits
         WHERE expense_id = ANY($1) ORDER BY debtor_id",
    )
    .bind(&ids)
    .fetch_all(&state.db)
    .await?;
    let items = rows
        .into_iter()
        .map(|expense| {
            let splits = splits
                .iter()
                .filter(|s| s.expense_id == expense.id)
                .map(|s| Split {
                    debtor_id: s.debtor_id,
                    share_cents: s.share_cents,
                })
                .collect();
            ExpenseWithSplits { expense, splits }
        })
        .collect();
    Ok(Json(ExpensePage { items, next_cursor }))
}

/// Create an expense or settlement with its splits (atomic).
#[utoipa::path(post, path = "/v1/groups/{group_id}/expenses", tag = "expenses",
    security(("bearer" = [])), params(("group_id" = Uuid, Path)), request_body = ExpenseInput,
    responses((status = 201, body = ExpenseWithSplits), (status = 404, body = crate::error::ErrorBody),
        (status = 422, body = crate::error::ErrorBody)))]
pub async fn create_expense(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(group_id): Path<Uuid>,
    Json(input): Json<ExpenseInput>,
) -> AppResult<(StatusCode, Json<ExpenseWithSplits>)> {
    let mut tx = state.db.begin().await?;
    require_member(&mut *tx, group_id, uid).await?;
    validate(&input)?;
    // FOR SHARE conflicts with member removal's FOR UPDATE, so nobody leaves mid-write.
    sqlx::query("SELECT id FROM groups WHERE id = $1 FOR SHARE")
        .bind(group_id)
        .execute(&mut *tx)
        .await?;
    check_participants(&mut tx, group_id, &input).await?;
    let sql = format!(
        "INSERT INTO expenses (group_id, kind, payer_id, created_by, amount_cents, currency,
                               description, occurred_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, COALESCE($8, now()))
         RETURNING {EXPENSE_COLS}"
    );
    let expense: Expense = sqlx::query_as(&sql)
        .bind(group_id)
        .bind(input.kind)
        .bind(input.payer_id)
        .bind(uid)
        .bind(input.amount_cents)
        .bind(&input.currency)
        .bind(input.description.trim())
        .bind(input.occurred_at)
        .fetch_one(&mut *tx)
        .await?;
    insert_splits(&mut tx, expense.id, &input.splits).await?;
    let splits = load_splits(&mut tx, expense.id).await?;
    tx.commit().await?;
    Ok((
        StatusCode::CREATED,
        Json(ExpenseWithSplits { expense, splits }),
    ))
}

/// One expense with its splits.
#[utoipa::path(get, path = "/v1/expenses/{expense_id}", tag = "expenses",
    security(("bearer" = [])), params(("expense_id" = Uuid, Path)),
    responses((status = 200, body = ExpenseWithSplits), (status = 404, body = crate::error::ErrorBody)))]
pub async fn get_expense(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(expense_id): Path<Uuid>,
) -> AppResult<Json<ExpenseWithSplits>> {
    let mut conn = state.db.acquire().await?;
    let (expense, _) = load_visible(&mut conn, expense_id, uid, false).await?;
    let splits = load_splits(&mut conn, expense_id).await?;
    Ok(Json(ExpenseWithSplits { expense, splits }))
}

/// Replace an expense and its splits (atomic). Creator or group admin only.
#[utoipa::path(put, path = "/v1/expenses/{expense_id}", tag = "expenses",
    security(("bearer" = [])), params(("expense_id" = Uuid, Path)), request_body = ExpenseInput,
    responses((status = 200, body = ExpenseWithSplits), (status = 403, body = crate::error::ErrorBody),
        (status = 404, body = crate::error::ErrorBody), (status = 422, body = crate::error::ErrorBody)))]
pub async fn update_expense(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(expense_id): Path<Uuid>,
    Json(input): Json<ExpenseInput>,
) -> AppResult<Json<ExpenseWithSplits>> {
    let mut tx = state.db.begin().await?;
    let existing = load_editable(&mut tx, expense_id, uid).await?;
    validate(&input)?;
    sqlx::query("SELECT id FROM groups WHERE id = $1 FOR SHARE")
        .bind(existing.group_id)
        .execute(&mut *tx)
        .await?;
    check_participants(&mut tx, existing.group_id, &input).await?;
    let sql = format!(
        "UPDATE expenses SET kind = $2, payer_id = $3, amount_cents = $4, currency = $5,
                description = $6, occurred_at = COALESCE($7, occurred_at)
         WHERE id = $1 RETURNING {EXPENSE_COLS}"
    );
    let expense: Expense = sqlx::query_as(&sql)
        .bind(expense_id)
        .bind(input.kind)
        .bind(input.payer_id)
        .bind(input.amount_cents)
        .bind(&input.currency)
        .bind(input.description.trim())
        .bind(input.occurred_at)
        .fetch_one(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM splits WHERE expense_id = $1")
        .bind(expense_id)
        .execute(&mut *tx)
        .await?;
    insert_splits(&mut tx, expense_id, &input.splits).await?;
    let splits = load_splits(&mut tx, expense_id).await?;
    tx.commit().await?;
    Ok(Json(ExpenseWithSplits { expense, splits }))
}

/// Delete an expense and its splits. Creator or group admin only.
#[utoipa::path(delete, path = "/v1/expenses/{expense_id}", tag = "expenses",
    security(("bearer" = [])), params(("expense_id" = Uuid, Path)),
    responses((status = 204), (status = 403, body = crate::error::ErrorBody),
        (status = 404, body = crate::error::ErrorBody)))]
pub async fn delete_expense(
    State(state): State<AppState>,
    AuthUser(uid): AuthUser,
    Path(expense_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    let mut tx = state.db.begin().await?;
    load_editable(&mut tx, expense_id, uid).await?;
    sqlx::query("DELETE FROM expenses WHERE id = $1")
        .bind(expense_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(amount: i64, shares: &[(Uuid, i64)]) -> ExpenseInput {
        ExpenseInput {
            kind: ExpenseKind::Expense,
            payer_id: shares[0].0,
            amount_cents: amount,
            currency: "USD".into(),
            description: "x".into(),
            occurred_at: None,
            splits: shares
                .iter()
                .map(|&(debtor_id, share_cents)| Split {
                    debtor_id,
                    share_cents,
                })
                .collect(),
        }
    }

    #[test]
    fn rejects_bad_sums_and_duplicates() {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        assert!(validate(&input(100, &[(a, 50), (b, 50)])).is_ok());
        assert!(validate(&input(100, &[(a, 50), (b, 49)])).is_err());
        assert!(validate(&input(100, &[(a, 50), (a, 50)])).is_err());
        assert!(validate(&input(0, &[(a, 0)])).is_err());
        assert!(validate(&input(100, &[(a, 101), (b, -1)])).is_err());
    }

    #[test]
    fn cursor_round_trips() {
        let e = Expense {
            id: Uuid::new_v4(),
            group_id: Uuid::new_v4(),
            kind: ExpenseKind::Expense,
            payer_id: Uuid::new_v4(),
            created_by: Uuid::new_v4(),
            amount_cents: 1,
            currency: "USD".into(),
            description: "x".into(),
            occurred_at: DateTime::from_timestamp_micros(1_700_000_000_123_456).unwrap(),
            created_at: Utc::now(),
        };
        assert_eq!(
            decode_cursor(&encode_cursor(&e)).unwrap(),
            (e.occurred_at, e.id)
        );
        assert!(decode_cursor("garbage").is_err());
    }
}
