# Bank Sync: Options

How FareShare could import bank transactions into each person's private inbox, so the shared ones can be turned into group expenses. This page keeps the comparisons we made while deciding. Prices and limits were checked on 2026-11-29 and change often.

> **Decision: Plaid**, with the access token kept on the phone and rotated every sync. See [ADR 0004](../decisions/0004-bank-sync-through-plaid.md) for the decision and [plaid.md](plaid.md) for the integration design. OFX/CSV upload stays as the fallback.

**Requirements we weighed:**
- **Credentials:** FareShare's server never stores a bank credential.
- **Leaks:** a leaked copy of a credential should stop working quickly.
- **Presence:** being present (opening the app, Face ID, or a bank login) for each sync is acceptable.
- **Cost and verification:** ideally no charge per sync and no business verification. Plaid needs an application and is paid beyond its Trial; we accepted that in exchange for token rotation.

## Sources compared

| Source | Credential, and where it lives | Cost | Business verification | Freshness | Duplicate detection | Verdict |
|---|---|---|---|---|---|---|
| **OFX/QFX upload** | None | Free | No | Whenever you download | Exact (account + `FITID`) | Fits; manual |
| **CSV upload** | None | Free | No | Whenever you download | Matching (date, amount, description) | Fits; a column mapping per bank |
| **Alert emails, forwarded** (Gmail filter → Cloudflare Email Routing → Worker → API) | A private inbound address (leaking it only allows junk inserts) | Free (needs a domain) | No | Near real time | Email Message-ID, then matching | Fits; parsers can break |
| **Alert emails, via Apps Script** (runs in your Google account) | A FareShare token that can only add to your inbox, kept in the script | Free | No | Hourly | Email Message-ID, then matching | Fits; no domain needed |
| Alert emails via the Gmail API on the server | A refresh token for your **whole inbox** | Free | No (Testing mode; tokens expire after 7 days) | Hourly | Email Message-ID | Rejected: inbox-wide access |
| **SimpleFIN**, one setup token per import | Used once, never stored; you disable it on SimpleFIN's site | $15/yr per person, flat | No | Daily | Matching (SimpleFIN IDs, if stable) | Fits, if disabled tokens don't count toward the "25 apps" limit |
| **Teller** (development) | A long-lived token per bank link (see below) | Free; 100 links ever | Development: no. Production: yes | Real time | Teller IDs | A new login every sync uses up the 100 links |
| **Plaid** ✅ | A long-lived token, kept on the phone and **rotated every sync** (`/item/access_token/invalidate`); useless without the server's `client_id` + `secret` | Trial: 10 links ever, free. Pay-as-you-go: monthly fee per link | An application (Trial form in the Plaid Dashboard) | On each sync (no background sync) | Plaid IDs + `/transactions/sync` cursor | **Chosen.** Only provider with API rotation; costs and approval accepted |
| **Apple FinanceKit** | None; iOS permission on the phone | Free (Apple Developer Program) | Entitlement request to Apple | Real time | FinanceKit IDs | Apple-issued accounts only; see below |

