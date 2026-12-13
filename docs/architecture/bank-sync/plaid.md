# Bank Sync: Plaid Integration

How FareShare imports bank transactions through Plaid. Why Plaid, and why the token lives on the phone: [ADR 0004](../decisions/0004-bank-sync-through-plaid.md). Other providers we compared: [options.md](options.md).

**Status:** designed, not built yet. Plaid facts below come from Plaid's docs as read on 2026-11-29; recheck the ones marked *verify* before building.

## Principles
- **The server never stores an access token.** It receives one per request, uses it, and forgets it.
- **The phone holds only the latest token,** behind Face ID, and every sync replaces it.
- **Bank transactions are private.** Only their owner sees their inbox. A transaction reaches a group only when its owner turns it into an expense.
- **Read-only:** we request the `transactions` product only.

## Flows

### Linking a bank
```
App                                FareShare API                           Plaid
 │ "Link a bank" ───────────────▶ POST /v1/bank/link-token ──────────────▶ /link/token/create
 │ ◀──────────── link_token ──────┘                                          (products: transactions)
 │ opens Plaid Link; the bank login happens inside Plaid
 │ public_token ────────────────▶ POST /v1/bank/items ───────────────────▶ /item/public_token/exchange
 │                                 saves item_id, institution, accounts      /accounts/get
 │ ◀──────────── access_token ────┘ (not stored)
 │ saves the token: Keychain, this device only, Face ID
 │ then runs a first sync
```

### Syncing
```
App                                FareShare API                           Plaid
 │ Face ID → reads token
 │ POST /v1/bank/items/{id}/sync ▶ 1. /transactions/sync (saved cursor) ──▶ added / modified / removed
 │   header: Plaid-Access-Token     2. upsert into the inbox, save cursor
 │                                  3. /item/access_token/invalidate ─────▶ new token; old one dead
 │ ◀──────────── new token ────────┘ (not stored)
 │ replaces the stored token
```
- **When:** on app open (at most every few hours) and on pull-to-refresh.
- **Paging:** `/transactions/sync` returns pages with `has_more`; loop until it's false, then save the final cursor. If Plaid reports that the data changed mid-pagination, restart from the cursor saved before the loop.
- **Rotation last:** rotate only after the sync succeeds, so a failed sync never leaves the phone with a dead token.

### Unlinking and cleanup
- **Unlink:** `DELETE /v1/bank/items/{id}` with the token → `/item/remove`, then delete the item's data except transactions already turned into expenses. The app deletes its token.
- **Account deletion:** the app unlinks every item before calling `DELETE /v1/me`.
- **Idle links:** an item with no sync for 30 days is flagged. The app removes it on next open; items whose token was lost show "Re-link needed".
- **Lost phone:** the token is gone; link the bank again (this uses a new Trial link). The old item stays at Plaid until removed through the Plaid Dashboard, so the runbook should cover that.

## Losing a rotated token
The risky moment is between Plaid issuing the new token and the phone saving it. If the response is lost, the phone holds a dead token and the bank must be linked again.

Mitigations:
1. **Rotate last,** after all sync work is committed.
2. **Nothing after rotation:** the new token goes back in the same response that confirms the sync, so the risky window is a single network response. The server can't resend it later, because it never stored it.
3. **Save before using:** the app writes the new token to the Keychain before doing anything else with the response.
4. **Fallback:** if a token is rejected (`ITEM_NOT_FOUND` / `INVALID_ACCESS_TOKEN`), the app offers to re-link.

## Data model

| Table | Columns | Notes |
|---|---|---|
| `bank_items` | `id`, `user_id`, `plaid_item_id` (unique), `institution_name`, `sync_cursor`, `last_synced_at`, `status` (`ok` / `relink_needed` / `removed`), `created_at` | No token column, by design |
| `bank_accounts` | `id`, `item_id`, `plaid_account_id` (unique), `name`, `mask` (last 4), `type`, `currency` | No full account numbers |
| `bank_transactions` | `id`, `user_id`, `account_id`, `source` (`plaid` / `file`), `external_id`, `date`, `amount_cents`, `currency`, `merchant`, `description`, `pending`, `expense_id` (nullable, unique), `dismissed`, `removed_at` | Unique `(source, external_id)`. `source='file'` is the OFX/CSV fallback |

