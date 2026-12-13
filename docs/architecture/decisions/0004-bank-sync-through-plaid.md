# 0004. Bank sync through Plaid, with the access token kept on the device and rotated every sync

- **Status:** Accepted
- **Date:** 2026-12-13

## Context
We want to import each person's bank transactions into a private inbox, so the shared ones can be turned into group expenses with one tap.

**Requirements:**
- **No stored bank credential on the server.** A breach of the server or database must not expose bank access.
- **Old copies must die.** A copy of a credential that leaks (from a log, a backup or an old phone) should stop working quickly.
- **Presence is fine:** opening the app, or a Face ID prompt, for each sync is acceptable.
- **Real banks, low effort per sync,** for a handful of personal users.

**Options considered** (full comparison in [bank-sync/options.md](../bank-sync/options.md)):

| Option | Why not chosen |
|---|---|
| **Teller** | Free in development, but its tokens can't be rotated, and revoking then re-linking uses up a lifetime cap of 100 links. Production pricing is unpublished and needs business verification (KYB). |
| **SimpleFIN Bridge** | Flat $15/year per person and no business verification, but its Access URL is a single credential that is enough on its own, can't be rotated, and can only be revoked by hand on SimpleFIN's site. Data refreshes about daily. |
| **OFX/CSV upload** | No credential at all and free, but entirely manual. Kept as a fallback. |
| **Bank alert emails** (forwarding or Apps Script) | Free and close to real time, but depends on fragile per-bank parsers and alerts miss refunds and pending → posted changes. Reading Gmail from the server would need inbox-wide access. |
| **Apple FinanceKit** | No credential and on-device, but in the US it only covers Apple Card, Apple Cash and Apple Savings, and needs an Apple entitlement. |
| **Server-stored tokens** (any provider) | Rejected by the first requirement. |
| **A new bank link for every sync** (any provider) | No stored credential, but every provider charges or caps per link: Teller's 100 lifetime links, Plaid's 10 Trial links or monthly fee per link. |

## Decision
**Use Plaid.** It is the only provider whose API can rotate an access token for an existing bank link (`/item/access_token/invalidate`), and every Plaid call also needs our `client_id` and `secret`, which only the server holds.

- **Linking:** the server creates a `link_token` (`/link/token/create`); the app opens Plaid Link; the server exchanges the `public_token` (`/item/public_token/exchange`) and returns the `access_token` to the app **without storing it**.
- **Storage:** the app keeps the access token in the iOS Keychain / Android Keystore (`expo-secure-store`), this device only, readable only after Face ID / biometrics. Not backed up, not synced.
- **Sync** (`POST /v1/bank/sync`, token in a request header):
  1. The server calls `/transactions/sync` with the token and the item's saved cursor, and upserts the results into the user's inbox.
  2. The server rotates the token with `/item/access_token/invalidate` and returns the new one. The old token is dead from that moment.
  3. The app replaces its stored token, and the server forgets both.
- **What the server keeps:** the Plaid `item_id`, the `/transactions/sync` cursor, account names and last 4 digits, and the imported transactions. None of these give bank access.
- **Products:** `transactions` only. No Auth (account numbers), Identity or payments.
- **Removal:** unlinking, deleting the FareShare account, or 30 days without a sync calls `/item/remove`, which also ends Plaid's monthly fee for that link.
- **Plan:** start on Plaid's **Trial** (free, 10 production links for new teams; removing links does not free one). Move to pay-as-you-go if we outgrow it.
- **Fallback:** OFX/CSV upload into the same inbox, for banks Plaid can't reach or if Plaid access is lost.

## Consequences
- **A server or database breach exposes no bank access:** no tokens are stored, and Plaid calls need the server's secret as well.
- **A leaked token copy works only until the next sync.** The one live copy is on the phone, behind Face ID.
- **No background sync:** transactions arrive when the app syncs (on open and pull-to-refresh). Plaid's webhooks can at most prompt the app; the server can't act on them without a token.
- **Losing the token means linking the bank again,** which creates a new Plaid link and uses one of the Trial's 10. This happens on a lost or reset phone, or if the app fails to save a rotated token. The sync endpoint must make that window as small as possible (see [plaid.md](../bank-sync/plaid.md)).
- **Plaid approval is required** for production data (Trial application in the Plaid Dashboard). Development can proceed in the free Sandbox until then.
- **Costs beyond the Trial** are a monthly fee per linked bank, at prices shown only after Plaid approves production access.
- **Link needs the mobile app:** Plaid Link runs in `react-native-plaid-link-sdk`, which needs an Expo development build (not Expo Go).
- **Treat the token header like a password** in code review: it must never be logged, stored or echoed. A test checks that request logs don't contain it.
