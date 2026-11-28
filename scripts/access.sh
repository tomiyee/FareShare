#!/usr/bin/env bash
# Manage the access list (allowed_emails). Enforced when the API runs with RESTRICT_ACCESS=true.
#
#   scripts/access.sh list
#   scripts/access.sh add alice@gmail.com ["note"]
#   scripts/access.sh add @example.com            # a whole domain
#   scripts/access.sh remove alice@gmail.com      # takes effect on that account's next request
#
# Targets the Neon production database (DATABASE_URL in backend/.env.neon) by default.
# --local targets the docker database instead. Changes apply immediately; no redeploy.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
die() { echo "error: $*" >&2; exit 1; }
command -v psql >/dev/null || die "psql is required (sudo apt install postgresql-client)"

TARGET=production
if [[ "${1:-}" == "--local" ]]; then TARGET=local; shift; fi
CMD="${1:-}"; EMAIL="$(printf '%s' "${2:-}" | tr '[:upper:]' '[:lower:]')"; NOTE="${3:-}"

if [[ $TARGET == local ]]; then
  URL="postgres://fareshare:fareshare@localhost:5432/fareshare"
else
  URL=$(grep -E '^DATABASE_URL=' "$ROOT/backend/.env.neon" 2>/dev/null | tail -1 | cut -d= -f2- | sed -E 's/^"(.*)"$/\1/')
  [[ -n "$URL" ]] || die "DATABASE_URL missing from backend/.env.neon"
  # Verify Neon's certificate against the system CA bundle.
  [[ "$URL" == *sslrootcert=* ]] || URL="$URL&sslrootcert=/etc/ssl/certs/ca-certificates.crt"
fi

run() { psql "$URL" -v ON_ERROR_STOP=1 -X -q "$@"; }

require_table() {
  run -tAc "SELECT to_regclass('public.allowed_emails') IS NOT NULL" | grep -q t \
    || die "allowed_emails doesn't exist on $TARGET yet; deploy the version with that migration first (or run the server once locally)"
}

valid_email() { [[ "$1" =~ ^[^@[:space:]]*@[^@[:space:]]+\.[^@[:space:]]+$ ]] || die "not an email or @domain: '$1'"; }

case "$CMD" in
  list)
    require_table
    run -c "SELECT email, coalesce(note, '') AS note, to_char(added_at, 'YYYY-MM-DD') AS added FROM allowed_emails ORDER BY email"
    ;;
  add)
    valid_email "$EMAIL"; require_table
    # SQL via stdin: psql only substitutes :'vars' (safely quoted) there, not in -c.
    run -v email="$EMAIL" -v note="$NOTE" <<'SQL'
INSERT INTO allowed_emails (email, note) VALUES (:'email', NULLIF(:'note', ''))
ON CONFLICT (email) DO UPDATE SET note = COALESCE(EXCLUDED.note, allowed_emails.note);
SQL
    echo "allowed: $EMAIL ($TARGET)"
    ;;
  remove)
    valid_email "$EMAIL"; require_table
    n=$(run -v email="$EMAIL" -tA <<'SQL'
WITH d AS (DELETE FROM allowed_emails WHERE email = :'email' RETURNING 1) SELECT count(*) FROM d;
SQL
)
    [[ "$n" == 1 ]] && echo "removed: $EMAIL ($TARGET)" || die "$EMAIL was not on the list"
    ;;
  *)
    sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
