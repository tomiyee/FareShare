# Runbook: Deploy the Backend

A step-by-step guide to putting the API online, then keeping it updated.

| Piece | Service | Defined in |
|---|---|---|
| API (Docker image) | Render, free web service | `render.yaml`, `backend/Dockerfile` |
| Database | Neon, free Postgres | — (you create it in step 2) |
| Deploy automation | GitHub Actions + `scripts/deploy.sh` | `.github/workflows/deploy.yml` |

Why these services: [ADR 0002](../architecture/decisions/0002-free-tier-hosting.md).

Migrations run automatically when the server starts, so deploying the code also migrates the database.

---

## Do you need to deploy yet?

Probably not. Until a client app exists, a deployed API has no users:
- **Production logins go through Google**, and only a client app can obtain a Google ID token.
- **`DEV_AUTH` is off in production**, so the only thing you could do with the deployed API is hit `/health`.
- **All backend work can be tested locally.** See [testing.md](testing.md).

Deploy when either of these happens:
- a client needs a public URL to talk to, or
- you want to test cold starts and other hosting behaviour.

None of the steps below are needed before then.

---

## First-time setup (about 30 minutes)

### Step 1: Push the code
Render builds from GitHub, not from your machine. Make sure `main` on GitHub contains `render.yaml` and `backend/`.

### Step 2: Create the database (Neon)
**Status: done.**
- **Project:** `round-hall-58611318` (org `org-mute-recipe-49383805`), in region `us-east-1`.
- **Database:** `neondb` on the `production` branch.
- **Schema:** migrations are applied.
- **Link:** `backend/` is linked to the project via `backend/.neon` and `backend/neon.ts`.

The connection string to use is in the gitignored file `backend/.env.neon`. To print it again:
```sh
cd backend
neon connection-string production --pooled
```
Then edit the result in two ways before using it:
- **Change `sslmode=require` to `sslmode=verify-full`.** `require` encrypts the connection but doesn't check Neon's certificate.
- **Remove `channel_binding=require`.** SQLx doesn't support it and logs a warning.

Watch out for `neon init` and `neon deploy`: they write the Neon `DATABASE_URL` into `backend/.env`. That file must keep pointing at the local Docker database, or `cargo test` would create its throwaway databases on Neon. If it happens, restore the local value from `.env.example`.


### Step 3: Google sign-in client IDs (optional for now)
`GOOGLE_CLIENT_IDS` lists the OAuth clients whose ID tokens the API accepts.
- **Until a client app exists:** leave it empty. Google login responds with an error, and everything else works.
- **Later:** create the IDs in Google Cloud Console → APIs & Services → Credentials → **Create OAuth client ID**, one per platform. Add them comma-separated in Render (step 4) and redeploy.

### Step 4: Create the API service (Render)
1. Sign up at https://render.com using your GitHub account.
2. Go to Dashboard → **New** → **Blueprint**, pick this repo, then click **Apply**. Render reads `render.yaml` and creates the `fareshare-api` web service.
3. When prompted for environment variables, enter:

   | Variable | Value |
   |---|---|
   | `DATABASE_URL` | `DATABASE_URL` from `backend/.env.neon` (pooled, `sslmode=verify-full`) |
   | `GOOGLE_CLIENT_IDS` | Empty for now (see step 3) |
   | `JWT_SECRET` | Leave it; Render generates it |

   **Never add `DEV_AUTH`.** It lets anyone log in as anyone. The deploy script fails if it detects `DEV_AUTH`.
4. Render runs the first build automatically. A Rust release build takes about 5–10 minutes on the free tier. Follow it under the service → **Logs**. It's done when you see:
   ```
   listening on http://0.0.0.0:10000 (Swagger UI at /swagger)
   ```
5. Check the service is up:
   ```sh
   API_URL=https://fareshare-api.onrender.com     # your URL is shown at the top of the service page
   curl $API_URL/health                            # -> ok
   curl -i $API_URL/v1/groups                      # -> 401 (auth is enforced)
   ```
   Swagger UI is at `$API_URL/swagger`.

### Step 5: Enable scripted deploys
After the first build, deploys don't happen automatically: `render.yaml` sets `autoDeploy: false`, so every deploy goes through `scripts/deploy.sh`, which verifies the result. The script needs three values:

| Name | Where to get it |
|---|---|
| `RENDER_API_KEY` | Render → Account Settings → **API Keys** → Create API Key |
| `RENDER_SERVICE_ID` | The `srv-…` part of the service's dashboard URL |
| `API_URL` | The service URL from step 4 |

**For CI:** in GitHub, go to repo **Settings → Environments → New environment**, name it `production`, and add:
- secret `RENDER_API_KEY`
- secret `RENDER_SERVICE_ID`
- variable `API_URL`

