# FareShare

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

## Rules
- **Migrations:** add new ones with `sqlx migrate add <description>`. Never edit a migration that has been applied anywhere.
- **Secrets:** `backend/.env`, `.env.neon`, `.deploy.env` and `.neon` hold real credentials and are gitignored. Don't read them in full or commit them; `backend/.env.example` is the template.
- **Repo is public** (or about to be): never commit tokens, connection strings or personal data. Changes to `main` go through a squash-merged PR (a ruleset will enforce this once the repo is public).
- **CI is path-filtered:** backend checks run only for `backend/**`, frontend checks only for `frontend/**`.
- **Deploys:** backend deploys to Render on push to `main` touching `backend/**` (`.github/workflows/deploy.yml`, runbook `docs/runbooks/deploy.md`). The landing page deploys on push to `main` touching `site/**` (`.github/workflows/pages.yml`, setup in `docs/github-pages-godaddy.md`).
- **Landing page copy** must only claim features the app actually has (e.g. splits are even or custom amounts; there are no percentage/share splits).
