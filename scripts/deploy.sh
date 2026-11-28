#!/usr/bin/env bash
# Deploy a commit to Render and verify it's healthy. Works locally and in CI.
#
# Render builds backend/Dockerfile from the private GitHub repo (via its GitHub App)
# at the given commit, reusing its Docker layer cache, so code-only changes skip
# recompiling dependencies.
#
#   scripts/deploy.sh                 deploy origin/main
#   scripts/deploy.sh --skip-checks   skip local fmt/clippy/tests (CI runs them earlier)
#   DEPLOY_COMMIT=<sha> scripts/deploy.sh --skip-checks   deploy (or roll back to) a commit
#
# Required env (locally: set -a; . backend/.deploy.env; set +a):
#   RENDER_API_KEY, RENDER_SERVICE_ID, API_URL
# Optional:
#   DEPLOY_COMMIT   commit to deploy (default: $GITHUB_SHA, else origin/main); must be pushed
#   DEPLOY_ID       follow an already-started Render deploy instead of triggering one
#   CLEAR_CACHE=1   rebuild without Render's Docker cache (slow; for odd build failures)
#   DEPLOY_TIMEOUT  seconds to wait (default 1500)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SKIP_CHECKS=0
[[ "${1:-}" == "--skip-checks" ]] && SKIP_CHECKS=1

die() { echo "error: $*" >&2; exit 1; }
for v in RENDER_API_KEY RENDER_SERVICE_ID API_URL; do
  [[ -n "${!v:-}" ]] || die "$v is not set"
done
command -v jq >/dev/null || die "jq is required"

if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
  git -C "$ROOT" fetch -q origin
fi
COMMIT="${DEPLOY_COMMIT:-${GITHUB_SHA:-$(git -C "$ROOT" rev-parse origin/main)}}"
TIMEOUT="${DEPLOY_TIMEOUT:-1500}"
CACHE=$([[ "${CLEAR_CACHE:-}" == 1 ]] && echo clear || echo do_not_clear)
API="https://api.render.com/v1/services/$RENDER_SERVICE_ID"
AUTH=(-H "Authorization: Bearer $RENDER_API_KEY" -H "Accept: application/json")

# Render builds from GitHub, so the commit must be pushed.
if [[ -z "${GITHUB_ACTIONS:-}" ]]; then
  git -C "$ROOT" branch -r --contains "$COMMIT" 2>/dev/null | grep -q . \
    || die "commit $COMMIT is not on any remote branch; push it first"
fi

if [[ $SKIP_CHECKS == 0 ]]; then
  echo "==> Running checks"
  (cd "$ROOT/backend" && cargo fmt -- --check && cargo clippy --all-targets -- -D warnings && cargo test)
fi

if [[ -n "${DEPLOY_ID:-}" ]]; then
  echo "==> Following existing deploy $DEPLOY_ID"
else
  echo "==> Triggering Render deploy of ${COMMIT:0:12} (cache: $CACHE)"
  DEPLOY_ID=$(jq -n --arg c "$COMMIT" --arg cache "$CACHE" '{commitId: $c, clearCache: $cache}' \
    | curl -sfS -X POST "${AUTH[@]}" -H "Content-Type: application/json" --data-binary @- "$API/deploys" | jq -r .id)
  [[ -n "$DEPLOY_ID" && "$DEPLOY_ID" != null ]] || die "Render did not return a deploy id"
  echo "    deploy $DEPLOY_ID"
fi

echo "==> Waiting for build + deploy (timeout ${TIMEOUT}s)"
deadline=$((SECONDS + TIMEOUT)); last=""; started=$SECONDS
while :; do
  status=$(curl -sfS "${AUTH[@]}" "$API/deploys/$DEPLOY_ID" | jq -r .status)
  [[ "$status" != "$last" ]] && echo "    $status (+$((SECONDS - started))s)" && last="$status"
  case "$status" in
    live) break ;;
    build_failed|update_failed|canceled|deactivated|pre_deploy_failed)
      die "deploy $DEPLOY_ID ended with status '$status' (see the service's Logs in the Render dashboard)" ;;
  esac
  (( SECONDS < deadline )) || die "timed out waiting for deploy $DEPLOY_ID"
  sleep 10
done

echo "==> Smoke test $API_URL"
for _ in $(seq 1 12); do   # allow for a free-tier cold start
  curl -sf --max-time 30 "$API_URL/health" >/dev/null && break
  sleep 5
done
curl -sf --max-time 30 "$API_URL/health" >/dev/null || die "$API_URL/health is not responding"
code=$(curl -s -o /dev/null -w '%{http_code}' "$API_URL/v1/groups")
[[ "$code" == 401 ]] || die "expected 401 from unauthenticated /v1/groups, got $code"
code=$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'content-type: application/json' \
  -d '{"email":"x@x.x","name":"x"}' "$API_URL/v1/auth/dev")
[[ "$code" == 404 ]] || die "DEV_AUTH appears to be ENABLED in production (got $code); disable it now"

echo "==> Deployed ${COMMIT:0:12} to $API_URL in $((SECONDS - started))s"
