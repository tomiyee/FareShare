# Runbook: Deploy the Backend

A step-by-step guide to putting the API online, then keeping it updated.

| Piece | Service | Defined in |
|---|---|---|
| API | Render, free web service that builds `backend/Dockerfile` from the private repo | `scripts/render-setup.sh`, `backend/Dockerfile` |
| Database | Neon, free Postgres | — (you create it in step 2) |
| Deploys | GitHub Actions + `scripts/deploy.sh` | `.github/workflows/deploy.yml` |

Why these services: [ADR 0002](../architecture/decisions/0002-free-tier-hosting.md). Why Render builds from the private repo: [ADR 0003](../architecture/decisions/0003-render-builds-from-private-repo.md). In short, nothing is public and there's no GitHub token to manage; Render reaches the repo through its GitHub App.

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

## First-time setup (about 15 minutes)

### Step 1: Push the code
Render builds from `main` on GitHub. Push your branch and open a PR; step 4 merges it.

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
- **Later:** create the IDs in Google Cloud Console → APIs & Services → Credentials → **Create OAuth client ID**, one per platform. Then re-run the setup script with them (see step 7).

### Step 4: Merge into `main`
Merging runs **Deploy Backend**. Its tests run, and its deploy job is **skipped** until step 7 has set things up.

### Step 5: Let Render read the repo (GitHub App, no token)
1. Sign up at https://render.com.
2. Go to **Account Settings → Git → Connect GitHub**. This installs Render's GitHub App.
3. When GitHub asks which repositories to give access to, choose **Only select repositories → FareShare**.

You can change or revoke this later in GitHub → Settings → Applications → Render.

### Step 6: Get a Render API key
1. In Render, go to **Account Settings → API Keys → Create API Key**.
2. Put the key in `backend/.deploy.env`, which is gitignored:
   ```sh
   echo 'RENDER_API_KEY=rnd_...' > backend/.deploy.env && chmod 600 backend/.deploy.env
   ```

