# Deploying the static website

The site in `site/` is static files. This page covers how to prepare it for a host you choose. **Nothing here publishes anything**: no host, domain, certificate or account is provisioned or chosen by the project, and publication needs the owner's separate decision.

## Build

```sh
python3 scripts/build-site.py --check                                   # data digests, self-containment, CSP compatibility
python3 scripts/build-site.py --domain docs.example.org --out site/dist  # writes site/dist and site/dist-deploy
```

`--domain` is the host name the site will be served from (no scheme, path or port). It adds canonical links, `robots.txt` and `sitemap.xml`, and sets the host in the generated server block. Without it the pages carry no absolute URL and the server block uses `site.example.invalid`. The domain is the only configuration.

Two directories result. `site/dist` is the web root and holds only the pages, `style.css`, `app.js`, `robots.txt`, `sitemap.xml` (with a domain) and `_headers`. `site/dist-deploy` holds server configuration, beside the root and never inside it.

## Security headers

Every response carries the headers below. They come from one list in `scripts/build-site.py`, written both as `_headers` (the format Netlify, Cloudflare Pages and similar static hosts read) and as `add_header` lines in `dist-deploy/nginx-site.conf`; `--check` fails if the two disagree.

- `Content-Security-Policy`: `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'none'; font-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'`. The pages use no inline script, style or event handler (the check enforces it) and make no request to another origin, so the example page works under it.
- `Strict-Transport-Security: max-age=31536000`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Permissions-Policy` denying camera, microphone, geolocation, payment and USB, `Cross-Origin-Opener-Policy` and `Cross-Origin-Resource-Policy: same-origin`, and `X-Frame-Options: DENY`.
- HTML is served `no-cache`; the stylesheet and script for an hour.

## Deploy with nginx

1. Copy `site/dist` to `/srv/tokenscope-site` (or change `root`).
2. Install `site/dist-deploy/nginx-site.conf` as a server block, and put your certificate and key at the two paths it names. [TLS termination](operations/tls-termination.md) covers certificates and protocol settings.
3. `nginx -t`, then reload. The block redirects HTTP to HTTPS, serves GET and HEAD only, lists no directory and hides `_headers`.

## Deploy to a static host

Upload `site/dist`. The host reads `_headers` for the security headers; confirm it does, and set HTTPS-only and your domain in the host's own settings.

## What was checked, and what was not

Checked locally on 2026-12-19: the generated server block passed `nginx -t` and, behind a throwaway certificate on loopback, returned every header above, `403` for a POST, `404` for a missing path and a directory, and `301` from HTTP; Chromium loaded the example page under the policy, followed a finding to its evidence and changed the retest result with no console error and no request to any host but the server.

Not checked, and not provided: a real host, DNS, certificate or CDN; header behavior on a particular static host; load; accessibility beyond the structure checks (no screen-reader pass); the wording, which has had no legal or marketing review; and external review. Before publishing, the owner decides the host and domain, and the claims on the site need the review they have not had.

## Planned host names (nothing is deployed)

The owner's chosen names are `tokenscope.zerovant-labs.tech` for this static site, `app.tokenscope.zerovant-labs.tech` for the customer workspace and `api.tokenscope.zerovant-labs.tech` for the customer API. Only the first is built from this repository: `build-site.py --domain tokenscope.zerovant-labs.tech`. The workspace and API are served by the Web repository's own service behind the [TLS front](operations/tls-termination.md) and its [nginx configuration](../deploy/operations/staging/nginx-web.conf); that configuration is a staging example on loopback, and a production one is not written. The site's Content-Security-Policy allows no connection to the API (`connect-src 'none'`) and the site links no workspace login, so adding an entry point needs a deliberate, reviewed change of both. **Deployment stays disabled**: no DNS record, certificate, host or upload exists, and creating any of them needs the owner's separate authorization.
