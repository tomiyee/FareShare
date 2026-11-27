-- Initial schema: users, groups, expenses, and splits.
-- Money is stored as integer cents (BIGINT) to avoid floating-point error.
-- Invariant (enforced in application code, inside the same DB transaction):
--   for every expense, SUM(splits.share_cents) = expenses.amount_cents
--   and payer and all debtors are members of the expense's group.

CREATE TABLE users (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    google_sub  TEXT UNIQUE NOT NULL,  -- stable Google account ID; never key on email
    email       TEXT NOT NULL,
    name        TEXT NOT NULL,
    avatar_url  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE groups (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    created_by  UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE group_members (
    group_id   UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    joined_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (group_id, user_id)
);
CREATE INDEX group_members_user_id_idx ON group_members (user_id);

CREATE TYPE expense_kind AS ENUM ('expense', 'settlement');

CREATE TABLE expenses (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    group_id      UUID NOT NULL REFERENCES groups(id) ON DELETE RESTRICT,
    kind          expense_kind NOT NULL DEFAULT 'expense',
    payer_id      UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    created_by    UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    amount_cents  BIGINT NOT NULL CHECK (amount_cents > 0),
    currency      CHAR(3) NOT NULL DEFAULT 'USD',
    description   TEXT NOT NULL,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX expenses_group_id_idx ON expenses (group_id, occurred_at DESC);
CREATE INDEX expenses_payer_id_idx ON expenses (payer_id);

-- One row per person who owes a share of an expense, including the payer's own share.
CREATE TABLE splits (
    expense_id   UUID NOT NULL REFERENCES expenses(id) ON DELETE CASCADE,
    debtor_id    UUID NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    share_cents  BIGINT NOT NULL CHECK (share_cents >= 0),
    PRIMARY KEY (expense_id, debtor_id)
);
CREATE INDEX splits_debtor_id_idx ON splits (debtor_id);
