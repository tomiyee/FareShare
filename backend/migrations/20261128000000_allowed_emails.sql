-- Access list. Enforced only when the server runs with RESTRICT_ACCESS=true:
-- then only these Google accounts can sign in or use the API. An empty table
-- means nobody gets in (fails closed).
-- Entries are lowercase emails ('alice@gmail.com') or whole domains ('@example.com').
CREATE TABLE allowed_emails (
    email     TEXT PRIMARY KEY CHECK (email = lower(email) AND email LIKE '%@%'),
    note      TEXT,
    added_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
