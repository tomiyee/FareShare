# Runbook: Testing

All tests run with `cargo test`, locally and in CI. They need the local Docker Postgres.

| Layer | Where | What it covers |
|---|---|---|
| Unit | `#[cfg(test)]` modules in `src/`, e.g. `routes/expenses.rs` | Pure logic: split validation, pagination cursors |
| Flow | `tests/flows.rs`, with the client in `tests/common/mod.rs` | Whole user journeys through the full router (auth, routing, JSON, SQL): expenses, failed then corrected entries, settling up, members leaving or blocked, permissions, isolation, pagination |

Flow tests send requests straight into the router, with no network. Real-HTTP checks happen only at deploy time: `scripts/deploy.sh` smoke-tests the deployed service. See [deploy.md](deploy.md).

## Run
```sh
cd backend
docker compose up -d db
cargo test                          # everything
cargo test --test flows lifecycle   # one flow by name
cargo test -- --nocapture           # show printed output
```
- **Isolation:** each `#[sqlx::test]` gets its own fresh database with migrations applied, which is deleted afterwards. Your dev data isn't touched.
- **Never point `DATABASE_URL` in `backend/.env` at Neon.** The tests would create their throwaway databases there.

## Lint, as CI runs it
```sh
cargo fmt -- --check && cargo clippy --all-targets -- -D warnings
```

## Results in CI
- **On a PR:** the **Backend Checks** result appears at the bottom of the PR page.
- **For any run:** open **Actions** → the run → the job, and expand the test step. You'll see the same `ok` / `FAILED` lines as locally.

## Writing a new flow
Add a `#[sqlx::test] async fn my_flow(db: PgPool)` to `tests/flows.rs` and start it with `let api = Api::new(db);`. Then use the helpers:
- `api.user("name")` creates a logged-in user.
- `api.group(&owner, &[&a, &b])` creates a group with those members.
- `expense(...)` and `settlement(...)` build request bodies.
- `api.balances(...)` returns net balances. It also asserts that the group nets to zero.
- `.expect(StatusCode::X)` and `.expect_error(StatusCode::X, "code")` check responses.

Assert on error `code`s, not on messages.

## Testing by hand
Run `cargo run` with `DEV_AUTH=true` in `.env`, then:
```sh
TOKEN=$(curl -s -XPOST localhost:3000/v1/auth/dev -H 'content-type: application/json' \
  -d '{"email":"alice@example.com","name":"Alice"}' | jq -r .token)
curl -s localhost:3000/v1/groups -H "authorization: Bearer $TOKEN"
```
In Swagger UI at http://localhost:3000/swagger, click **Authorize** and paste the token.
