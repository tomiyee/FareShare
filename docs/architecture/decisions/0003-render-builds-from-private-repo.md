# 0003. Render builds from the private repo; CI gates and triggers deploys

- **Status:** Accepted
- **Date:** 2026-11-28

## Context
We want the repo **and** the built image to stay private, without creating or renewing any personal GitHub token. Render bills build minutes beyond a monthly free allowance, and a cold Rust release build takes several minutes.

Options considered:
1. **Build in GitHub Actions and push a public image to GHCR.** No token needed, but the image would be public. Rejected.
2. **Push a private GHCR image and give Render a classic `read:packages` token.** The token covers every package in the account and expires. Rejected.
3. **Render builds from the repo.** Render accesses the repo through its GitHub App, which can be limited to this one repository. No token to manage. **Chosen.**

## Decision
- **Render builds `backend/Dockerfile` from `main`.** Its GitHub App is installed with "Only select repositories" → FareShare.
- **Render's auto-deploy is off.** The **Deploy Backend** workflow runs the tests and then calls `scripts/deploy.sh`, which deploys that exact commit. Each merge therefore builds once, and only after the tests pass.
- **Builds are kept short:**
  - **Dependency caching:** the Dockerfile compiles dependencies in their own layer, which Render's layer cache reuses (deploys pass `clearCache: do_not_clear`).
  - **Trimmed dependencies:** only the tokio features we use, and no unused crates.
  - **Stripped release binary.**

## Consequences
- **Nothing is public,** and there's no token to rotate. Revoking the GitHub App in GitHub's settings cuts Render's access.
- **Build minutes:** each deploy uses Render build minutes. Locally, a cold build is about 2–3 minutes and a code-only rebuild with a warm cache is about 20–30 seconds; Render's free builders are slower. A cold build happens on the first deploy, when `Cargo.lock` changes, or when the cache is evicted.
- **Without a payment method on Render,** running out of minutes pauses builds instead of billing.
- **Rollbacks rebuild the old commit,** using the cache when possible.
