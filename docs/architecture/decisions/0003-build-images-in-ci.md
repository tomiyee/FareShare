# 0003. Build images in CI; Render runs prebuilt images

- **Status:** Accepted
- **Date:** 2026-11-28

## Context
Render charges for build minutes ("pipeline minutes") beyond a monthly free allowance. A Rust release build takes 5–10 minutes. Having Render build from Git, on top of the CI deploy, would also build each merge twice.

## Decision
- **GitHub Actions builds the Docker image** after the tests pass, and pushes it to `ghcr.io/tomiyee/fareshare-api`, tagged with the commit SHA and `latest`.
- **The repo and the image package are private.** Render pulls the image using a registry credential: a classic GitHub token with only `read:packages`, registered by `scripts/render-setup.sh`.
- **CI keeps only the newest 5 image versions,** to stay within GitHub's private-package storage quota.
- **The Render service is image-backed.** `scripts/deploy.sh` tells it to deploy the exact `:<sha>` image; Render never builds.

## Consequences
- **Render build minutes:** none are used. GitHub Actions minutes for a private repo come out of the free plan's monthly allowance, which is enough for this project.
- **Faster deploys and rollbacks:** Render only pulls an image. Rolling back means redeploying an older SHA's image, with no rebuild.
- **The tested image is the one that runs.** It's built once and promoted unchanged.
- **Only CI-built commits can be deployed.** Local changes can't be.
- **The registry token expires.** Deploys fail until it's replaced; replacing it means updating `.deploy.env` and re-running `render-setup.sh`.
- **Rollbacks are limited to the 5 retained images.**
