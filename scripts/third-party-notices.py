#!/usr/bin/env python3
"""Write THIRD_PARTY_NOTICES for a packaged build from its SBOM and the locked crate sources.

    third-party-notices.py --sbom FILE.sbom.cdx.json --out THIRD_PARTY_NOTICES.txt
                           [--unresolved-out UNRESOLVED.json] [--manifest-path Cargo.toml]
                           [--fetch-upstream [--cache DIR]]

Lists every runtime ("required") component of the SBOM with its declared licence and source, then
reproduces each distinct licence, copyright and notice text once, naming the crates it applies to and
where the text came from. Texts are looked for, in order:

  1. the crate's own source tree: files at its root, the file named by `license-file`, and one level
     of a LICENSE/LICENSES/licenses directory (source `package`);
  2. for crates from a git source, the checkout directories above the crate (source `checkout`);
  3. only with --fetch-upstream, the crate's upstream GitHub repository at the exact commit recorded
     in the crate's own `.cargo_vcs_info.json` (source `upstream`). The commit and the repository
     come from the package whose checksum Cargo.lock pins. No tag or branch is guessed: a crate
     without that record is not resolved this way.

Anything that none of these resolves is listed in the unresolved inventory (--unresolved-out) with
the reason, for professional review. This is a generated notice, not a legal review. Without
--fetch-upstream nothing touches the network. Downloaded text is only read, never executed, is
limited to 256 KiB per file and must be UTF-8.
"""

import argparse
import hashlib
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

NOTICE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|UNLICENSE|NOTICE|COPYRIGHT)([-_.].*)?$", re.IGNORECASE)
NOTICE_DIR = re.compile(r"^(LICEN[CS]ES?|licen[cs]es?)$")
MAX_BYTES = 256 * 1024
SOURCE_CODE = (".rs", ".toml", ".py", ".sh", ".c", ".h", ".js")


def declared_license(component):
    for entry in component.get("licenses") or []:
        if "expression" in entry:
            return entry["expression"]
        name = (entry.get("license") or {}).get("id") or (entry.get("license") or {}).get("name")
        if name:
            return name
    return "NOASSERTION"


def runtime_components(sbom):
    return sorted(((c["name"], c["version"], declared_license(c),
                    next((p["value"] for p in c.get("properties", []) if p["name"] == "tokenscope:source"), ""))
                   for c in sbom["components"] if c.get("scope") == "required"))


def package_info(manifest_path):
    cmd = ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"]
    if manifest_path:
        cmd += ["--manifest-path", manifest_path]
    meta = json.loads(subprocess.check_output(cmd, text=True))
    return {(p["name"], p["version"]): {"dir": Path(p["manifest_path"]).parent, "license_file": p.get("license_file"),
                                        "repository": p.get("repository")} for p in meta["packages"]}


def notice_files(directory):
    if directory is None or not directory.is_dir():
        return []
    return sorted(f for f in directory.iterdir() if f.is_file() and NOTICE_FILE.match(f.name)
                  and not f.name.lower().endswith(SOURCE_CODE))


def package_files(info):
    """Licence files inside the crate: root files, the declared licence-file, one directory level."""
    directory = info["dir"]
    found = list(notice_files(directory))
    declared = info.get("license_file")
    if declared:
        path = (directory / declared).resolve()
        if path.is_file() and path not in [f.resolve() for f in found]:
            found.append(path)
    if directory.is_dir():
        for sub in sorted(d for d in directory.iterdir() if d.is_dir() and NOTICE_DIR.match(d.name)):
            found += [f for f in sorted(sub.iterdir()) if f.is_file() and not f.name.lower().endswith(SOURCE_CODE)]
    return found


def checkout_files(info, levels=3):
    """For git sources: licence files in the directories above the crate, within the checkout."""
    found, directory = [], info["dir"]
    for _ in range(levels):
        directory = directory.parent
        found += notice_files(directory)
        if found or (directory / ".cargo-ok").exists() or directory.name in ("checkouts", "git", ".cargo"):
            break
    return found


def vcs_info(directory):
    try:
        data = json.loads((directory / ".cargo_vcs_info.json").read_text())
        sha = data["git"]["sha1"]
        return sha, (data.get("path_in_vcs") or "")
    except (OSError, ValueError, KeyError):
        return None


def github_repo(url):
    m = re.fullmatch(r"https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+?)(?:\.git)?/?", url or "")
    return (m.group(1), m.group(2)) if m else None


def gh_api(path):
    if subprocess.run(["gh", "--version"], capture_output=True).returncode == 0:
        r = subprocess.run(["gh", "api", path], capture_output=True, text=True)
        if r.returncode == 0:
            return json.loads(r.stdout)
        return None
    r = subprocess.run(["curl", "-fsS", "--max-time", "30", "--proto", "=https", f"https://api.github.com/{path}"], capture_output=True)
    return json.loads(r.stdout) if r.returncode == 0 else None


def download(url):
    """curl uses the system certificate store; the URL has already been limited to raw.githubusercontent.com."""
    r = subprocess.run(["curl", "-fsS", "--max-time", "30", "--max-filesize", str(MAX_BYTES), "--proto", "=https", url],
                       capture_output=True)
    if r.returncode != 0 or len(r.stdout) > MAX_BYTES:
        raise ValueError(r.stderr.decode(errors="replace")[:100] or "download failed")
    return r.stdout.decode("utf-8")


