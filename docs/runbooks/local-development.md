# Runbook: Local Development

## Prerequisites
- Rust (stable): https://www.rust-lang.org/tools/install
- Docker with Compose

## Start the database
```sh
cd backend
cp .env.example .env        # first time only
docker compose up -d db
```

## Run the API
```sh
cargo run
```
Migrations in `backend/migrations/` run automatically on startup. The API is then available at http://localhost:3000, with Swagger UI at http://localhost:3000/swagger.

For tests, dev login and manual API calls, see [testing.md](testing.md).

## Regenerate the OpenAPI spec and frontend types
With the server running, from the repo root:
```sh
npm run openapi     # writes backend/openapi.json and frontend/api/types.ts
```
Commit both files whenever the API changes.

## Add a migration
```sh
cargo install sqlx-cli --no-default-features --features rustls,postgres   # first time only
sqlx migrate add <description>
```
Never edit a migration that has already been applied anywhere; add a new one instead.

## Reset the local database
This deletes all local data.
```sh
docker compose down -v && docker compose up -d db
```

## Connect with psql
```sh
docker compose exec db psql -U fareshare fareshare
```
