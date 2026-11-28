# Shared GHCR helpers. Source this file; don't run it.

# image_exists ghcr.io/owner/name:tag
# True if the tag exists. Authenticates with GHCR_USER/GHCR_TOKEN when GHCR_TOKEN is
# set (needed for private packages); otherwise checks anonymous (public) access.
image_exists() {
  local ref=${1#ghcr.io/} repo tag token
  repo=${ref%:*}; tag=${ref##*:}
  local scope="https://ghcr.io/token?service=ghcr.io&scope=repository:$repo:pull"
  if [[ -n "${GHCR_TOKEN:-}" ]]; then
    token=$(curl -sf -u "${GHCR_USER:-tomiyee}:$GHCR_TOKEN" "$scope" | jq -r .token) || return 1
  else
    token=$(curl -sf "$scope" | jq -r .token) || return 1
  fi
  [[ -n "$token" && "$token" != null ]] || return 1
  curl -sf -o /dev/null -H "Authorization: Bearer $token" \
    -H "Accept: application/vnd.oci.image.index.v1+json, application/vnd.docker.distribution.manifest.v2+json, application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.oci.image.manifest.v1+json" \
    "https://ghcr.io/v2/$repo/manifests/$tag"
}
