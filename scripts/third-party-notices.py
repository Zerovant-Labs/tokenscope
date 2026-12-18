#!/usr/bin/env python3
"""Write THIRD_PARTY_NOTICES for a packaged build from its SBOM and the locked crate sources.

    third-party-notices.py --sbom FILE.sbom.cdx.json --out THIRD_PARTY_NOTICES.txt [--manifest-path Cargo.toml]

Lists every runtime ("required") component in the SBOM with its declared licence expression and
source, then reproduces each distinct licence, copyright and notice file found in the crate's
source, once, naming the crates it applies to. A crate with no such file is listed as having none;
its declared expression is the only statement made for it. This is a generated notice, not a legal
review, and the licence files are copied as found. Needs cargo and the locked sources already
fetched (run after the build); it fetches nothing.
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


def runtime_components(sbom):
    return sorted(((c["name"], c["version"], c.get("licenses", [{}])[0].get("expression", "NOASSERTION"),
                    next((p["value"] for p in c.get("properties", []) if p["name"] == "tokenscope:source"), ""))
                   for c in sbom["components"] if c.get("scope") == "required"))


def source_dirs(manifest_path):
    cmd = ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"]
    if manifest_path:
        cmd += ["--manifest-path", manifest_path]
    meta = json.loads(subprocess.check_output(cmd, text=True))
    return {(p["name"], p["version"]): Path(p["manifest_path"]).parent for p in meta["packages"]}


def notice_files(directory):
    if directory is None or not directory.is_dir():
        return []
    return sorted(f for f in directory.iterdir() if f.is_file() and NOTICE_FILE.match(f.name)
                  and not f.name.lower().endswith((".rs", ".toml")))


def build(components, dirs):
    texts = {}                       # sha -> (file name, text)
    users = defaultdict(list)        # sha -> ["name version"]
    missing = []
    for name, version, expression, source in components:
        found = notice_files(dirs.get((name, version)))
        if not found:
            missing.append((name, version, expression))
        for f in found:
            data = f.read_text(encoding="utf-8", errors="replace").strip("\n")
            sha = hashlib.sha256(data.encode()).hexdigest()
            texts.setdefault(sha, (f.name, data))
            users[sha].append(f"{name} {version}")
    lines = ["TokenScope third-party notices", "",
             "Generated from the build's SBOM and the locked crate sources. It is not a legal review.",
             f"Runtime components: {len(components)}. Distinct licence or notice texts: {len(texts)}.", "",
             "== Components", ""]
    for name, version, expression, source in components:
        origin = "crates.io" if source.startswith("registry+") else (source.split("?")[0] if source else "unrecorded")
        lines.append(f"{name} {version}  [{expression}]  {origin}")
    if missing:
        lines += ["", "== Components whose source contains no licence or notice file", ""]
        lines += [f"{n} {v}: only the declared expression ({e}) is stated" for n, v, e in missing]
    lines += ["", "== Texts"]
    for sha, (fname, text) in sorted(texts.items(), key=lambda kv: kv[1][0].lower() + kv[0]):
        who = sorted(set(users[sha]))
        lines += ["", "-" * 72, f"{fname} (sha256 {sha[:12]}), applies to {len(who)} component(s): " + ", ".join(who), "-" * 72, text]
    return "\n".join(lines) + "\n", len(texts), missing


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--sbom", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--manifest-path")
    a = ap.parse_args()
    sbom = json.load(open(a.sbom))
    components = runtime_components(sbom)
    if not components:
        sys.exit("the SBOM lists no runtime components")
    text, distinct, missing = build(components, source_dirs(a.manifest_path))
    Path(a.out).write_text(text)
    print(f"{len(components)} components, {distinct} distinct texts, {len(missing)} without a licence file -> {a.out}")


if __name__ == "__main__":
    main()
