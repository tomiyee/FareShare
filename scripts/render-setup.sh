#!/usr/bin/env bash
# One-time (re-runnable) setup of the backend on Render, via the Render API.
#
# Creates the `fareshare-api` web service if it doesn't exist, otherwise
# updates it in place. The service runs prebuilt images from
# ghcr.io/tomiyee/fareshare-api (built by GitHub Actions), so Render never builds. Sets its environment variables, stores the deploy
# credentials in backend/.deploy.env and in the GitHub `production`
# environment, then waits for the deploy and smoke-tests it.
#
# Before running:
#   1. The Deploy Backend workflow must have pushed an image for origin/main (checked).
#   2. Create a Render API key: dashboard → Account Settings → API Keys, and put it in
#      backend/.deploy.env (gitignored) as:   RENDER_API_KEY=rnd_...
#   3. backend/.env.neon must contain the Neon DATABASE_URL (sslmode=verify-full).
#   4. Private image? Add GHCR_TOKEN=ghp_... (classic token, read:packages only) to
#      backend/.deploy.env; the script registers it with Render as a registry credential.
#
#   scripts/render-setup.sh              create/update the service and deploy
#   scripts/render-setup.sh --dry-run    show what would be sent (secrets masked)
#   scripts/render-setup.sh --rotate-jwt also replace JWT_SECRET (signs everyone out)
#
# Secrets are read from files and never printed or passed as command-line arguments
# to gh. Optional env: GOOGLE_CLIENT_IDS, RENDER_REGION (default virginia, near
# Neon us-east-1), RENDER_OWNER_ID (if your key can see several workspaces).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEPLOY_ENV="$ROOT/backend/.deploy.env"
NEON_ENV="$ROOT/backend/.env.neon"
SERVICE_NAME="fareshare-api"
GH_REPO="tomiyee/FareShare"
IMAGE_REPO="ghcr.io/tomiyee/fareshare-api"
GHCR_USER="tomiyee"
CRED_NAME="ghcr-fareshare"
# shellcheck source=lib/ghcr.sh
. "$ROOT/scripts/lib/ghcr.sh"
REGION="${RENDER_REGION:-virginia}"
API="https://api.render.com/v1"

DRY_RUN=0; ROTATE_JWT=0
for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    --rotate-jwt) ROTATE_JWT=1 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

die() { echo "error: $*" >&2; exit 1; }
for bin in curl jq openssl git; do command -v "$bin" >/dev/null || die "$bin is required"; done
[[ $DRY_RUN == 1 ]] || command -v gh >/dev/null || die "gh (GitHub CLI) is required"

# Read KEY from a dotenv file without sourcing it (values may contain & ? etc).
getenv() { [[ -f "$2" ]] && grep -E "^$1=" "$2" | tail -1 | cut -d= -f2- | sed -E 's/^"(.*)"$/\1/' || true; }
# Set KEY=value in a dotenv file, replacing any existing line.
setenv() {
  touch "$2"; chmod 600 "$2"
  grep -vE "^$1=" "$2" > "$2.tmp" || true
  printf '%s=%s\n' "$1" "$3" >> "$2.tmp" && mv "$2.tmp" "$2"
}

RENDER_API_KEY="${RENDER_API_KEY:-$(getenv RENDER_API_KEY "$DEPLOY_ENV")}"
[[ -n "$RENDER_API_KEY" ]] || die "RENDER_API_KEY missing: add it to backend/.deploy.env (see header)"
DATABASE_URL="$(getenv DATABASE_URL "$NEON_ENV")"
[[ -n "$DATABASE_URL" ]] || die "DATABASE_URL missing from backend/.env.neon"
[[ "$DATABASE_URL" == *sslmode=verify-full* ]] || die "DATABASE_URL in .env.neon should use sslmode=verify-full"
GOOGLE_CLIENT_IDS="${GOOGLE_CLIENT_IDS:-$(getenv GOOGLE_CLIENT_IDS "$DEPLOY_ENV")}"
# Optional: a classic GitHub token with only read:packages, for a private image.
GHCR_TOKEN="${GHCR_TOKEN:-$(getenv GHCR_TOKEN "$DEPLOY_ENV")}"

