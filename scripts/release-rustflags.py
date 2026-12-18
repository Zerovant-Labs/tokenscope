#!/usr/bin/env python3
"""Print the RUSTFLAGS for a deterministic release build: every absolute path of this machine is remapped.

    RUSTFLAGS="$(python3 scripts/release-rustflags.py)" cargo build --release --locked -p tokenscope-cli

Remapped (more specific prefixes come last, because rustc uses the last match):
  the home directory                     -> /home/builder
  the Cargo home registry sources        -> /cargo/registry
  the Cargo home git checkouts           -> /cargo/git, and each private Framework/Scan checkout -> /deps/<name>
  the Rust standard library sources      -> /rustc
  the repository being built             -> /src
The same source built at any path, by any user, on Linux or macOS, then embeds the same paths. Nothing here reads a secret.
Use --check BINARY to fail if a binary still contains this machine's home directory or build root. Paths of the Solana
platform-tools build tree (<home>/work/platform-tools/..., compiled into the Solana runtime libraries on a hosted runner) are third-party
and are not counted; every other use of the home directory is.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def flags(root=ROOT, home=None, cargo_home=None, sysroot=None):
    home = Path(home or Path.home())
    cargo_home = Path(cargo_home or os.environ.get("CARGO_HOME") or home / ".cargo")
    if sysroot is None:
        sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
    maps = [(home, "/home/builder")]
    for reg in sorted((cargo_home / "registry/src").glob("*")):
        maps.append((reg, "/cargo/registry"))
    checkouts = cargo_home / "git/checkouts"
    maps.append((checkouts, "/cargo/git"))
    for repo in sorted(checkouts.glob("tokenscope-*")):
        for rev in sorted(repo.glob("*")):
            maps.append((rev, "/deps/" + re.sub(r"-[0-9a-f]{16}$", "", repo.name)))
    maps.append((Path(sysroot) / "lib/rustlib/src/rust", "/rustc"))
    maps.append((Path(root), "/src"))
    return " ".join(f"--remap-path-prefix={src}={dst}" for src, dst in maps)


THIRD_PARTY = "/work/platform-tools/"


def leaks(data, home, root):
    """Occurrences of the home directory or the build root in `data`, ignoring the third-party platform-tools tree."""
    found = []
    for prefix in (str(root), str(home)):
        needle = prefix.encode()
        start = 0
        while (i := data.find(needle, start)) != -1:
            start = i + len(needle)
            if not data[start:start + len(THIRD_PARTY)] == THIRD_PARTY.encode():
                found.append(prefix)
                break
    return found


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", type=Path, metavar="BINARY")
    a = ap.parse_args()
    if a.check:
        bad = leaks(a.check.read_bytes(), Path.home(), ROOT)
        for p in bad:
            print(f"FAIL {a.check.name} embeds {p}")
        return 1 if bad else 0
    print(flags())
    return 0


if __name__ == "__main__":
    sys.exit(main())
