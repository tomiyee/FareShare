# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## FareShare

Expense-splitting app. See [README.md](README.md) for the overview and [docs/](docs/) for architecture, ADRs and runbooks.

| Part | Where | Stack |
|---|---|---|
| API | `backend/` | Rust, Axum, SQLx, Postgres (Neon in prod), hosted on Render |
| Mobile app | `frontend/` | Expo / React Native, file-based routing in `frontend/app/` |
| Landing page | `site/` | React 19, Vite, TypeScript; GitHub Pages at https://fareshare.theng.dev |

## Commands

**Backend** (needs Docker Postgres: `cd backend && docker compose up -d db`)
```sh
cargo run                         # API on :3000, Swagger at /swagger; migrations run on startup
cargo test                        # unit + flow tests (each #[sqlx::test] gets a fresh DB)
cargo test --test flows <name>    # one flow test from backend/tests/flows.rs
cargo fmt -- --check && cargo clippy -- -D warnings   # what CI runs
```

**Frontend** (`cd frontend`)
```sh
npm run lint && npm run style-check
```

**Landing page** (`cd site`)
```sh
npm run dev      # local preview
npm run build    # type-check + build to site/dist
```

**API types:** with the server running, `npm run openapi` from the repo root regenerates `backend/openapi.json` and `frontend/api/types.ts`. Commit both whenever the API changes.

## Backend architecture
- `src/lib.rs` builds the router (`app(state)`) and the utoipa `ApiDoc`; handlers live in `src/routes/*`, each annotated with `#[utoipa::path]` so they appear in `openapi.json`.
- Auth: the app signs in with a Google ID token, which `src/auth.rs` verifies and exchanges for our own HS256 session JWT. Handlers take the `AuthUser` extractor to require a session.
- `src/access.rs` enforces the `allowed_emails` access list (exact email or `@domain`) when `RESTRICT_ACCESS=true`; `scripts/access.sh` manages it.

## Rules
- **Migrations:** add new ones with `sqlx migrate add <description>`. Never edit a migration that has been applied anywhere.
- **Secrets:** `backend/.env`, `.env.neon`, `.deploy.env` and `.neon` hold real credentials and are gitignored. Don't read them in full or commit them; `backend/.env.example` is the template.
- **Repo is public** (or about to be): never commit tokens, connection strings or personal data. Changes to `main` go through a squash-merged PR (a ruleset will enforce this once the repo is public).
- **CI is path-filtered:** backend checks run only for `backend/**`, frontend checks only for `frontend/**`.
- **Deploys:** backend deploys to Render on push to `main` touching `backend/**` (`.github/workflows/deploy.yml`, runbook `docs/runbooks/deploy.md`). The landing page deploys on push to `main` touching `site/**` (`.github/workflows/pages.yml`, setup in `docs/github-pages-godaddy.md`).
- **Visual style:** the app and the landing page follow the Spatial UI style guide in `docs/design/spatial-ui.md` (glass panels, dark backdrop, WCAG AA). Read it before any UI change.
- **Landing page copy** must only claim features the app actually has (e.g. splits are even or custom amounts; there are no percentage/share splits).

## Mobile testing
Jest (`npm run test:ci`), Maestro (`npm run e2e`), mobile-mcp and the WSL2 adb bridge (`scripts/adb-wsl.sh`) are described in `.claude/skills/mobile-testing/SKILL.md`.
