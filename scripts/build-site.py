#!/usr/bin/env python3
"""Build the static product website from site/src and the recorded component data.

    python3 scripts/build-site.py [--out DIR] [--domain HOST]   write the site (default site/dist, which is not tracked)
    python3 scripts/build-site.py --check                       build in memory and check it; writes nothing

--domain HOST sets the public host name the site will be served from. It adds canonical links, robots.txt and sitemap.xml, and puts the
host in the generated nginx server block. Without it the pages carry no absolute URL and the server block uses site.example.invalid.
Every build also writes `_headers` (the same security headers in the format static hosts read) and `<out>-deploy/nginx-site.conf` (beside the site root, never inside it); both come
from one list in this file, so they cannot disagree, and --check fails if the pages would break under the content security policy
(an inline script, inline style or event handler). See docs/site-deployment.md. Nothing is uploaded or published by this script.

Offline and deterministic: no network, no clock, same inputs give the same bytes. The pages are plain HTML with one stylesheet and one
script; the site loads nothing from any other origin.

Data comes from site/data. Each file there is a copy of generated or fixture output from a component repository, recorded with its
source commit and SHA-256 in site/data/SOURCES.json. --check fails if a copy no longer matches its recorded digest, so the supported
extensions and the pilot claims on the site cannot drift from the generated files they come from without that being recorded. The
README's Limitations section is read from the repository at build time.

--check also fails on: an external script, style, font or image; a link to a page or file that does not exist; a link away from the
project's GitHub organisation; a page without a title, one h1 or a language; and wording the product must not use in text written for the site (a
guarantee, a certification or production readiness). It proves the site is self-contained and consistent. It does not prove the claims are true.
"""

import argparse
import hashlib
import html
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
SRC = SITE / "src"
BLOB = "https://github.com/Zerovant-Labs/tokenscope/blob/main/"
ALLOWED_HOST = "https://github.com/Zerovant-Labs/"
PAGES = [("index", "Overview"), ("install", "Install"), ("demo", "Interactive example"), ("findings", "Sample findings"),
         ("extensions", "Supported extensions"), ("methodology", "Methodology"), ("limitations", "Limitations"), ("developers", "For developers")]
CSP = ("default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'none'; font-src 'none'; "
       "object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'")
HEADERS = [("Content-Security-Policy", CSP), ("Strict-Transport-Security", "max-age=31536000"), ("X-Content-Type-Options", "nosniff"),
           ("Referrer-Policy", "no-referrer"), ("Permissions-Policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=()"),
           ("Cross-Origin-Opener-Policy", "same-origin"), ("Cross-Origin-Resource-Policy", "same-origin"), ("X-Frame-Options", "DENY")]
HOST_RE = re.compile(r"^(?=.{4,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}$")
FORBIDDEN = [r"\bguarantee[sd]?\b", r"\bcertified\b", r"\bproduction[- ]ready\b", r"\b100% (secure|safe)\b", r"\baudit[- ]ready\b", r"\bunhackable\b"]


def esc(s):
    return html.escape(s, quote=True)


def inline(text, base=None):
    """Escape, then a small subset of Markdown: `code`, **bold**, [label](url). Relative links resolve against the repository."""
    out = esc(text)
    out = re.sub(r"`([^`]+)`", r"<code>\1</code>", out)
    out = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", out)

    def link(m):
        label, url = m.group(1), html.unescape(m.group(2))
        if url.startswith("https://"):
            return f'<a href="{esc(url)}">{label}</a>'
        if base is not None and not url.startswith(("#", "..", "http")):
            return f'<a href="{esc(BLOB + url)}">{label}</a>'
        return label
    return re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, out)


