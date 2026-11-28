//! Access list (`allowed_emails`), enforced when `RESTRICT_ACCESS=true`.

use sqlx::PgPool;

use crate::error::{AppError, AppResult};

/// Matches an exact email or its whole domain ('@example.com').
const MATCH: &str = "a.email = lower(e) OR a.email = '@' || split_part(lower(e), '@', 2)";

fn denied() -> AppError {
    AppError::Forbidden("this account is not on the access list".into())
}

/// Checked at sign-in (before a user row is created) and on every authenticated
/// request, so removing an entry revokes existing sessions immediately.
pub async fn check_email(db: &PgPool, email: &str) -> AppResult<()> {
    let ok: bool = sqlx::query_scalar(&format!(
        "SELECT EXISTS (SELECT 1 FROM allowed_emails a, (SELECT $1::text AS e) x WHERE {MATCH})"
    ))
    .bind(email)
    .fetch_one(db)
    .await?;
    if ok { Ok(()) } else { Err(denied()) }
}