### Step 7: Run the setup script
```sh
scripts/render-setup.sh --dry-run   # optional: show the service it would create (secrets masked)
scripts/render-setup.sh
```
The script first checks that `origin/main` contains the backend. It then uses the Render API to:
1. **Create the `fareshare-api` web service:** free plan, **builds `backend/Dockerfile` from `tomiyee/FareShare@main`**, region `virginia` (next to Neon's us-east-1), health check `/health`. Auto-deploy is set to **off** when the service is created, because CI triggers each deploy after the tests pass; later runs never change that setting. If the service already exists, it updates it in place.
2. **Set the service's environment variables:**
   - `DATABASE_URL`, read from `backend/.env.neon`
   - `JWT_SECRET`: generated on first run, then kept on later runs
   - `GOOGLE_CLIENT_IDS`, empty unless set in the environment or in `.deploy.env`
   - `RUST_LOG`

   It never sets `DEV_AUTH`.
3. **Save the deploy credentials** (`RENDER_SERVICE_ID` and `API_URL`) to `backend/.deploy.env`.
4. **Store them in GitHub:** secrets `RENDER_API_KEY` and `RENDER_SERVICE_ID` in the `production` environment, and a repo-level variable `API_URL`. Setting `API_URL` is what turns on the workflow's deploy job. Secrets go to `gh` through stdin, never as command-line arguments.
5. **Wait for the first build and deploy, then smoke-test it,** through `scripts/deploy.sh`. The first build is cold, so it takes several minutes; later code-only builds reuse the cached dependency layer.

It also sets `RESTRICT_ACCESS=true`, so only accounts on the access list can sign in. See step 8.

The script is safe to re-run. Re-run it after changing service settings or env vars, e.g. to add Google client IDs:
```sh
GOOGLE_CLIENT_IDS=id1.apps.googleusercontent.com,id2... scripts/render-setup.sh
```
`--rotate-jwt` replaces `JWT_SECRET`, which signs everyone out.

To approve each deploy by hand, add yourself under **Required reviewers** in GitHub → Settings → Environments → `production`.

### Step 8: Add yourself to the access list
```sh
scripts/access.sh add you@gmail.com "me"
scripts/access.sh list
```
Changes take effect immediately, with no redeploy. Removing an entry (`scripts/access.sh remove <email>`) blocks that account on its next request. `add @example.com` allows a whole domain. The script talks to Neon directly, using `DATABASE_URL` from `backend/.env.neon` with full certificate verification, and needs `psql`. The table exists once a version with its migration has been deployed.

---

## Routine deploys

`scripts/deploy.sh` does the same thing wherever it runs:
1. Unless you pass `--skip-checks`, it runs fmt, clippy and the tests.
2. It tells Render to build and deploy one exact commit, which must be pushed. It asks Render to keep its Docker layer cache; `CLEAR_CACHE=1` forces a clean build.
3. It waits until that deploy is `live`, printing the elapsed time, and fails on any build or deploy error.
4. It smoke-tests the result: `/health` responds, unauthenticated requests get a 401, and `DEV_AUTH` is off.

### Automatically, on merge (normal path)
Merging a PR into `main` that changes `backend/**` runs `.github/workflows/deploy.yml`:
1. **Tests:** fmt, clippy and the tests.
2. **Deploy to Render:** `scripts/deploy.sh --skip-checks`, which has Render build that commit and deploy it.

To see the result, open GitHub → **Actions** → the run. A red run means production was left unchanged or (if the smoke test failed) needs attention; see Troubleshooting.

### Manually, from GitHub
Go to **Actions** → **Deploy Backend** → **Run workflow**.

### Manually, from your machine
```sh
set -a; . backend/.deploy.env; set +a
(cd backend && docker compose up -d db)   # the checks need the local db
scripts/deploy.sh                         # check, then deploy origin/main
scripts/deploy.sh --skip-checks           # same, without checks
DEPLOY_COMMIT=<sha> scripts/deploy.sh --skip-checks   # deploy a specific pushed commit
```
Render builds from GitHub, so only pushed commits can be deployed. Local changes never are.

---

## Rollback
- **Code:** redeploy a known-good commit with `DEPLOY_COMMIT=<good sha> scripts/deploy.sh --skip-checks`. Render rebuilds it, reusing cached layers where it can. Alternatively, in Render go to the service → **Events** → choose an earlier deploy → **Rollback**.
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
| Render build fails while compiling `utoipa-swagger-ui` | The Swagger UI download failed. Re-run the deploy. |
| Odd build failures that a clean build might fix | `CLEAR_CACHE=1 scripts/deploy.sh --skip-checks` |
| `render-setup.sh`: Render can't access the repo | Install Render's GitHub App for FareShare (step 5). |
| `deploy.sh`: "commit ... is not on any remote branch" | Push the commit first. |
| Deploy job shows as **skipped** | `API_URL` isn't set yet; run `scripts/render-setup.sh`. |
| `render-setup.sh`: "isn't a Docker build-from-Git service" | A differently configured service with that name exists. Delete it in the dashboard and re-run. |
| Logs show `invalid config: JWT_SECRET ...` | The variable is missing or shorter than 32 characters. |
| `failed to connect to Postgres` | Wrong `DATABASE_URL`, or it's missing `sslmode=verify-full`. Test it with `docker run --rm postgres:17 psql "<url>" -c 'select 1'`. |
| `ignoring unrecognized connect parameter key=channel_binding` | Harmless, but remove `channel_binding=require` from the URL. |
| `slow_acquire_threshold` warning at startup | Neon waking from idle (about 2 s). Expected. |
| `failed to run database migrations` / `VersionMissing` | The database is ahead of this binary. You deployed an older commit after a migration; see Rollback. |
| `render-setup.sh` / `deploy.sh`: HTTP 401 from Render | Wrong or expired `RENDER_API_KEY`. The script prints Render's error message. |
| `render-setup.sh`: "several workspaces" | Set `RENDER_OWNER_ID` to one of the IDs it lists. |
| Sign-in returns 403 `forbidden` | The account isn't on the access list: `scripts/access.sh add <email>`. |
| `access.sh`: "allowed_emails doesn't exist" | Deploy the version that adds the migration first. |
| `deploy.sh`: "DEV_AUTH appears to be ENABLED" | Remove `DEV_AUTH` from the Render environment **immediately** and redeploy. |
| First request takes about 60 s | A free-tier cold start; expected (see below). |

## Pausing or tearing down
- **Pause:** in Render, go to the service → **Settings** → **Suspend**. Neon suspends on its own when idle. Neither costs anything while idle.
- **Delete:** first take a backup ([backup-and-restore.md](backup-and-restore.md)). Then delete the Render service and the Neon project.

## Free-tier caveats
- **Cold starts:** Render sleeps after about 15 minutes without traffic, so the next request takes 30–60 s. Neon also suspends when idle and adds about a second on wake-up.
- **Render build minutes:** each deploy uses some of the monthly free allowance (check Render's current number). Cold builds take several minutes, and code-only builds with a warm cache take far less. Without a payment method on Render, running out pauses builds instead of billing.
- **GitHub Actions minutes:** a private repo gets about 2,000 a month on the free plan (check current numbers). The test job takes a few minutes.
- **Limits change.** Check Render's and Neon's current free-tier terms before relying on them.
