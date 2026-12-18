#!/usr/bin/env python3
"""Check a release directory against the binary-only distribution option (docs/binary-distribution.md).

    check-binary-distribution.py RELEASE_DIR [--builder-name NAME ...] [--accepted FILE] [--json]

Offline. For every *.tar.gz in the directory it checks that:
  - the archive holds only the built program, its licence, its checksum list and the demo program fixtures
    (any source file, manifest or repository metadata fails: private Framework and Scan sources are not shipped);
  - the directory carries a third-party notices file that names every runtime component of the SBOM;
  - no runtime component is under a licence that needs source disclosure (GPL, AGPL, LGPL, SSPL, EUPL, ...)
    without a permissive alternative; file-level copyleft (MPL) and missing licence data need review;
  - the binary does not embed a builder's home directory (the current user, or --builder-name). Other home
    directories found in the binary are reported for review unless --accepted FILE (JSON: {"home_names": {NAME: reason}})
    records a reviewed third-party origin for that name, and private component source paths are listed.

Results are FAIL (do not distribute), REVIEW (a person must decide) or ok. Exit status 0 ok, 1 FAIL, 3 REVIEW only.
This is a generated check, not a legal review, and it does not make a release publishable.
"""

import argparse
import getpass
import io
import json
import re
import sys
import tarfile
from pathlib import Path

ALLOWED = (re.compile(r"^tokenscope/(tokenscope|LICENSE|SHA256SUMS)$"), re.compile(r"^tokenscope/programs/[A-Za-z0-9_]+\.so$"))
SOURCE_SUFFIXES = (".rs", ".toml", ".lock", ".py", ".sh", ".md", ".c", ".h", ".js", ".mjs", ".ts")
STRONG_COPYLEFT = re.compile(r"\b(A?GPL|LGPL|SSPL|EUPL|CPAL|OSL|CC-BY-SA|CDDL|EPL)\b", re.IGNORECASE)
FILE_COPYLEFT = re.compile(r"\bMPL\b", re.IGNORECASE)
HOME_PATH = re.compile(rb"/(?:Users|home)/([A-Za-z0-9._-]{1,64})/")
GENERIC_HOMES = {"runner", "builder", "build", "user", "ubuntu", "root"}
PRIVATE_SOURCE = re.compile(rb"(?:checkouts/(tokenscope-(?:framework|scan))-[0-9a-f]{16}/([0-9a-f]{7,40})|/cargo/git/(tokenscope-(?:framework|scan))-[0-9a-f]{16}/([0-9a-f]{7,40})|/deps/(tokenscope-(?:framework|scan))/)")


def alternatives(expression):
    """Split an SPDX expression into its top-level OR alternatives (parentheses are rare here)."""
    return [a.strip(" ()") for a in re.split(r"\s+OR\s+|/", expression) if a.strip(" ()")]


def licence_findings(components):
    fail, review = [], []
    for name, version, expression in components:
        if expression == "license-file":
            continue
        if expression in ("NOASSERTION", ""):
            review.append(f"{name} {version}: no licence declared in the SBOM")
            continue
        alts = alternatives(expression)
        strong = [a for a in alts if STRONG_COPYLEFT.search(a)]
        weak = [a for a in alts if FILE_COPYLEFT.search(a)]
        if strong and len(strong) == len(alts):
            fail.append(f"{name} {version}: {expression} requires source disclosure with no permissive alternative")
        elif weak and len(weak) == len(alts):
            review.append(f"{name} {version}: {expression} is file-level copyleft with no alternative")
    return fail, review


def runtime(sbom):
    out = []
    for c in sbom["components"]:
        if c.get("scope") != "required":
            continue
        entry = (c.get("licenses") or [{}])[0]
        expr = entry.get("expression") or (entry.get("license") or {}).get("id") or (entry.get("license") or {}).get("name") or "NOASSERTION"
        out.append((c["name"], c["version"], expr))
    return out