Applying `/transactions/sync` results:
- **added:** insert; if a pending transaction with the same ID exists, update it.
- **modified:** update amount, date, merchant and `pending`.
- **removed:** set `removed_at`. If it was already turned into an expense, keep it and flag the expense for review.
- **Pending → posted:** Plaid sends the posted transaction with `pending_transaction_id`; link it to the pending row (and to its expense, if any) instead of creating a second inbox entry.
- **Amounts:** Plaid reports money leaving the account as positive; store purchases as positive cents.

## API

| Method | Path | Description |
|---|---|---|
| POST | `/v1/bank/link-token` | Creates a Plaid `link_token` for the caller (`client_user_id` = FareShare user id) |
| POST | `/v1/bank/items` | Takes `{ public_token }`. Exchanges it, saves the item and accounts, returns `{ item, access_token }`. The token is not stored. |
| GET | `/v1/bank/items` | The caller's linked banks, with status and `last_synced_at` |
| POST | `/v1/bank/items/{id}/sync` | Header `Plaid-Access-Token`. Syncs, rotates, returns `{ added, modified, removed, access_token }` |
| DELETE | `/v1/bank/items/{id}` | Header `Plaid-Access-Token` (optional if lost). Removes the item at Plaid when the token is given, and locally either way |
| GET | `/v1/bank/transactions?status=new` | The caller's inbox |
| POST | `/v1/bank/transactions/{id}/dismiss` | Hides a transaction that isn't shared |
| POST | `/v1/groups/{id}/expenses` | Existing endpoint, plus an optional `bank_transaction_id` that links the expense to the inbox entry |

Every bank endpoint checks that the item or transaction belongs to the caller (404 otherwise).

## Configuration

| Variable | Notes |
|---|---|
| `PLAID_CLIENT_ID` | From the Plaid Dashboard |
| `PLAID_SECRET` | Per environment. Server only, never in the app |
| `PLAID_ENV` | `sandbox` or `production` |

Set them through `scripts/render-setup.sh` like the other secrets.

## Security checklist
- [ ] `Plaid-Access-Token` header excluded from request logs and errors; a test asserts it never appears in captured logs.
- [ ] No token column in any table; a test asserts no response from the server echoes a token except link and sync.
- [ ] Keychain item uses `WHEN_UNLOCKED_THIS_DEVICE_ONLY` with biometric access control.
- [ ] `PLAID_SECRET` only in Render env vars and the gitignored `backend/.deploy.env`.
- [ ] Only the `transactions` product is requested.
- [ ] Rate limit on sync per user (e.g. 10 per hour).
- [ ] Audit log row per sync and link: user, item, time, counts. Never the token.

## Plaid plans and approval
| Environment | Data | Cost | Notes |
|---|---|---|---|
| Sandbox | Fake banks (`user_good` / `pass_good`) | Free | Build and test everything here first |
| Trial | Real banks, **10 links ever** (removing one doesn't free it) | Free | Apply through the Plaid Dashboard; for new US/Canada teams |
| Pay-as-you-go | Real banks | Monthly fee per link while a valid token exists, not prorated | Prices shown after production approval |

Ending a link's fee requires `/item/remove`.

## Mobile app
- `react-native-plaid-link-sdk` opens Link. It needs an Expo **development build**, not Expo Go.
- OAuth banks (e.g. Chase) redirect back to the app, so register a redirect URI / universal link in the Plaid Dashboard.
- Token storage: `expo-secure-store` with `requireAuthentication: true`.

## Open questions (*verify*)
- **Rotation endpoint:** confirm `/item/access_token/invalidate` is still supported, returns a working new token, and doesn't count as a new link or charge.
- **Trial eligibility:** whether a personal project is accepted for the Trial or production.
- **History on first sync:** how many days `/transactions/sync` returns on a new item (Plaid lets you request up to 730 days at link time via `transactions.days_requested`).
- **Webhooks:** whether to register `SYNC_UPDATES_AVAILABLE` only to send the app a push notification prompting a sync.

## Build order
1. Inbox tables and endpoints, with tests (no Plaid yet).
2. Plaid Sandbox: link token, exchange, sync with rotation, unlink; tests against a mocked Plaid client.
3. Mobile Link flow and secure storage, in the Expo development build.
4. Apply for the Plaid Trial; link real banks.
5. OFX/CSV upload into the same inbox, as the fallback.
