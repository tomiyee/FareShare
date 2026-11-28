# 0003. Build images in CI; Render runs prebuilt images

- **Status:** Accepted
- **Date:** 2026-11-28

## Context
Render charges for build minutes ("pipeline minutes") beyond a monthly free allowance. A Rust release build takes 5–10 minutes. Having Render build from Git, on top of the CI deploy, would also build each merge twice.

## Decision
- **GitHub Actions builds the Docker image** after the tests pass, and pushes it to `ghcr.io/tomiyee/fareshare-api`, tagged with the commit SHA and `latest`.
- **The repo may be private, but the image package is public.** That way Render pulls it without a stored GitHub token. The image holds only the compiled server; secrets are given to it when it runs. (Optionally, `scripts/render-setup.sh` supports a private image via `GHCR_TOKEN`; we chose not to, to avoid managing an expiring token.)
- **CI keeps the newest 20 image versions,** for rollbacks.
- **The Render service is image-backed.** `scripts/deploy.sh` tells it to deploy the exact `:<sha>` image; Render never builds.

## Consequences
- **Render build minutes:** none are used. A private repo's GitHub Actions minutes come out of the free plan's monthly allowance, which is enough for this project. Public packages have no storage or transfer limits.
- **Faster deploys and rollbacks:** Render only pulls an image. Rolling back means redeploying an older SHA's image, with no rebuild.
- **The tested image is the one that runs.** It's built once and promoted unchanged.
- **Only CI-built commits can be deployed.** Local changes can't be.
- **Anyone can pull and run the server binary.** Without the runtime secrets, it can't reach our database or issue valid sessions.
- **Rollbacks are limited to the 20 retained images.**