def check_archive(path, builders, accepted=None):
    accepted = accepted or {}
    fail, review, info = [], [], []
    with tarfile.open(path) as tar:
        names = [m.name for m in tar.getmembers() if m.isfile()]
        for name in names:
            if not any(p.match(name) for p in ALLOWED):
                fail.append(f"{path.name}: unexpected member {name}" + (" (source or manifest)" if name.endswith(SOURCE_SUFFIXES) else ""))
        if "tokenscope/LICENSE" not in names:
            fail.append(f"{path.name}: no LICENSE in the archive")
        binary = tar.extractfile("tokenscope/tokenscope").read() if "tokenscope/tokenscope" in names else b""
    homes = {}
    for m in HOME_PATH.finditer(binary):
        homes[m.group(1).decode()] = homes.get(m.group(1).decode(), 0) + 1
    for name, count in sorted(homes.items()):
        if name in builders:
            fail.append(f"{path.name}: embeds the builder's home directory /…/{name}/ ({count} times); rebuild with --remap-path-prefix")
        elif name in accepted:
            info.append(f"{path.name}: embeds home directory name {name!r} ({count} times), accepted: {accepted[name]}")
        elif name not in GENERIC_HOMES:
            review.append(f"{path.name}: embeds another home directory name {name!r} ({count} times); find its origin before distributing")
    sources = {}
    for m in PRIVATE_SOURCE.finditer(binary):
        name = next(g for g in (m.group(1), m.group(3), m.group(5)) if g).decode()
        rev = next((g for g in (m.group(2), m.group(4)) if g), b"").decode()
        key = f"{name}@{rev}" if rev else name
        sources[key] = sources.get(key, 0) + 1
    for key, count in sorted(sources.items()):
        info.append(f"{path.name}: {count} embedded source path(s) from the private component {key} (file names only, no source)")
    return fail, review, info


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("release_dir", type=Path)
    ap.add_argument("--builder-name", action="append", default=[])
    ap.add_argument("--accepted", type=Path)
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()
    builders = set(a.builder_name) | {getpass.getuser()}
    accepted = json.loads(a.accepted.read_text()).get("home_names", {}) if a.accepted else {}
    archives = sorted(a.release_dir.glob("*.tar.gz"))
    if not archives:
        print("no archive in the release directory", file=sys.stderr)
        return 2
    fail, review, info = [], [], []
    for archive in archives:
        f, r, i = check_archive(archive, builders, accepted)
        fail += f
        review += r
        info += i
        base = archive.name[:-len(".tar.gz")]
        sbom_path = a.release_dir / f"{base}.sbom.cdx.json"
        notices = a.release_dir / "THIRD_PARTY_NOTICES.txt"
        if not sbom_path.exists():
            fail.append(f"{base}: no SBOM")
            continue
        components = runtime(json.loads(sbom_path.read_text()))
        if not notices.exists():
            fail.append(f"{base}: no THIRD_PARTY_NOTICES.txt in the release directory")
        else:
            text = notices.read_text()
            declared_by_file = set(re.findall(r"^(\S+ \S+)  \[no SPDX expression declared; license-file:", text, re.M))
            components = [(n, v, ("license-file" if f"{n} {v}" in declared_by_file else e)) for n, v, e in components]
            absent = [f"{n} {v}" for n, v, _ in components if f"{n} {v} " not in text]
            if absent:
                fail.append(f"{base}: the notices omit {len(absent)} runtime component(s), e.g. {absent[0]}")
            m = re.search(r"Components with no text found: (\d+)", text)
            if m and int(m.group(1)):
                review.append(f"{base}: {m.group(1)} component(s) have no licence text found (listed in the notices)")
        lf, lr = licence_findings(components)
        fail += [f"{base}: {x}" for x in lf]
        review += [f"{base}: {x}" for x in lr]
    code = 1 if fail else 3 if review else 0
    if a.json:
        print(json.dumps({"fail": fail, "review": review, "info": info, "exit": code}, indent=2))
    else:
        for label, items in (("FAIL", fail), ("REVIEW", review), ("info", info)):
            for item in items:
                print(f"[{label}] {item}")
        print({0: "ok: nothing blocks the binary-only option", 1: "FAIL: do not distribute", 3: "REVIEW: a person must decide the items above"}[code])
    return code


if __name__ == "__main__":
    sys.exit(main())
