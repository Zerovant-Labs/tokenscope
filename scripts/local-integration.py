#!/usr/bin/env python3
"""Build the product against local, unpushed Framework and Scan checkouts, without editing any committed file.

    python3 scripts/local-integration.py --framework DIR [--scan DIR] [--write]
    cargo --config target/local-integration.toml test -p tokenscope-cli

It checks that each directory is a git checkout of the expected repository, prints its revision and whether it has
uncommitted changes, and writes a cargo `[patch]` configuration under `target/` (which git ignores). Cargo.lock is
modified by such a build and must not be committed: the script restores it with `--restore-lock`. The pins in
Cargo.toml and `integration/components.toml` move only through `scripts/adopt-components.py` once the revisions exist
upstream.
"""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAMEWORK_URL = "https://github.com/Zerovant-Labs/tokenscope-framework.git"
SCAN_URL = "https://github.com/Zerovant-Labs/tokenscope-scan.git"
FRAMEWORK_CRATES = ["adapter", "core", "executor", "invariants", "model", "report", "scenarios", "shrinker"]


def git(directory, *args):
    out = subprocess.run(["git", "-C", str(directory), *args], capture_output=True, text=True)
    return out.returncode, out.stdout.strip()


def describe(directory, expect_crate, label):
    directory = directory.resolve()
    if not (directory / "crates" / expect_crate).is_dir():
        raise SystemExit(f"{label}: {directory} has no crates/{expect_crate}; is it the {label} checkout?")
    code, rev = git(directory, "rev-parse", "HEAD")
    if code:
        raise SystemExit(f"{label}: {directory} is not a git checkout")
    _, dirty = git(directory, "status", "--porcelain", "--untracked-files=no")
    return directory, rev, bool(dirty)


def config(framework, scan):
    lines = [f'[patch."{FRAMEWORK_URL}"]']
    lines += [f'tokenscope-{c} = {{ path = "{framework / "crates" / ("tokenscope-" + c)}" }}' for c in FRAMEWORK_CRATES]
    if scan:
        lines += ["", f'[patch."{SCAN_URL}"]', f'tokenscope-scan = {{ path = "{scan / "crates" / "tokenscope-scan"}" }}']
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--framework", type=Path, help="local tokenscope-framework checkout")
    ap.add_argument("--scan", type=Path, help="local tokenscope-scan checkout")
    ap.add_argument("--write", action="store_true", help="write target/local-integration.toml (default: print it)")
    ap.add_argument("--restore-lock", action="store_true", help="restore the committed Cargo.lock and exit")
    a = ap.parse_args(argv)
    if a.restore_lock:
        code, _ = git(ROOT, "checkout", "--", "Cargo.lock")
        print("Cargo.lock restored" if not code else "could not restore Cargo.lock")
        return code
    if not a.framework:
        ap.error("--framework is required")
    fw, fw_rev, fw_dirty = describe(a.framework, "tokenscope-core", "Framework")
    print(f"Framework {fw_rev}{' (uncommitted changes: the build uses them)' if fw_dirty else ''}")
    scan = None
    if a.scan:
        scan, scan_rev, scan_dirty = describe(a.scan, "tokenscope-scan", "Scan")
        print(f"Scan      {scan_rev}{' (uncommitted changes: the build uses them)' if scan_dirty else ''}")
    text = config(fw, scan)
    if a.write:
        target = ROOT / "target"
        target.mkdir(exist_ok=True)
        path = target / "local-integration.toml"
        path.write_text(text)
        print(f"wrote {path}\nuse: cargo --config {path.relative_to(ROOT)} test -p tokenscope-cli\nafterwards: python3 scripts/local-integration.py --restore-lock")
    else:
        print(text, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
