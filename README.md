# FareShare

Split shared expenses with friends: groups, expenses with custom splits, settle-ups and per-currency balances.

| Part | Where | Stack |
|---|---|---|
| API | [`backend/`](backend/) | Rust, Axum, SQLx, Postgres (Neon), hosted on Render |
| Mobile app | [`frontend/`](frontend/) | Expo / React Native |
| Docs | [`docs/`](docs/) | Architecture, ADRs, runbooks |

## Bank sync (planned)
Each person can link their bank through **Plaid** and import transactions into a private inbox, then turn the shared ones into group expenses.
- **Security:** the Plaid access token lives only on the phone (behind Face ID) and is rotated on every sync. The server never stores it.
- **Alternatives considered:** Teller, SimpleFIN, OFX/CSV upload, bank alert emails and Apple FinanceKit. OFX/CSV upload stays as a fallback.
- **Details:** [Plaid integration](docs/architecture/bank-sync/plaid.md) · [providers compared](docs/architecture/bank-sync/options.md) · [ADR 0004](docs/architecture/decisions/0004-bank-sync-through-plaid.md)

## Getting started
- [Local development](docs/runbooks/local-development.md)
- [Testing](docs/runbooks/testing.md)
- [Deploying](docs/runbooks/deploy.md)