### Why banks don't email OFX/CSV
Most banks send transaction **alerts** (amount, merchant, card's last 4 digits) and "statement ready" notices. They rarely attach account data. So email-based import means parsing alerts, with an occasional OFX upload to fill in refunds and pending → posted changes.

### Why rotation decided it
A credential that can be used without you present has to be stored somewhere, and the bank connection itself always lives with the service (Teller, Plaid or SimpleFIN). Rotation only shortens how long a leaked copy works. Plaid is the only one with rotation through its API, which is why we chose it: the server never holds a token, and the phone holds only the latest one. Bank open-banking APIs (FDX, OAuth refresh tokens) do this properly, but only approved data recipients can use them.

## How OFX/CSV upload works
1. **You:** download activity from the bank's website (OFX/QFX preferred, CSV otherwise) and upload it: `POST /v1/bank/import` (multipart).
2. **Server:**
   1. Detect the format: `OFXHEADER` or `<OFX>` means OFX; otherwise CSV.
   2. Parse it:
      - **OFX:** read the account, plus each transaction's `FITID`, date, amount and name.
      - **CSV:** recognise the bank from the header row and apply a saved column mapping, or ask once for an unknown layout. Normalise dates and signs.
   3. Find duplicates: `FITID` first, then the account's last 4 digits + date + amount + normalized description. Identical purchases (e.g. two coffees on the same day) are compared by count. Uncertain matches are flagged as possible duplicates.
   4. Return a **preview** with counts. `POST /v1/bank/imports/{id}/commit` saves the new transactions.
   5. Keep only the date, amount, description, the account's last 4 digits and the `FITID` or fingerprint. The uploaded file is discarded.

## Teller token handling (considered, not chosen)

How to handle Teller's long-lived access token for each bank link (enrollment).

- **A. Server-stored:** the server keeps the token, encrypted.
- **B. Device-stored:** the phone keeps the token, and the server uses it for one request at a time.
- **C. Device + auto-revoke:** like B, but the app revokes the token after 14 days unused.
- **D. Revoke after every sync:** each sync gets a new token, which is used once and then revoked.

| | A. Server-stored | B. Device-stored | C. Device + auto-revoke | D. Revoke after every sync |
|---|---|---|---|---|
| **Where the token lives** | Neon, encrypted; key in Render | Phone's secure storage | Phone's secure storage | Nowhere; it exists only during one sync |
| **How long it lives** | Until unlinked | Until unlinked | Up to 14 days unused | Seconds |
| **If the server or database is breached** | Read-only bank access, if both Neon and Render are compromised | No bank access | No bank access | No bank access |
| **If the phone is stolen** | No bank access | Bank access if the phone is unlocked | Same, but only for up to 14 days | No bank access |
| **If the server logs the token by mistake** | Exposed until revoked | Exposed until revoked | Exposed for up to 14 days | Harmless; it's already revoked |
| **Who has to compromise what** | Neon and Render | Server code, or an unlocked phone | Same as B, for a shorter period | Nothing to steal |
| **Bank login with one-time code** | Once | Once | Once per 14 days unused | Every sync |
| **Automatic updates** | Yes: webhooks + daily cron | No: when the app is open | No: when the app is open | No: only when you tap Import |
| **When transactions arrive** | Within hours | When you open the app | When you open the app | When you import (e.g. weekly) |
| **Duplicate detection** | Easy (stable IDs) | Easy | Easy (unless the link was revoked) | Harder: may need to match on account's last digits, date, amount and description |
| **Teller link quota and billing** | 1 link per bank | 1 per bank | 1 per bank, plus re-links | 1 per sync, and deleted links still count toward the 100-link cap |
| **Lost or reset phone** | No effect | Link the bank again; the old link stays active until it disconnects or is revoked from Teller's side | Link the bank again; the old link revokes itself in ≤14 days | No effect |
| **Account deletion** | Server revokes everything | App must revoke first | App must revoke first | Nothing to revoke |
| **Works before a client app exists** | Yes (`/connect` page) | No | No | Yes (`/connect` page) |
| **Build effort** | Highest: encryption, webhooks, cron, revoke paths | Medium: secure storage, unlink flow | Medium+: B plus idle tracking | Lowest: one import endpoint |

### Summary
- **A** is the most convenient, but it stores the most risk.
- **D** is the most secure and the simplest to build, but every import needs a bank login.
- **B and C** sit in between. C fixes B's main weakness: a forgotten or lost link that stays active indefinitely.

### What Teller's docs say (checked 2026-11-29)
- **Development tier:** free, capped at **100 enrollments created in total**. "Deleting an enrollment does not restore your enrollment count." Development enrollments don't carry over to production.
- **Production:** paid, with prices not published. It requires business verification (KYB) and contacting Teller.
- **Revoking:** `DELETE /accounts` removes a whole enrollment, and `DELETE /accounts/:id` removes one account.
- **Repairing:** re-opening Connect with an `enrollmentId` restores the same enrollment and keeps the same token, without creating a new enrollment.
- **Not documented:**
  - whether transaction and account IDs survive a new enrollment;
  - how much history a new enrollment returns;
  - the rate-limit thresholds.

## Keeping credentials only on the iPhone (considered)

| Option | What's on the phone | Coverage | Effort | Notes |
|---|---|---|---|---|
| **Apple FinanceKit** | Nothing to steal: iOS grants the app access to Wallet accounts after you approve it | US: Apple Card, Apple Cash and Apple Savings. Other banks only where Wallet supports connected accounts (e.g. UK; check current regions) | Native Swift module in the Expo app, a development build, and an Apple entitlement request | Reads on the device and uploads to the inbox. Can deliver new transactions in the background. Not available in Expo Go. |
| **Teller, token in the Keychain, behind Face ID** | One token per bank link, usable only after Face ID (`kSecAccessControlBiometryCurrentSet`) | Most US banks | Medium | 1 link per bank, so the 100-link cap isn't a problem. The server still makes the call (Teller requires the client certificate) and discards the token. Revoke after 30 days unused. |
| **Plaid, token in the Keychain, rotated each sync** ✅ | Only the latest token, behind Face ID | Most US banks | Medium | **Chosen.** Old copies stop working. Needs Plaid approval, with a 10-link Trial or a fee per link. |

## Trade-offs of the Plaid decision

| | Plaid (chosen) | Best alternative on this point |
|---|---|---|
| **Token at rest on the server** | None | Same for SimpleFIN on-device and OFX |
| **A leaked copy of the token** | Dies at the next sync | OFX: there's nothing to leak |
| **What an attacker needs** | Phone token (Face ID) **and** the server's Plaid secret | Teller: phone token and server certificate (same shape, but no rotation) |
| **Revoking** | API (`/item/remove`), so the app and server can do it | SimpleFIN: by hand only |
| **Cost** | Free for 10 links (Trial), then a monthly fee per link | OFX: free; SimpleFIN: $15/yr flat |
| **Approval** | Plaid application | SimpleFIN and Teller development: none |
| **Freshness** | On each sync | Teller with stored tokens: real time (rejected) |
| **Bank coverage** | Widest | — |
| **Build effort** | Medium: Link SDK, exchange, sync, rotation | OFX: low |
