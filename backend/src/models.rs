use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Group {
    pub id: Uuid,
    pub name: String,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "group_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum GroupRole {
    Admin,
    Member,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Member {
    pub user_id: Uuid,
    pub role: GroupRole,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct GroupDetail {
    #[serde(flatten)]
    pub group: Group,
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "expense_kind", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ExpenseKind {
    Expense,
    Settlement,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Expense {
    pub id: Uuid,
    pub group_id: Uuid,
    pub kind: ExpenseKind,
    pub payer_id: Uuid,
    pub created_by: Uuid,
    pub amount_cents: i64,
    pub currency: String,
    pub description: String,
    pub occurred_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Split {
    pub debtor_id: Uuid,
    pub share_cents: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ExpenseWithSplits {
    #[serde(flatten)]
    pub expense: Expense,
    pub splits: Vec<Split>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ExpenseInput {
    #[serde(default = "default_kind")]
    pub kind: ExpenseKind,
    pub payer_id: Uuid,
    pub amount_cents: i64,
    #[serde(default = "default_currency")]
    pub currency: String,
    pub description: String,
    /// Defaults to now.
    pub occurred_at: Option<DateTime<Utc>>,
    pub splits: Vec<Split>,
}

fn default_kind() -> ExpenseKind {
    ExpenseKind::Expense
}
fn default_currency() -> String {
    "USD".into()
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ExpensePage {
    pub items: Vec<ExpenseWithSplits>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Balance {
    pub user_id: Uuid,
    pub currency: String,
    /// Positive: the group owes this user. Negative: this user owes the group.
    pub net_cents: i64,
}
