# 0003. Build images in CI; Render runs prebuilt images

- **Status:** Accepted
- **Date:** 2026-11-28

## Context
Render charges for build minutes ("pipeline minutes") beyond a monthly free allowance. A Rust release build takes 5–10 minutes. Having Render build from Git, on top of the CI deploy, would also build each merge twice.

## Decision
- **GitHub Actions builds the Docker image** after the tests pass, and pushes it to `ghcr.io/tomiyee/fareshare-api`, tagged with the commit SHA and `latest`.
- **The image package is public,** like the repo.
- **The Render service is image-backed.** `scripts/deploy.sh` tells it to deploy the exact `:<sha>` image; Render never builds.

## Consequences
- **Render build minutes:** none are used. GitHub Actions minutes are free for public repos.
- **Faster deploys and rollbacks:** Render only pulls an image. Rolling back means redeploying an older SHA's image, with no rebuild.
- **The tested image is the one that runs.** It's built once and promoted unchanged.
- **Only CI-built commits can be deployed.** Local changes can't be.
- **If the repo or package goes private,** Render needs registry credentials. That means adding a GitHub token as a Render registry credential and passing its ID in `render-setup.sh`.