def load_data():
    sources = json.loads((SITE / "data/SOURCES.json").read_text())
    problems = []
    for rel, meta in sources["files"].items():
        got = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        if got != meta["sha256"]:
            problems.append(f"{rel} differs from its recorded digest ({meta['sha256'][:12]}…): record where the new copy came from in SOURCES.json")
    data = {
        "claims": json.loads((SITE / "data/claims.json").read_text()),
        "report": json.loads((SITE / "data/pilot/report.json").read_text()),
        "scan": json.loads((SITE / "data/pilot/scan.json").read_text()),
        "scope": json.loads((SITE / "data/pilot/scope.json").read_text()),
        "sources": sources,
    }
    return data, problems


def extension_tables(claims):
    out = []
    for t in claims["supported_extensions"]["tables"]:
        heading = " — ".join(t["section"]) if t.get("section") else "Supported extensions"
        out.append(f"<h2>{esc(heading)}</h2>")
        head = "".join(f'<th scope="col">{esc(c)}</th>' for c in t["columns"])
        rows = "".join("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in r["cells"]) + "</tr>" for r in t["rows"])
        out.append(f'<div class="table-wrap"><table><caption>{esc(heading)}</caption><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>')
    return "\n".join(out)


def pilot_claims(claims):
    out = []
    for i, s in enumerate(claims["pilot_claims"]["sections"]):
        heading = " — ".join(s["section"]) if s.get("section") else ""
        if heading and i:
            out.append(f"<h3>{esc(heading)}</h3>")
        for st in s["statements"]:
            out.append(f"<p>{inline(st['text'])}</p>")
    return "\n".join(out)


def readme_limitations():
    text = (ROOT / "README.md").read_text()
    m = re.search(r"^## Limitations\n(.*?)(?=^<a name|^## )", text, re.S | re.M)
    paras = [p.strip().replace("\n", " ") for p in m.group(1).split("\n\n") if p.strip()]
    return "\n".join(f"<p>{inline(p, base=True)}</p>" for p in paras)


def report_parts(report):
    r = report["report"]
    scope = r["scope"]
    summary = ("<ul>" + f"<li>Program: <code>{esc(scope['program_id'])}</code></li>"
               f"<li>Pinned bytecode digest: <code>{esc(str(scope['program_sha256']))}</code></li>"
               f"<li>Observed bytecode digest: <code>{esc(str(r['observed_program_sha256']))}</code></li>"
               f"<li>Saved scan is of the scoped address: {'yes' if r['scan_matches_scope'] else 'no'}</li>"
               f"<li>Extensions in scope: {esc(', '.join(scope['token_extensions']))}</li>"
               f"<li>Properties in scope: {esc(', '.join(scope['properties']))}</li></ul>")
    rows = "".join(
        f"<tr><td>{esc(i['kind'])}</td><td>{esc(i['name'])}</td><td><span class=\"badge {esc(i['disposition'])}\">"
        f"{'UNASSESSED' if i['disposition'] == 'unassessed' else esc(i['disposition'])}</span></td><td>{esc(i['detail'])}</td></tr>" for i in r["items"])
    items = ('<div class="table-wrap"><table><caption>Scope items and what the pilot profile could check</caption><thead><tr><th scope="col">Kind</th>'
             f'<th scope="col">Name</th><th scope="col">Disposition</th><th scope="col">Reason</th></tr></thead><tbody>{rows}</tbody></table></div>')
    finds = "".join(f'<div class="card"><h3>{esc(f["title"])}</h3><p>{esc(f["rule_id"])} · {esc(f["severity"])} · instruction {esc(str(f["instruction"]))}</p>'
                    f'<p>{esc(f["message"])}</p><p>Evidence: <code>{esc(f["evidence"])}</code> in the saved scan</p></div>' for f in r["findings"]) or "<p>No findings.</p>"
    retest = f"<code>{esc(r['retest'])}</code>: " + {
        "digest_changed": "the observed digest differs from the earlier pinned digest, so earlier results do not carry over.",
        "digest_unchanged": "the observed digest equals the earlier pinned digest. The tool does not say whether anything was fixed.",
        "no_prior_assessment": "no earlier digest was given, so this is a first assessment.",
        "unknown": "the tool could not compare."}[r["retest"]]
    return summary, items, finds, retest


def headers_file():
    return "/*\n" + "".join(f"  {k}: {v}\n" for k, v in HEADERS) + "/*.html\n  Cache-Control: no-cache\n/*.css\n  Cache-Control: public, max-age=3600\n/*.js\n  Cache-Control: public, max-age=3600\n"


def nginx_conf(host):
    add = "\n".join(f'    add_header {k} "{v}" always;' for k, v in HEADERS)
    return f"""# Server block for the static site, generated by scripts/build-site.py. Set the root, the certificate paths and the host to yours.
# TLS termination guidance: docs/operations/tls-termination.md. No application runs here: only static files are served.
server {{
    listen 80;
    server_name {host};
    return 301 https://$host$request_uri;
}}
server {{
    listen 443 ssl;
    http2 on;
    server_name {host};
    ssl_certificate     /etc/tokenscope/site/tls/fullchain.pem;
    ssl_certificate_key /etc/tokenscope/site/tls/privkey.pem;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_session_tickets off;
    server_tokens off;
    root /srv/tokenscope-site;
    index index.html;
    autoindex off;
    default_type text/plain;
    location = /_headers {{ return 404; }}
    location = / {{ try_files /index.html =404; }}
    location / {{
        limit_except GET HEAD {{ deny all; }}
        try_files $uri =404;
    }}
{add}
}}
"""


def render_pages(data, domain=None):
    summary, items, finds, retest = report_parts(data["report"])
    pilot = json.dumps({"report": data["report"], "scan": data["scan"], "scope": data["scope"]}, sort_keys=True).replace("</", "<\\/")
    subs = {"extension_tables": extension_tables(data["claims"]), "pilot_claims": pilot_claims(data["claims"]), "readme_limitations": readme_limitations(),
            "scope_summary": summary, "items_table": items, "findings_list": finds, "retest_line": retest, "rendered": esc(data["report"]["rendered"]),
            "pilot_data": pilot, "scan_commit": data["sources"]["files"]["site/data/pilot/report.json"]["commit"][:7]}
    pages = {}
    for name, label in PAGES:
        body = (SRC / f"{name}.html").read_text()
        for k, v in subs.items():
            body = body.replace("{{" + k + "}}", v)
        nav = "".join(f'<li><a href="{n}.html"' + (' aria-current="page"' if n == name else "") + f">{esc(l)}</a></li>" for n, l in PAGES)
        title = "TokenScope" if name == "index" else f"{label} · TokenScope"
        foot = ("Examples use synthetic data. Supported-extension and limitation text is copied from the Framework's generated claims file "
                f"(commit {data['sources']['files']['site/data/claims.json']['commit'][:7]}). Nothing here is a certification or an offer of service.")
        canon = f'<link rel="canonical" href="https://{domain}/{"" if name == "index" else name + ".html"}">' if domain else ""
        pages[f"{name}.html"] = (f'<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">'
                                 f'<title>{esc(title)}</title>{canon}<link rel="stylesheet" href="style.css"></head><body><a class="skip" href="#main">Skip to content</a>'
                                 f'<header class="site"><div class="in"><a class="brand" href="index.html">TokenScope</a><nav aria-label="Site"><ul>{nav}</ul></nav></div></header>'
                                 f'<main id="main">{body}</main><footer><div class="in"><p>{esc(foot)}</p></div></footer></body></html>\n')
    pages["style.css"] = (SRC / "style.css").read_text()
    pages["app.js"] = (SRC / "app.js").read_text()
    pages["_headers"] = headers_file()
    pages["deploy/nginx-site.conf"] = nginx_conf(domain or "site.example.invalid")
    pages["robots.txt"] = "User-agent: *\nAllow: /\n" + (f"Sitemap: https://{domain}/sitemap.xml\n" if domain else "")
    if domain:
        urls = "".join(f"<url><loc>https://{domain}/{'' if n == 'index' else n + '.html'}</loc></url>" for n, _ in PAGES)
        pages["sitemap.xml"] = f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{urls}</urlset>\n'
    return pages


def check_pages(pages):
    problems = []
    names = set(pages)
    for k, v in HEADERS:
        if f"{k}: {v}" not in pages.get("_headers", ""):
            problems.append(f"_headers lacks {k}")
        if f'add_header {k} "{v}" always;' not in pages.get("deploy/nginx-site.conf", ""):
            problems.append(f"deploy/nginx-site.conf lacks {k}")
    for name, text in pages.items():
        if name.endswith(".html"):
            body = re.sub(r'<script type="application/json"[^>]*>.*?</script>', "", text, flags=re.S)
            if re.search(r"<script(?![^>]*\ssrc=)[^>]*>", body) or re.search(r"<style[ >]", body):
                problems.append(f"{name}: inline script or style would be blocked by the content security policy")
            if re.search(r"\son[a-z]+\s*=", body) or re.search(r"\sstyle\s*=", body):
                problems.append(f"{name}: inline event handler or style attribute would be blocked by the content security policy")
        if not name.endswith((".html", ".js", ".css")):
            continue
        if name.endswith(".js") or name.endswith(".css"):
            if re.search(r"https?://|fetch\(|XMLHttpRequest|import\(|@import", text.replace("https://github.com", "")):
                problems.append(f"{name}: references another origin or makes a request")
            continue
        if not re.search(r'<html lang="[a-z-]+"', text):
            problems.append(f"{name}: no html lang")
        if not re.search(r"<title>[^<]+</title>", text):
            problems.append(f"{name}: no title")
        if len(re.findall(r"<h1[ >]", text)) != 1:
            problems.append(f"{name}: needs exactly one h1")
        text = re.sub(r'<link rel="canonical" href="https://[^"]+">', "", text)  # the site's own address, set by --domain
        for m in re.finditer(r'\b(?:src|href)="([^"]*)"', text):
            url = html.unescape(m.group(1))
            if url.startswith("https://"):
                if not url.startswith(ALLOWED_HOST):
                    problems.append(f"{name}: link leaves the project organisation: {url}")
                if re.search(r"<(?:script|link|img)[^>]*" + re.escape(m.group(0)), text):
                    problems.append(f"{name}: loads an external resource: {url}")
            elif url.startswith(("http:", "//", "data:", "javascript:")):
                problems.append(f"{name}: disallowed URL {url[:40]}")
            elif not url.startswith("#"):
                target = url.split("#")[0]
                if target not in names:
                    problems.append(f"{name}: broken link {url}")
    for name, _ in PAGES:  # only text written for the site; claims copied verbatim may say what is not guaranteed
        authored = (SRC / f"{name}.html").read_text()
        for pat in FORBIDDEN:
            if re.search(pat, authored, re.I):
                problems.append(f"{name}: wording the product must not use ({pat})")
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=SITE / "dist")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--domain", help="public host name, for canonical links, sitemap and the server block")
    a = ap.parse_args(argv)
    if a.domain and not HOST_RE.match(a.domain):
        print("--domain must be a host name such as docs.example.org (no scheme, path or port)", file=sys.stderr)
        return 2
    data, problems = load_data()
    pages = render_pages(data, a.domain)
    problems += check_pages(pages)
    if problems:
        print("\n".join("FAIL " + p for p in problems), file=sys.stderr)
        return 1
    if a.check:
        print(f"site: {len(pages)} files consistent, self-contained, data digests match")
        return 0
    a.out.mkdir(parents=True, exist_ok=True)
    deploy = a.out.parent / (a.out.name + "-deploy")  # server configuration is written beside the site root, never inside it
    for name, text in pages.items():
        target = deploy / name.split("/", 1)[1] if name.startswith("deploy/") else a.out / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    print(f"wrote {len(pages)} files to {a.out} (server configuration in {deploy})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
