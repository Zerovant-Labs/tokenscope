#!/usr/bin/env python3
"""Reproducible review and retest evidence (S09, S16). Standard library only; reads files, changes none.

An evidence bundle is a directory of files plus `evidence-manifest.json`, which lists every file by relative path
and SHA-256 and names the pinned revision it concerns.

    check-evidence-bundle.py create DIR --revision SHA [--note TEXT]    write the manifest for the files in DIR
    check-evidence-bundle.py verify DIR                                 refuse a missing, extra or changed file
    check-evidence-bundle.py compare BEFORE_DIR AFTER_DIR               what changed between two verified bundles
    check-evidence-bundle.py digest DIR                                 print the manifest's SHA-256 (for a retest record)

`compare` classifies each item as unchanged, changed, removed or added, and never turns an absent or unverifiable item
into "fixed": an item that exists only before the change is "not compared". Whether a finding is fixed is a person's
judgement recorded in a retest record; this tool only shows what the evidence does and does not support.
Tool output is evidence, not a finding. Exit status: 0 consistent, 1 refused, 2 bad usage.
"""

import hashlib
import json
import re
import sys
from pathlib import Path

MANIFEST = "evidence-manifest.json"
FORMAT = "tokenscope-evidence-manifest/1"
HEX40 = re.compile(r"^[0-9a-f]{40}$")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files(directory):
    out = {}
    for path in sorted(directory.rglob("*")):
        if path.name == MANIFEST and path.parent == directory:
            continue
        if path.is_symlink():
            raise SystemExit(f"refused: {path.relative_to(directory)} is a symbolic link")
        if path.is_file():
            out[path.relative_to(directory).as_posix()] = digest(path)
    return out


def create(directory, revision, note):
    if not HEX40.match(revision):
        raise SystemExit("refused: --revision must be a full 40-character commit")
    if (directory / MANIFEST).exists():
        raise SystemExit("refused: a manifest already exists; evidence is not re-listed")
    listed = files(directory)
    if not listed:
        raise SystemExit("refused: no evidence files")
    manifest = {"format": FORMAT, "revision": revision, "note": note or "", "files": listed}
    (directory / MANIFEST).write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    print(f"manifest written: {len(listed)} files")
    return 0


def load(directory):
    path = directory / MANIFEST
    if not path.is_file():
        raise SystemExit(f"refused: no {MANIFEST} in {directory}")
    try:
        manifest = json.loads(path.read_text())
    except ValueError:
        raise SystemExit("refused: the manifest is not valid JSON")
    if manifest.get("format") != FORMAT or not HEX40.match(str(manifest.get("revision", ""))) or not isinstance(manifest.get("files"), dict):
        raise SystemExit("refused: the manifest has an unknown format or no pinned revision")
    return manifest


def problems(directory):
    manifest = load(directory)
    actual = files(directory)
    listed = manifest["files"]
    found = [f"missing: {n}" for n in sorted(set(listed) - set(actual))]
    found += [f"extra: {n}" for n in sorted(set(actual) - set(listed))]
    found += [f"changed: {n}" for n in sorted(set(listed) & set(actual)) if listed[n] != actual[n]]
    return manifest, found


def verify(directory):
    manifest, found = problems(directory)
    for line in found:
        print(line)
    print(f"evidence bundle: {'inconsistent' if found else 'consistent'} ({len(manifest['files'])} files, revision {manifest['revision']})")
    return 1 if found else 0


def compare(before, after):
    first, issues_a = problems(before)
    second, issues_b = problems(after)
    if issues_a or issues_b:
        print("refused: both bundles must verify first")
        for line in [*(f"before {i}" for i in issues_a), *(f"after {i}" for i in issues_b)]:
            print("  " + line)
        return 1
    a, b = first["files"], second["files"]
    print(f"before revision {first['revision']}, after revision {second['revision']}")
    if first["revision"] == second["revision"]:
        print("note: the same revision on both sides; nothing remediated can be shown")
    for name in sorted(set(a) | set(b)):
        if name in a and name in b:
            state = "unchanged" if a[name] == b[name] else "changed"
        elif name in a:
            state = "not compared (only before the change; absence is not a fix)"
        else:
            state = "added (no earlier evidence to compare)"
        print(f"  {state}: {name}")
    print("A person judges whether each finding is fixed; this output does not.")
    return 0


def main(argv):
    if len(argv) < 3 or argv[1] not in ("create", "verify", "compare", "digest"):
        print(__doc__, file=sys.stderr)
        return 2
    action = argv[1]
    directories = [Path(a) for a in argv[2:] if not a.startswith("--")]
    if action == "compare":
        return compare(directories[0], directories[1]) if len(directories) == 2 else 2
    directory = directories[0]
    if action == "create":
        revision = argv[argv.index("--revision") + 1] if "--revision" in argv else ""
        note = argv[argv.index("--note") + 1] if "--note" in argv else ""
        directories = [d for d in directories if d.as_posix() not in (revision, note)]
        return create(Path(argv[2]), revision, note)
    if action == "digest":
        load(directory)
        print(digest(directory / MANIFEST))
        return 0
    return verify(directory)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
