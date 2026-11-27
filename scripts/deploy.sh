#!/usr/bin/env bash
# Deploy a prebuilt backend image to Render and verify it's healthy. Works locally and in CI.
#
# Images are built by GitHub Actions (.github/workflows/deploy.yml) and pushed to
# ghcr.io/tomiyee/fareshare-api:<commit sha>. Render only pulls and runs them, so
# deploys use no Render build minutes.
#
#   scripts/deploy.sh                 deploy the image for origin/main
#   scripts/deploy.sh --skip-checks   skip local fmt/clippy/tests (CI runs them earlier)
#   DEPLOY_COMMIT=<sha> scripts/deploy.sh --skip-checks   deploy (or roll back to) that commit's image
#
# Required env (locally: set -a; . backend/.deploy.env; set +a):
#   RENDER_API_KEY, RENDER_SERVICE_ID, API_URL
# Optional:
#   DEPLOY_COMMIT   commit whose image to deploy (default: $GITHUB_SHA, else origin/main)
#   DEPLOY_IMAGE    full image reference, overriding DEPLOY_COMMIT
#   DEPLOY_ID       follow an already-started Render deploy instead of triggering one
#   DEPLOY_TIMEOUT  seconds to wait (default 900)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
IMAGE_REPO="ghcr.io/tomiyee/fareshare-api"
SKIP_CHECKS=0
[[ "${1:-}" == "--skip-checks" ]] && SKIP_CHECKS=1

die() { echo "error: $*" >&2; exit 1; }
for v in RENDER_API_KEY RENDER_SERVICE_ID API_URL; do
  [[ -n "${!v:-}" ]] || die "$v is not set"
done
command -v jq >/dev/null || die "jq is required"

if [[ -z "${DEPLOY_COMMIT:-}" && -z "${GITHUB_SHA:-}" ]]; then
  git -C "$ROOT" fetch -q origin main
fi
COMMIT="${DEPLOY_COMMIT:-${GITHUB_SHA:-$(git -C "$ROOT" rev-parse origin/main)}}"
IMAGE="${DEPLOY_IMAGE:-$IMAGE_REPO:$COMMIT}"
TIMEOUT="${DEPLOY_TIMEOUT:-900}"
API="https://api.render.com/v1/services/$RENDER_SERVICE_ID"
AUTH=(-H "Authorization: Bearer $RENDER_API_KEY" -H "Accept: application/json")

# True if an image tag is publicly pullable from GHCR (Render pulls anonymously).
image_public() {
  local ref=${1#ghcr.io/} repo tag token
  repo=${ref%:*}; tag=${ref##*:}
  token=$(curl -sf "https://ghcr.io/token?scope=repository:$repo:pull" | jq -r .token) || return 1
  curl -sf -o /dev/null -H "Authorization: Bearer $token" \
    -H "Accept: application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.v2+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.oci.image.manifest.v1+json" \
    "https://ghcr.io/v2/$repo/manifests/$tag"
}

if [[ $SKIP_CHECKS == 0 ]]; then
  echo "==> Running checks"
  (cd "$ROOT/backend" && cargo fmt -- --check && cargo clippy --all-targets -- -D warnings && cargo test)
fi

if [[ -n "${DEPLOY_ID:-}" ]]; then
  echo "==> Following existing deploy $DEPLOY_ID"
else
  echo "==> Checking image $IMAGE"
  image_public "$IMAGE" || die "$IMAGE is not pullable. Either CI hasn't built it yet (check the Deploy Backend run for that commit), or the package is private: make it public at https://github.com/users/tomiyee/packages/container/fareshare-api/settings"
  echo "==> Triggering Render deploy"
  DEPLOY_ID=$(jq -n --arg img "$IMAGE" '{imageUrl: $img}' \
    | curl -sfS -X POST "${AUTH[@]}" -H "Content-Type: application/json" --data-binary @- "$API/deploys" | jq -r .id)
  [[ -n "$DEPLOY_ID" && "$DEPLOY_ID" != null ]] || die "Render did not return a deploy id"
  echo "    deploy $DEPLOY_ID"
fi

echo "==> Waiting for deploy (timeout ${TIMEOUT}s)"
deadline=$((SECONDS + TIMEOUT)); last=""
while :; do
  status=$(curl -sfS "${AUTH[@]}" "$API/deploys/$DEPLOY_ID" | jq -r .status)
  [[ "$status" != "$last" ]] && echo "    $status" && last="$status"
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

echo "==> Deployed $IMAGE to $API_URL"