AUTH=(-H "Authorization: Bearer $RENDER_API_KEY" -H "Accept: application/json")
render() {  # render METHOD PATH [JSON_BODY]  → response body; dies with Render's message on error
  local method=$1 path=$2 body=${3:-} out code
  out=$(mktemp)
  if [[ -n "$body" ]]; then
    code=$(curl -sS -o "$out" -w '%{http_code}' -X "$method" "${AUTH[@]}" -H "Content-Type: application/json" --data-binary @- "$API$path" <<<"$body")
  else
    code=$(curl -sS -o "$out" -w '%{http_code}' -X "$method" "${AUTH[@]}" "$API$path")
  fi
  if [[ "$code" != 2* ]]; then
    echo "error: Render API $method $path -> HTTP $code" >&2
    jq -r '.message // .' "$out" >&2 2>/dev/null || cat "$out" >&2
    rm -f "$out"; exit 1
  fi
  cat "$out"; rm -f "$out"
}

echo "==> Checking prerequisites"
git -C "$ROOT" fetch -q origin main
COMMIT=$(git -C "$ROOT" rev-parse origin/main)
IMAGE="$IMAGE_REPO:$COMMIT"
if image_exists "$IMAGE"; then
  echo "    image $IMAGE found$([[ -n "$GHCR_TOKEN" ]] && echo " (private, via GHCR_TOKEN)" || echo " (public)")"
elif [[ -z "$GHCR_TOKEN" ]]; then
  die "$IMAGE not found anonymously. If the package is private, add GHCR_TOKEN (classic token, read:packages only) to backend/.deploy.env"
else
  die "$IMAGE not found with GHCR_TOKEN. Has CI pushed it yet, and does the token have read:packages?"
fi

OWNER_ID="${RENDER_OWNER_ID:-}"
if [[ -z "$OWNER_ID" ]]; then
  owners=$(render GET "/owners?limit=20")
  count=$(jq length <<<"$owners")
  [[ "$count" -ge 1 ]] || die "no Render workspace visible to this API key"
  [[ "$count" -eq 1 ]] || { jq -r '.[].owner | "    \(.id)  \(.name)"' <<<"$owners" >&2; die "several workspaces; set RENDER_OWNER_ID to one of the above"; }
  OWNER_ID=$(jq -r '.[0].owner.id' <<<"$owners")
fi
echo "    workspace $OWNER_ID"

REGISTRY_CRED_ID=""
if [[ -n "$GHCR_TOKEN" && $DRY_RUN == 0 ]]; then
  echo "==> Registry credential $CRED_NAME (lets Render pull the private image)"
  cred_body=$(jq -n --arg name "$CRED_NAME" --arg user "$GHCR_USER" --arg tok "$GHCR_TOKEN" --arg owner "$OWNER_ID" \
    '{registry: "GITHUB", name: $name, username: $user, authToken: $tok, ownerId: $owner}')
  REGISTRY_CRED_ID=$(render GET "/registrycredentials?ownerId=$OWNER_ID&limit=100" \
    | jq -r --arg n "$CRED_NAME" '[.[] | (.registryCredential // .) | select(.name == $n)][0].id // empty')
  if [[ -n "$REGISTRY_CRED_ID" ]]; then
    render PATCH "/registrycredentials/$REGISTRY_CRED_ID" "$(jq 'del(.ownerId)' <<<"$cred_body")" >/dev/null
    echo "    updated $REGISTRY_CRED_ID"
  else
    REGISTRY_CRED_ID=$(render POST "/registrycredentials" "$cred_body" | jq -r '(.registryCredential // .).id')
    echo "    created $REGISTRY_CRED_ID"
  fi
fi

existing=$(render GET "/services?name=$SERVICE_NAME&ownerId=$OWNER_ID&limit=20" | jq -c --arg n "$SERVICE_NAME" '[.[].service | select(.name == $n)][0] // empty')

# JWT_SECRET: keep the current one unless rotating, so redeploys don't sign everyone out.
JWT_SECRET=""
if [[ -n "$existing" && $ROTATE_JWT == 0 ]]; then
  sid=$(jq -r .id <<<"$existing")
  JWT_SECRET=$(render GET "/services/$sid/env-vars?limit=100" | jq -r '.[].envVar | select(.key=="JWT_SECRET") | .value' || true)
fi
[[ -n "$JWT_SECRET" ]] || JWT_SECRET=$(openssl rand -hex 32)