To approve each deploy by hand, add yourself under **Required reviewers** in that environment.

**For your machine:** put the values in a gitignored file:
```sh
cat > backend/.deploy.env <<'EOF'
RENDER_API_KEY=rnd_...
RENDER_SERVICE_ID=srv-...
API_URL=https://fareshare-api.onrender.com
EOF
```

### Step 6: Do a test deploy
Use GitHub → **Actions** → **Deploy Backend** → **Run workflow** on `main`, or run it locally (next section). A green run means the whole pipeline works.

---

## Routine deploys

`scripts/deploy.sh` does the same thing wherever it runs:
1. Unless you pass `--skip-checks`, it runs fmt, clippy and the tests.
2. It triggers a Render deploy of one exact commit, which must already be pushed.
3. It waits until that deploy is `live`, and fails on any build or deploy error.
4. It smoke-tests the result: `/health` responds, unauthenticated requests get a 401, and `DEV_AUTH` is off.

### Automatically, on merge (normal path)
Merging a PR into `main` that changes `backend/**` runs `.github/workflows/deploy.yml`:
1. fmt, clippy and the tests
2. `scripts/deploy.sh --skip-checks`

To see the result, open GitHub → **Actions** → the run. A red run means production was left unchanged or (if the smoke test failed) needs attention; see Troubleshooting.

### Manually, from GitHub
Go to **Actions** → **Deploy Backend** → **Run workflow**.

### Manually, from your machine
```sh
set -a; . backend/.deploy.env; set +a
(cd backend && docker compose up -d db)   # the checks need the local db
scripts/deploy.sh                         # check, then deploy HEAD
scripts/deploy.sh --skip-checks           # deploy HEAD without checks
DEPLOY_COMMIT=<sha> scripts/deploy.sh --skip-checks   # deploy a specific commit
```
The script refuses to deploy a commit that isn't on GitHub. It warns if `backend/` has uncommitted changes, because those won't be included.

---

## Rollback
- **Code:** redeploy a known-good commit with `DEPLOY_COMMIT=<good sha> scripts/deploy.sh --skip-checks`. Alternatively, in Render go to the service → **Events** → choose an earlier deploy → **Rollback**.
- **Schema:** migrations are forward-only. An older binary **refuses to start** if the database has a migration it doesn't know about. So if the bad deploy added a migration:
  1. Prefer fixing forward with a new commit and migration.
  2. If data was damaged, restore from Neon (project → **Branches** → **Restore** to a point in time) or from a dump; see [backup-and-restore.md](backup-and-restore.md).

## Changing configuration
In Render, go to the service → **Environment**, edit the value, then click **Save, rebuild, and deploy**.

## Rotating `JWT_SECRET`
Change it as described under Changing configuration. All existing sessions become invalid, and users have to sign in again.

## Troubleshooting

| Symptom | Likely cause / fix |
|---|---|
| Build fails while compiling `utoipa-swagger-ui` | The Swagger UI download failed. Retry the deploy. |
| Logs show `invalid config: JWT_SECRET ...` | The variable is missing or shorter than 32 characters. |
| `failed to connect to Postgres` | Wrong `DATABASE_URL`, or it's missing `sslmode=verify-full`. Test it with `docker run --rm postgres:17 psql "<url>" -c 'select 1'`. |
| `ignoring unrecognized connect parameter key=channel_binding` | Harmless, but remove `channel_binding=require` from the URL. |
| `slow_acquire_threshold` warning at startup | Neon waking from idle (about 2 s). Expected. |
| `failed to run database migrations` / `VersionMissing` | The database is ahead of this binary. You deployed an older commit after a migration; see Rollback. |
| `deploy.sh`: "commit ... is not on any remote branch" | Push the commit first. |
| `deploy.sh`: 401/403 from `api.render.com` | Wrong or expired `RENDER_API_KEY`, or the wrong `RENDER_SERVICE_ID`. |
| `deploy.sh`: "DEV_AUTH appears to be ENABLED" | Remove `DEV_AUTH` from the Render environment **immediately** and redeploy. |
| First request takes about 60 s | A free-tier cold start; expected (see below). |

## Pausing or tearing down
- **Pause:** in Render, go to the service → **Settings** → **Suspend**. Neon suspends on its own when idle. Neither costs anything while idle.
- **Delete:** first take a backup ([backup-and-restore.md](backup-and-restore.md)). Then delete the Render service and the Neon project.

## Free-tier caveats
- **Cold starts:** Render sleeps after about 15 minutes without traffic, so the next request takes 30–60 s. Neon also suspends when idle and adds about a second on wake-up.
- **Build time:** about 5–10 minutes per deploy for a Rust release build.
- **Limits change.** Check Render's and Neon's current free-tier terms before relying on them.
