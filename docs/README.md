# FareShare Docs

| Directory | What goes here |
|---|---|
| [`architecture/`](architecture/) | How the system is built: [overview](architecture/overview.md), [API contract](architecture/api/contract.md), [Postgres schema](architecture/database/schema.md), [bank sync with Plaid](architecture/bank-sync/plaid.md) |
| [`architecture/decisions/`](architecture/decisions/) | Architecture Decision Records (ADRs): one file per significant decision, recording why it was made |
| [`design/`](design/) | Visual style: the [Spatial UI style guide](design/spatial-ui.md) for the app and the landing page |
| [`runbooks/`](runbooks/) | Step-by-step procedures: local setup, deploys, backups, incident recovery |

Keep docs close to the truth. If a change makes a doc wrong, update the doc in the same PR.

Bank sync: [Plaid integration](architecture/bank-sync/plaid.md) · [providers we compared](architecture/bank-sync/options.md) · [ADR 0004](architecture/decisions/0004-bank-sync-through-plaid.md)

Runbooks: [local development](runbooks/local-development.md) · [testing](runbooks/testing.md) · [deploy](runbooks/deploy.md) · [backup and restore](runbooks/backup-and-restore.md)
