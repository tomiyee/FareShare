# Runbook: Deploy the Backend

A step-by-step guide to putting the API online, then keeping it updated.

| Piece | Service | Defined in |
|---|---|---|
| API (Docker image) | Render, free web service | `scripts/render-setup.sh`, `backend/Dockerfile` |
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

## First-time setup (about 15 minutes, mostly waiting for the build)

### Step 1: Push the code
Render builds from GitHub, not from your machine. Push your branch and open a PR; step 4 merges it.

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

### Step 4: Merge the backend into `main`
Render builds from `main`, so merge the backend PR first. The setup script checks this and stops if it isn't merged.

### Step 5: Get a Render API key (the only dashboard step)
1. Sign up at https://render.com. The repo is public, so Render doesn't need access to your GitHub account.
2. Go to **Account Settings → API Keys → Create API Key**.
3. Put the key in `backend/.deploy.env`, which is gitignored:
   ```sh
   echo 'RENDER_API_KEY=rnd_...' > backend/.deploy.env && chmod 600 backend/.deploy.env
   ```

### Step 6: Run the setup script
```sh
scripts/render-setup.sh --dry-run   # optional: show the service it would create (secrets masked)
scripts/render-setup.sh
```
The script uses the Render API to:
1. **Create the `fareshare-api` web service:** free plan, Docker, `rootDir: backend`, region `virginia` (next to Neon's us-east-1), health check `/health`. Auto-deploy is left at whatever Render has (on by default) and never changed by the script. If the service already exists, it updates it in place.
2. **Set the service's environment variables:**
   - `DATABASE_URL`, read from `backend/.env.neon`
   - `JWT_SECRET`: generated on first run, then kept on later runs
   - `GOOGLE_CLIENT_IDS`, empty unless set in the environment or in `.deploy.env`
   - `RUST_LOG`

   It never sets `DEV_AUTH`.
3. **Save the deploy credentials** (`RENDER_SERVICE_ID` and `API_URL`) to `backend/.deploy.env`.
4. **Store them in GitHub's `production` environment:** secrets `RENDER_API_KEY` and `RENDER_SERVICE_ID`, and variable `API_URL`. Secrets go to `gh` through stdin, never as command-line arguments.
5. **Wait for the first build and smoke-test it,** through `scripts/deploy.sh`. The first Rust build takes about 5–10 minutes.

The script is safe to re-run. Re-run it after changing service settings or env vars, e.g. to add Google client IDs:
```sh
GOOGLE_CLIENT_IDS=id1.apps.googleusercontent.com,id2... scripts/render-setup.sh
```
`--rotate-jwt` replaces `JWT_SECRET`, which signs everyone out.

To approve each deploy by hand, add yourself under **Required reviewers** in GitHub → Settings → Environments → `production`.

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
Re-run `scripts/render-setup.sh`. It's the source of truth for the service's settings and env vars. Edits made in the Render dashboard are overwritten on the next run.

## Rotating `JWT_SECRET`
Run `scripts/render-setup.sh --rotate-jwt`. All existing sessions become invalid, and users have to sign in again.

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
| `render-setup.sh` / `deploy.sh`: HTTP 401 from Render | Wrong or expired `RENDER_API_KEY`. The script prints Render's error message. |
| `render-setup.sh`: "several workspaces" | Set `RENDER_OWNER_ID` to one of the IDs it lists. |
| `render-setup.sh`: "merge the backend PR first" | `origin/main` doesn't contain `backend/Dockerfile` yet. |
| `deploy.sh`: "DEV_AUTH appears to be ENABLED" | Remove `DEV_AUTH` from the Render environment **immediately** and redeploy. |
| First request takes about 60 s | A free-tier cold start; expected (see below). |

## Pausing or tearing down
- **Pause:** in Render, go to the service → **Settings** → **Suspend**. Neon suspends on its own when idle. Neither costs anything while idle.
- **Delete:** first take a backup ([backup-and-restore.md](backup-and-restore.md)). Then delete the Render service and the Neon project.

## Free-tier caveats
- **Cold starts:** Render sleeps after about 15 minutes without traffic, so the next request takes 30–60 s. Neon also suspends when idle and adds about a second on wake-up.
- **Build time:** about 5–10 minutes per deploy for a Rust release build.
- **Limits change.** Check Render's and Neon's current free-tier terms before relying on them.
