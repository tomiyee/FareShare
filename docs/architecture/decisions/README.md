# Architecture Decision Records

One file per decision, named `NNNN-short-title.md`. ADRs are append-only: to change a decision, write a new ADR that supersedes the old one and update the old one's **Status** line.

Template:

```md
# NNNN. Title

- **Status:** Proposed | Accepted | Superseded by NNNN
- **Date:** YYYY-MM-DD

## Context
## Decision
## Consequences
```

| ADR | Title | Status |
|---|---|---|
| [0001](0001-client-server-over-p2p.md) | Client-server over peer-to-peer | Accepted |
| [0002](0002-free-tier-hosting.md) | Free-tier hosting (Neon + Render) | Proposed |
| [0003](0003-render-builds-from-private-repo.md) | Render builds from the private repo; CI gates and triggers deploys | Accepted |
| [0004](0004-bank-sync-through-plaid.md) | Bank sync through Plaid, with the access token on the device and rotated every sync | Accepted |
