#!/usr/bin/env python3
"""Supply component source and vendored dependencies from the published snapshot.

Usage: use-snapshot.py <work directory outside the checkout's parent>. Downloads anonymously and
verifies the pinned digest, points Cargo at the vendored sources through a config file in the
checkout's parent directory, and exports TOKENSCOPE_COMPONENT_DIR for bootstrap-components.py.
"""

import hashlib
import os
from pathlib import Path
import shutil
import sys
import tarfile
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[1]


def main():
    work = Path(sys.argv[1]).resolve()
    if work.is_relative_to(ROOT.parent):
        sys.exit("the work directory must not inherit the vendored-source config")
    work.mkdir(parents=True, exist_ok=True)
    snapshot = tomllib.loads((ROOT / "integration/public-snapshot.toml").read_text())
    archive = work / "snapshot.tar.gz"
    with urllib.request.urlopen(snapshot["url"], timeout=300) as response:
        archive.write_bytes(response.read())
    if hashlib.sha256(archive.read_bytes()).hexdigest() != snapshot["sha256"]:
        sys.exit("snapshot digest mismatch")
    with tarfile.open(archive) as tar:
        tar.extractall(work, filter="data")
    tree = work / "tokenscope-evaluation"
    if (tree / "Cargo.lock").read_bytes() != (ROOT / "Cargo.lock").read_bytes():
        sys.exit("Cargo.lock differs from the snapshot; this tree needs private verification")
    pins = tomllib.loads((tree / "integration/components.toml").read_text())
    components = work / "components"
    for name in ("framework", "scan", "web"):
        shutil.move(tree / "component-sources" / name, components / name)
        (components / name / "REVISION").write_text(pins[name]["rev"] + "\n")
    shutil.move(tree / "vendor", work / "vendor")
    config = (tree / ".cargo/config.toml").read_text()
    sources = config[config.index("[source."):].replace(
        'directory = "vendor"', f'directory = "{(work / "vendor").as_posix()}"')
    parent = ROOT.parent / ".cargo"
    parent.mkdir(exist_ok=True)
    with (parent / "config.toml").open("x") as file:
        file.write(sources)
    with open(os.environ["GITHUB_ENV"], "a") as env:
        env.write(f"TOKENSCOPE_COMPONENT_DIR={components}\n")
    print(f"snapshot {snapshot['release']} supplies component sources and dependencies")


if __name__ == "__main__":
    main()