ENV_VARS=$(jq -n --arg db "$DATABASE_URL" --arg jwt "$JWT_SECRET" --arg g "$GOOGLE_CLIENT_IDS" '[
  {key: "DATABASE_URL", value: $db},
  {key: "JWT_SECRET", value: $jwt},
  {key: "GOOGLE_CLIENT_IDS", value: $g},
  {key: "RESTRICT_ACCESS", value: "true"},
  {key: "RUST_LOG", value: "info,tower_http=info"}
]')
SERVICE_BODY=$(jq -n --arg owner "$OWNER_ID" --arg name "$SERVICE_NAME" --arg image "$IMAGE" \
  --arg region "$REGION" --arg cred "$REGISTRY_CRED_ID" --argjson env "$ENV_VARS" '{
  type: "web_service", name: $name, ownerId: $owner,
  image: ({ ownerId: $owner, imagePath: $image } + (if $cred != "" then {registryCredentialId: $cred} else {} end)),
  envVars: $env,
  serviceDetails: { runtime: "image", plan: "free", region: $region, healthCheckPath: "/health" }
}')

if [[ $DRY_RUN == 1 ]]; then
  echo "==> Dry run. Would $([[ -n "$existing" ]] && echo "update service $(jq -r .id <<<"$existing")" || echo "create service") with:"
  jq '.envVars |= map(if .key == "RUST_LOG" or .key == "RESTRICT_ACCESS" or .value == "" then . else .value = "****" end)' <<<"$SERVICE_BODY"
  exit 0
fi

DEPLOY_ID=""
if [[ -z "$existing" ]]; then
  echo "==> Creating Render service $SERVICE_NAME ($REGION, free, image-backed)"
  created=$(render POST "/services" "$SERVICE_BODY")
  SERVICE_ID=$(jq -r '.service.id' <<<"$created")
  DEPLOY_ID=$(jq -r '.deployId // empty' <<<"$created")
  API_URL=$(jq -r '.service.serviceDetails.url // empty' <<<"$created")
else
  SERVICE_ID=$(jq -r .id <<<"$existing")
  API_URL=$(jq -r '.serviceDetails.url // empty' <<<"$existing")
  [[ "$(jq -r '.serviceDetails.runtime // empty' <<<"$existing")" == "image" ]] \
    || die "service $SERVICE_ID builds from Git, not from an image; delete it in the Render dashboard and re-run"
  echo "==> Updating existing service $SERVICE_ID"
  render PATCH "/services/$SERVICE_ID" "$(jq '{image, serviceDetails: {healthCheckPath: .serviceDetails.healthCheckPath}}' <<<"$SERVICE_BODY")" >/dev/null
  render PUT "/services/$SERVICE_ID/env-vars" "$ENV_VARS" >/dev/null
  echo "    settings and env vars updated"
fi
[[ -n "$SERVICE_ID" && "$SERVICE_ID" != null ]] || die "could not determine service id"
[[ -n "$API_URL" ]] || API_URL=$(render GET "/services/$SERVICE_ID" | jq -r '.serviceDetails.url')
echo "    service $SERVICE_ID at $API_URL"

echo "==> Saving deploy credentials to backend/.deploy.env"
setenv RENDER_API_KEY "$DEPLOY_ENV" "$RENDER_API_KEY"
setenv RENDER_SERVICE_ID "$DEPLOY_ENV" "$SERVICE_ID"
setenv API_URL "$DEPLOY_ENV" "$API_URL"

echo "==> Storing secrets in GitHub environment 'production' ($GH_REPO)"
gh api -X PUT "repos/$GH_REPO/environments/production" --silent
printf '%s' "$RENDER_API_KEY" | gh secret set RENDER_API_KEY --env production --repo "$GH_REPO"
printf '%s' "$SERVICE_ID" | gh secret set RENDER_SERVICE_ID --env production --repo "$GH_REPO"
gh variable set API_URL --repo "$GH_REPO" --body "$API_URL"   # repo-level: the workflow's job `if` reads it

echo "==> Deploying"
export RENDER_API_KEY RENDER_SERVICE_ID="$SERVICE_ID" API_URL
if [[ -n "$DEPLOY_ID" ]]; then
  DEPLOY_ID="$DEPLOY_ID" DEPLOY_COMMIT="$COMMIT" "$ROOT/scripts/deploy.sh" --skip-checks
else
  DEPLOY_COMMIT="$COMMIT" "$ROOT/scripts/deploy.sh" --skip-checks
fi

cat <<MSG

Done. $SERVICE_NAME is live at $API_URL  (Swagger UI: $API_URL/swagger)
Access is restricted to the allowed_emails table. Add yourself with:
  scripts/access.sh add you@gmail.com
From now on, merging backend changes to main builds a new image and deploys it via GitHub Actions.
MSG
