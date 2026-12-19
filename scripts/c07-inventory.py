#!/usr/bin/env python3
"""Inventory what would be exposed, or break, if the component repositories became private (C07). Read-only, standard library.

    python3 scripts/c07-inventory.py [--json]

Lists, from this checkout only: Cargo git dependencies and manifest pins that fetch the Framework or Scan by URL; tracked files that
link to a component repository on github.com (links that would stop resolving for anonymous readers); the published public snapshot
the public CI builds from; and vendored component content. It changes nothing, contacts nothing and does not decide anything.
Changing visibility needs the owner's separate authorization. Companion: docs/planning/c07-migration-readiness.md.
"""

import argparse
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMPONENTS = ("tokenscope-framework", "tokenscope-scan", "tokenscope-web")
LINK = re.compile(r"https://github\.com/Zerovant-Labs/(tokenscope-(?:framework|scan|web))[^\s)\"'>\]]*")


def tracked(root):
    out = subprocess.run(["git", "ls-files", "-z"], cwd=root, capture_output=True, check=True).stdout
    return [root / p.decode() for p in out.split(b"\0") if p]


def audience(path):
    """Who meets a broken link: readers of published pages, people building, or people reading history."""
    top = path.parts[0]
    if top == "site" or path.name == "README.md":
        return "reader-facing"
    if path.suffix in {".toml", ".yml", ".yaml", ".py"}:
        return "build-or-tooling"
    return "documentation"


def inventory(root=ROOT):
    cargo, links = [], {}
    for path in tracked(root):
        rel = path.relative_to(root)
        if not path.is_file() or path.stat().st_size > 2_000_000:
            continue
        text = path.read_text(errors="ignore")
        if rel.name == "Cargo.toml":
            cargo += [{"file": rel.as_posix(), "repository": m.group(1)} for m in
                      re.finditer(r'git = "https://github\.com/Zerovant-Labs/(tokenscope-(?:framework|scan))\.git"', text)]
        for m in LINK.finditer(text):
            entry = links.setdefault((rel.as_posix(), m.group(1)), {"file": rel.as_posix(), "repository": m.group(1),
                                                                    "audience": audience(rel), "count": 0})
            entry["count"] += 1
    snapshot = tomllib.loads((root / "integration/public-snapshot.toml").read_text())
    return {"cargo_git_dependencies": cargo, "links": sorted(links.values(), key=lambda e: (e["audience"], e["file"], e["repository"])),
            "public_snapshot_url": snapshot.get("url"),
            "vendored": sorted(p.relative_to(root).as_posix() for p in (root / "integration/fixtures").glob("*"))}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    inv = inventory()
    if a.json:
        print(json.dumps(inv, indent=2))
        return 0
    print(f"Cargo git dependencies that need credentials once private: {len(inv['cargo_git_dependencies'])}")
    for aud in ("reader-facing", "build-or-tooling", "documentation"):
        rows = [e for e in inv["links"] if e["audience"] == aud]
        print(f"links to component repositories, {aud}: {sum(e['count'] for e in rows)} in {len(rows)} file/repository pairs")
        for e in rows if aud == "reader-facing" else []:
            print(f"  {e['file']}: {e['repository']} x{e['count']}")
    print(f"public snapshot the public CI builds from: {inv['public_snapshot_url']}")
    print(f"vendored component files in this repository: {len(inv['vendored'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
