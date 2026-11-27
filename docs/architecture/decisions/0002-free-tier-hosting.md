# 0002. Free-tier hosting (Neon + Render)

- **Status:** Proposed
- **Date:** 2026-11-27

## Context
FareShare is expected to have friend-group scale usage, and we want hosting to cost nothing. Free tiers change often, so recheck the limits before relying on them.

## Decision
- **Database:** Neon free Postgres.
- **API:** Render free web service, deployed from a Dockerfile.
- **Backups:** a scheduled GitHub Actions `pg_dump`, stored in Cloudflare R2 or Backblaze B2 (both have about 10 GB free).

Alternative: run everything on one Oracle Cloud Always Free VM with docker-compose. This avoids cold starts but needs more setup and maintenance.

## Consequences
- **Storage:** about 0.5 GB. At roughly 1 KB per expense including splits and indexes, that is about 400k expenses, which is decades at friend-group scale.
- **Cold starts:** Render sleeps after about 15 minutes idle, so the first request takes 30–60 s. Neon also scales to zero.
- **Code changes required:** read `PORT` from the environment, and add `?sslmode=require` to `DATABASE_URL`.
- **Binary files** must go to object storage, never into Postgres.
