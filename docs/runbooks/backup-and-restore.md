# Runbook: Backup and Restore

> **Status:** planned. The automated backup workflow does not exist yet. The manual steps below work against any Postgres.

## Manual backup
```sh
pg_dump --format=custom --no-owner "$DATABASE_URL" > fareshare-$(date +%F).dump
```

## Restore
Restore into an **empty** database. Never restore over production without taking a fresh dump first.
```sh
pg_restore --no-owner --clean --if-exists -d "$TARGET_DATABASE_URL" fareshare-YYYY-MM-DD.dump
```

## Verify a backup
Restore it into the local docker database and check row counts:
```sh
docker compose exec -T db psql -U fareshare fareshare \
  -c "select (select count(*) from expenses) as expenses, (select count(*) from splits) as splits;"
```

## Planned automation
A scheduled GitHub Actions workflow will run `pg_dump` against Neon and upload the dump to R2 or B2 with a retention policy. Neon's built-in point-in-time restore covers recent mistakes; the dumps are for disaster recovery.
