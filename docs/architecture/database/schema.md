# Postgres Schema

**Source of truth:** `backend/migrations/`. This page explains the schema; the SQL defines it. If the two disagree, the SQL wins, so fix this page.

- **Engine:** Postgres 17. That's the version in docker-compose; Neon in production is planned.
- **Migrations:** applied by `sqlx::migrate!` on server startup. See the [local dev runbook](../../runbooks/local-development.md) for how to add one.

## Entity relationships
```
users 1──* group_members *──1 groups
users 1──* expenses (payer_id, created_by)
groups 1──* expenses
expenses 1──* splits *──1 users (debtor_id)
groups *──1 users (created_by)
```

## Tables

### `users`
| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | `gen_random_uuid()` |
| `google_sub` | TEXT UNIQUE NOT NULL | Stable Google account ID. This is the identity key. |
| `email` | TEXT NOT NULL | Display and contact only. Emails can change, so never key on this. |
| `name` | TEXT NOT NULL | |
| `avatar_url` | TEXT | URL to the image in object storage. The image itself isn't stored here. |
| `created_at` | TIMESTAMPTZ | `now()` |

### `groups`
| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | |
| `name` | TEXT NOT NULL | |
| `created_by` | UUID → users | RESTRICT |
| `created_at` | TIMESTAMPTZ | |

### `group_members`
| Column | Type | Notes |
|---|---|---|
| `group_id` | UUID → groups | CASCADE: deleting a group removes its memberships |
| `user_id` | UUID → users | RESTRICT |
| `role` | `group_role` | `'admin'` or `'member'` (default). The group's creator starts as admin. Added in `20261127000000_group_roles.sql`. |
| `joined_at` | TIMESTAMPTZ | |

- **Primary key:** `(group_id, user_id)`.
- **Index:** `group_members_user_id_idx` on `user_id`, for "my groups" queries.

### `expenses`
| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | |
| `group_id` | UUID → groups | RESTRICT: a group that has expenses can't be deleted |
| `kind` | `expense_kind` | `'expense'` (default) or `'settlement'` |
| `payer_id` | UUID → users | Who paid |
| `created_by` | UUID → users | Who recorded it. This may differ from the payer. |
| `amount_cents` | BIGINT | `CHECK > 0` |
| `currency` | CHAR(3) | ISO 4217, default `'USD'` |
| `description` | TEXT NOT NULL | |
| `occurred_at` | TIMESTAMPTZ | When the expense happened; the user can edit it |
| `created_at` | TIMESTAMPTZ | When it was recorded |

Indexes:
- `(group_id, occurred_at DESC)`, for the group feed.
- `payer_id`.

### `splits`
| Column | Type | Notes |
|---|---|---|
| `expense_id` | UUID → expenses | CASCADE |
| `debtor_id` | UUID → users | RESTRICT |
| `share_cents` | BIGINT | `CHECK >= 0` |

- **Primary key:** `(expense_id, debtor_id)`, so a debtor can appear only once per expense.
- **Index:** `debtor_id`.
- **The payer's own share is stored as a split row too**, which keeps the balance math uniform.

### `allowed_emails`
The access list, added in `20261128000000_allowed_emails.sql`. It's enforced only when `RESTRICT_ACCESS=true`. Manage it with `scripts/access.sh`.

| Column | Type | Notes |
|---|---|---|
| `email` | TEXT PK | A lowercase email like `alice@gmail.com`, or a whole domain like `@example.com` |
| `note` | TEXT | Optional, e.g. "Tommy's phone" |
| `added_at` | TIMESTAMPTZ | |

- **At sign-in:** an email that isn't listed gets a 403, and no `users` row is created for it.
- **On every request:** the caller's email is checked again, so removing an entry revokes that account's existing sessions on its next request.

## Invariants
| Invariant | Enforced by |
|---|---|
| Amounts are positive; shares are non-negative | DB `CHECK` |
| One split per debtor per expense | DB primary key |
| Users and groups with financial history can't be deleted | DB `ON DELETE RESTRICT` |
| `SUM(share_cents) = amount_cents` | **The app**, in the same transaction that writes the expense |
| The payer and all debtors are group members | **The app**, in the same transaction |
| A group with members always has at least one admin | **The app**, with the group row locked |

The app-enforced rules could later become a deferred constraint trigger if bugs slip through.

## Computing balances
For each member of a group, net balance = (total they paid) − (total of their shares):

```sql
SELECT u.user_id,
       COALESCE(p.paid, 0) - COALESCE(o.owed, 0) AS net_cents
FROM group_members u
LEFT JOIN (SELECT payer_id, SUM(amount_cents) AS paid
           FROM expenses WHERE group_id = $1 GROUP BY payer_id) p
       ON p.payer_id = u.user_id
LEFT JOIN (SELECT s.debtor_id, SUM(s.share_cents) AS owed
           FROM splits s JOIN expenses e ON e.id = s.expense_id
           WHERE e.group_id = $1 GROUP BY s.debtor_id) o
       ON o.debtor_id = u.user_id
WHERE u.group_id = $1;
```
Settlements need no special handling: the payer's paid total goes up, and the recipient's owed total goes up by the same amount.

The net balances across a group always sum to zero, which makes a useful test assertion.

## Sizing
About 1 KB per expense, including splits and indexes. Neon's 0.5 GB free tier holds roughly 400k expenses; see [ADR 0002](../decisions/0002-free-tier-hosting.md).
