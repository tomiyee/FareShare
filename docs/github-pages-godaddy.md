# Hosting the landing page at fareshare.theng.dev

The landing page is a Vite + React app in `site/` (run `npm install && npm run dev` there to work on it). It is built and deployed by `.github/workflows/pages.yml`
on every push to `main` that touches `site/`.

## 1. Enable GitHub Pages

> The repo is private. Pages on a private repo needs GitHub Pro/Team/Enterprise;
> otherwise make the repo public (or move `site/` to a separate public repo).

1. Repo **Settings > Pages**.
2. **Source:** choose **GitHub Actions**.
3. Merge this PR (or run the workflow manually from the Actions tab).
4. Under **Custom domain**, enter `fareshare.theng.dev` and save. (For Actions
   deploys the `site/public/CNAME` file is ignored; this setting is what counts.)

## 2. (Recommended) Verify the domain with GitHub

Prevents domain takeover. **Your profile Settings > Pages > Add a domain**,
enter `theng.dev`. GitHub shows a TXT record like
`_github-pages-challenge-<user>` with a value; add it in GoDaddy (step 3, type
TXT) and click **Verify**.

## 3. Add the DNS record in GoDaddy

1. Sign in to GoDaddy > **My Products** > `theng.dev` > **DNS** (Manage DNS).
2. **Add New Record**:
   - **Type:** `CNAME`
   - **Name:** `fareshare`
   - **Value:** `<your-github-username>.github.io` (e.g. `tomiyee.github.io`; no repo name, no `https://`)
   - **TTL:** 1 hour (default)
3. Save. Make sure no other `A`/`CNAME` record exists for `fareshare`.

Only a subdomain is involved, so no `A` records for the apex are needed.

## 4. Turn on HTTPS

`.dev` domains are HSTS-preloaded, so browsers only load them over HTTPS.
After DNS propagates (minutes to a few hours), GitHub issues a certificate.
Return to **Settings > Pages** and tick **Enforce HTTPS** once it becomes available.
The site will not load in a browser until the certificate is issued.

## Check

```sh
dig fareshare.theng.dev +short   # should show <user>.github.io and GitHub IPs
curl -I https://fareshare.theng.dev
```
