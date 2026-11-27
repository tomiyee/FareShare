# 0001. Client-server over peer-to-peer

- **Status:** Accepted
- **Date:** 2026-11-27

## Context
We considered syncing ledgers directly between users' devices (peer-to-peer) instead of running a central server. The main requirement was that data gets backed up occasionally.

## Decision
Use a central REST API with one Postgres database as the source of truth.

## Consequences
- **Phones are often offline.** With P2P, changes would wait until the other phone came online, which in practice requires a relay server anyway.
- **Money invariants hold.** "Splits sum to the total" is enforced in a single database transaction, instead of being merged across devices with conflict-resolution logic such as CRDTs.
- **Auth stays simple.** Google sign-in plus a group-membership check replaces a peer-to-peer trust model.
- **Backups are easy.** There is one database to dump.
- **Cost:** we have to host something. Free tiers cover it; see ADR 0002.
- **Offline use** can still be added later with a client-side cache and a sync queue, without giving up the central server.
