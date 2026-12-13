# Architecture Overview

FareShare is an expense-splitting app. A mobile client (Expo / React Native, in `frontend/`) talks to a REST API (Rust, in `backend/`) backed by a single Postgres database.

```
┌──────────────┐   HTTPS / JSON   ┌──────────────────┐   SQL (TLS)   ┌────────────┐
│ Expo client  │ ───────────────▶ │  Axum REST API   │ ────────────▶ │  Postgres  │
│ (frontend/)  │                  │   (backend/)     │               │            │
└──────────────┘                  └──────────────────┘               └────────────┘
                                                                          │
                                                       scheduled pg_dump  ▼
                                                                   ┌──────────────┐
                                                                   │ Object store │
                                                                   └──────────────┘
```

The server is the single source of truth. We chose this over peer-to-peer; see [ADR 0001](decisions/0001-client-server-over-p2p.md).

**Bank sync (planned):** the client links banks through Plaid and keeps each Plaid access token on the device; the API uses it per sync to pull transactions into the user's private inbox, rotates it, and never stores it. See [bank-sync/plaid.md](bank-sync/plaid.md) and [ADR 0004](decisions/0004-bank-sync-through-plaid.md).

## Backend

| Concern | Choice |
|---|---|
| Language / runtime | Rust (edition 2024), Tokio |
| HTTP | Axum 0.8 on Hyper |
| Database access | SQLx 0.8 (`PgPool`, max 5 connections, rustls) |
| Migrations | `sqlx::migrate!` embeds `backend/migrations/` at compile time and applies them on startup |
| API docs | utoipa generates the OpenAPI spec; Swagger UI at `/swagger`, spec at `/api-docs/openapi.json` |
| CORS | `tower-http` CORS layer (currently allows any origin) |
| Config | Environment variables, loaded from `backend/.env` via `dotenvy` |

### Code layout
```
backend/src/
├── main.rs        # config, pool, migrations, serve
├── lib.rs         # AppState, router, OpenAPI doc
├── config.rs      # env → Config
├── error.rs       # AppError → JSON error responses
├── auth.rs        # session JWTs, AuthUser extractor, Google ID-token verification
├── models.rs      # row and response types
└── routes/        # auth, groups, expenses, balances
backend/tests/flows.rs     # end-to-end user flows through the router
backend/tests/common/      # test client and helpers
scripts/deploy.sh          # deploy to Render and smoke-test (used locally and by CI)
```

### Startup sequence (`backend/src/main.rs`)
1. Load `.env` and read `DATABASE_URL`.
2. Connect the Postgres pool.
3. Run pending migrations.
4. Build the router (routes, Swagger UI, CORS) and attach the pool as shared state.
5. Listen on `0.0.0.0:$PORT`. On SIGTERM or Ctrl-C, shut down gracefully.

### Configuration
| Variable | Required | Notes |
|---|---|---|
| `DATABASE_URL` | yes | e.g. `postgres://fareshare:fareshare@localhost:5432/fareshare`. Hosted Postgres such as Neon needs `?sslmode=require`. |
| `JWT_SECRET` | yes | At least 32 characters. Signs session tokens. |
| `GOOGLE_CLIENT_IDS` | prod | Comma-separated OAuth client IDs accepted as ID-token audiences |
| `DEV_AUTH` | no | `true` enables `POST /v1/auth/dev`. Local development only. |
| `RESTRICT_ACCESS` | no | `true`: only accounts in `allowed_emails` may sign in or use the API. An empty list means nobody gets in. On in production. |
| `PORT` | no | Defaults to 3000. Render sets it automatically. |
| `TOKEN_TTL_DAYS` | no | Defaults to 30 |
| `RUST_LOG` | no | e.g. `info,tower_http=info` |

## Data model

Full reference: [database/schema.md](database/schema.md).

Five tables: `users`, `groups`, `group_members`, `expenses`, `splits`.

Key rules:
- **Money is stored as integer cents.**
- **Settlements are expenses** with `kind = 'settlement'`.
- **Financial history is protected** by `ON DELETE RESTRICT`.
- **Splits must sum to the expense amount**, enforced by the app inside the same transaction.

## API

Contract: [api/contract.md](api/contract.md). Planned: REST under `/v1`, bearer-token auth via Google sign-in. Types are generated for the frontend with `npm run openapi`.

## Hosting (planned)

See [ADR 0002](decisions/0002-free-tier-hosting.md).

| Component | Target |
|---|---|
| Database | Neon free tier (about 0.5 GB, roughly 400k+ expenses) |
| API | Render free web service, deployed from a Dockerfile |
| Backups | Scheduled GitHub Actions `pg_dump` to Cloudflare R2 or Backblaze B2 |

## Current status and gaps
- [x] v1 handlers: auth, groups, expenses, balances
- [x] Google sign-in and bearer-token auth (plus dev login for local use)
- [x] Module layout, typed errors, `PORT`, graceful shutdown
- [x] Dockerfile, `scripts/render-setup.sh` + `scripts/deploy.sh`, CI tests
- [x] Integration tests against real Postgres
- [ ] First deploy to Render and Neon
- [ ] Backup workflow
- [ ] Group invites for users who haven't signed up
- [x] Group roles: only the creator or an admin can edit/delete expenses; only admins can remove others
- [x] Flow test suite; deploy script plus CI workflow
- [ ] Offline support in the client (local cache plus a sync queue), if needed
