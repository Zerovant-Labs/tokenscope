#!/usr/bin/env python3
"""Independent cross-check of the generated evidence. It reads Cargo.lock directly and does not reuse the packager's cargo metadata path. It checks consistency. It is not a signature or an attestation.

Run in the packager's output directory: check-release-evidence.py <product checkout>.
"""

import hashlib, json, os, re, sys, tomllib
from pathlib import Path

repo = Path(sys.argv[1])
lock_bytes = (repo / "Cargo.lock").read_bytes()
locked = {(p["name"], p["version"]): p for p in tomllib.loads(lock_bytes.decode())["package"]}
for package in locked.values():
    source = package.get("source")
    if source is not None and source != "registry+https://github.com/rust-lang/crates.io-index":
        assert re.fullmatch(r"git\+https://[^#?]+(\?[^#]*)?#[0-9a-f]{40}", source), package["name"]
archive = next(Path(".").glob("*.tar.gz"))
sbom_path = next(Path(".").glob("*.sbom.cdx.json"))
sbom = json.loads(sbom_path.read_text())
prov = json.loads(next(Path(".").glob("*.provenance.json")).read_text())
assert prov["level"] == "generated, unsigned" and prov["attestation"] is None
assert prov["source"]["cargo_lock_sha256"] == hashlib.sha256(lock_bytes).hexdigest()
subjects = {s["name"]: s["sha256"] for s in prov["subjects"]}
assert subjects[archive.name] == hashlib.sha256(archive.read_bytes()).hexdigest()
assert subjects[sbom_path.name] == hashlib.sha256(sbom_path.read_bytes()).hexdigest()
assert prov["source"]["git_revision"] == os.environ["GITHUB_SHA"], "revision mismatch"
assert prov["source"]["tracked_files_modified"] == "false", "build tree is not the commit"
runtime = 0
for component in sbom["components"]:
    package = locked[(component["name"], component["version"])]
    if "hashes" in component:
        assert component["hashes"][0]["content"] == package["checksum"], component["name"]
    elif package.get("source", "").startswith("registry+"):
        raise AssertionError(f"registry component without a hash: {component['name']}")
    runtime += component["scope"] == "required"
assert runtime > 0 and any(c["name"] == "serde_json" for c in sbom["components"])
print(f"supply-chain evidence consistent: {len(sbom['components'])} components, {runtime} runtime")