def upstream_files(info, api=gh_api, fetch=download, cache=None):
    """[(name, text, source label)] from the upstream repository at the commit recorded in the crate."""
    vcs, repo = vcs_info(info["dir"]), github_repo(info.get("repository"))
    if not vcs or not repo:
        return [], ("no .cargo_vcs_info.json commit in the package" if not vcs else "repository is not a github.com URL")
    sha, path = vcs
    owner, name = repo
    out, parts, seen = [], [p for p in path.split("/") if p], set()
    for depth in range(len(parts), -1, -1):
        sub = "/".join(parts[:depth])
        key = (owner, name, sha, sub)
        if key in seen:
            continue
        seen.add(key)
        cache_file = cache / hashlib.sha256("|".join(key).encode()).hexdigest() if cache else None
        if cache_file and cache_file.exists():
            listing = json.loads(cache_file.read_text())
        else:
            listing = api(f"repos/{owner}/{name}/contents/{sub}?ref={sha}".replace("/contents/?", "/contents?"))
            if cache_file and listing is not None:
                cache_file.write_text(json.dumps(listing))
        if not isinstance(listing, list):
            continue
        for item in listing:
            if item.get("type") == "file" and NOTICE_FILE.match(item["name"]) and not item["name"].lower().endswith(SOURCE_CODE) \
                    and item.get("download_url", "").startswith("https://raw.githubusercontent.com/"):
                try:
                    out.append((item["name"], fetch(item["download_url"]), f"upstream {owner}/{name}@{sha[:12]}:{sub or '.'}"))
                except Exception:
                    continue
        if out:
            break
    return out, ("" if out else f"no licence file in {owner}/{name}@{sha[:12]} at the crate path or above")


def build(components, infos, fetch_upstream=False, api=gh_api, fetch=download, cache=None, investigation=None):
    investigation = investigation or {}
    texts, users, origin = {}, defaultdict(list), {}
    unresolved = []
    for name, version, expression, source in components:
        info = infos.get((name, version))
        entries, label = [], "package"
        if info is not None:
            entries = [(f.name, f.read_text(encoding="utf-8", errors="replace").strip("\n"), "package") for f in package_files(info)]
            if not entries and not source.startswith("registry+"):
                entries = [(f.name, f.read_text(encoding="utf-8", errors="replace").strip("\n"), "checkout") for f in checkout_files(info)]
        reason = "no licence or notice file in the crate source" if info else "crate not found in the locked metadata"
        if not entries and info is not None and fetch_upstream and source.startswith("registry+"):
            found, why = upstream_files(info, api, fetch, cache)
            entries = [(n, t.strip("\n"), s) for n, t, s in found]
            reason = why or reason
        if not entries:
            unresolved.append({"name": name, "version": version, "declared_license": expression, "source": source or "unrecorded",
                               "repository": (info or {}).get("repository"), "reason": reason})
        for fname, text, label in entries:
            sha = hashlib.sha256(text.encode()).hexdigest()
            texts.setdefault(sha, (fname, text))
            users[sha].append(f"{name} {version}")
            origin.setdefault(sha, set()).add(label.split(" ")[0] if label.startswith("upstream") else label)
            if label.startswith("upstream"):
                origin[sha].add(label)
    lines = ["TokenScope third-party notices", "",
             "Generated from the build's SBOM and the locked crate sources. It is not a legal review.",
             f"Runtime components: {len(components)}. Distinct licence or notice texts: {len(texts)}. "
             f"Components with no text found: {len(unresolved)}.", "", "== Components", ""]
    for name, version, expression, source in components:
        where = "crates.io" if source.startswith("registry+") else (source.split("?")[0] if source else "unrecorded")
        lf = (infos.get((name, version)) or {}).get("license_file")
        shown = f"no SPDX expression declared; license-file: {lf}" if expression == "NOASSERTION" and lf else expression
        lines.append(f"{name} {version}  [{shown}]  {where}")
    if unresolved:
        lines += ["", "== Components with no licence or notice text found (only the declared licence is stated)", ""]
        for u in unresolved:
            lines.append(f"{u['name']} {u['version']} [{u['declared_license']}]: {u['reason']}")
            note = investigation.get(f"{u['name']} {u['version']}")
            if note:
                u["investigation"] = note
                lines.append("    investigated: " + note)
    lines += ["", "== Texts"]
    for sha, (fname, text) in sorted(texts.items(), key=lambda kv: kv[1][0].lower() + kv[0]):
        who = sorted(set(users[sha]))
        src = ", ".join(sorted(o for o in origin[sha] if o.startswith("upstream"))) or ", ".join(sorted(origin[sha]))
        lines += ["", "-" * 72, f"{fname} (sha256 {sha[:12]}; from {src}), applies to {len(who)} component(s): " + ", ".join(who), "-" * 72, text]
    return "\n".join(lines) + "\n", len(texts), unresolved


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sbom", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--unresolved-out")
    ap.add_argument("--investigation", help="JSON {\"name version\": note}: recorded findings for components with no text; never used as licence text")
    ap.add_argument("--manifest-path")
    ap.add_argument("--fetch-upstream", action="store_true")
    ap.add_argument("--cache", type=Path)
    a = ap.parse_args()
    sbom = json.load(open(a.sbom))
    components = runtime_components(sbom)
    if not components:
        sys.exit("the SBOM lists no runtime components")
    if a.cache:
        a.cache.mkdir(parents=True, exist_ok=True)
    text, distinct, unresolved = build(components, package_info(a.manifest_path), a.fetch_upstream, cache=a.cache,
                                         investigation=json.loads(Path(a.investigation).read_text()) if a.investigation else None)
    Path(a.out).write_text(text)
    if a.unresolved_out:
        Path(a.unresolved_out).write_text(json.dumps({"unresolved": unresolved}, indent=1) + "\n")
    print(f"{len(components)} components, {distinct} distinct texts, {len(unresolved)} unresolved -> {a.out}")


if __name__ == "__main__":
    main()
