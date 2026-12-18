#!/usr/bin/env python3
"""Apply an M04 component adoption mechanically and check that nothing was missed. Standard library plus git and cargo.

    adopt-components.py --framework SHA --scan SHA --framework-checkout DIR            show the plan (changes nothing)
    adopt-components.py --framework SHA --scan SHA --framework-checkout DIR --apply     make the changes and verify them

--framework-checkout is a clone of the Framework repository at exactly the Framework revision; the tool refuses any other
HEAD. It moves, together: every Cargo.toml that depends on the Framework or Scan by git revision, the revisions and the fixtures
revision in integration/components.toml, the vendored fixture manifests (copied byte for byte from that clone) and their digests,
Cargo.lock (refreshed with cargo) and its recorded SHA-256. It then proves the result: the lock holds exactly one Framework
revision (the new one) and exactly one Scan revision, no old revision remains anywhere in the lock, and the metadata verifier passes.

It never touches the Web pin, integration/evaluation-sources.toml (export approval is the owner's separate decision), the frozen
public snapshot, or any receipt. It prints what still has to be written by hand. It does not commit.
"""

import argparse
import hashlib
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAMEWORK = "https://github.com/Zerovant-Labs/tokenscope-framework.git"
SCAN = "https://github.com/Zerovant-Labs/tokenscope-scan.git"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
MANIFESTS = ("SHA256SUMS", "anchor-darwin-arm64.SHA256SUMS", "anchor-linux-x86_64.SHA256SUMS")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def rewrite_manifest(text, framework, scan):
    """Replace the revision in every git dependency on the Framework or Scan. Returns (new text, count)."""
    count = 0

    def swap(url, rev):
        nonlocal text, count
        pattern = re.compile(r'(git = "' + re.escape(url) + r'",\s*rev = ")[0-9a-f]{40}(")')
        text, n = pattern.subn(lambda m: m.group(1) + rev + m.group(2), text)
        count += n

    swap(FRAMEWORK, framework)
    swap(SCAN, scan)
    return text, count


def set_in_section(text, section, key, value):
    """Set `key = "value"` inside [section]. Refuses if the key is not there exactly once."""
    lines, inside, hits = text.split("\n"), False, 0
    for i, line in enumerate(lines):
        if line.startswith("["):
            inside = line.strip() == f"[{section}]"
        elif inside and re.match(rf"{re.escape(key)}\s*=", line):
            lines[i] = f'{key} = "{value}"'
            hits += 1
    if hits != 1:
        raise SystemExit(f"refused: expected exactly one {key} in [{section}], found {hits}")
    return "\n".join(lines)


def lock_identities(lock_text):
    """The set of Framework revisions and Scan revisions the lock actually resolves."""
    revs = {"framework": set(), "scan": set()}
    for package in tomllib.loads(lock_text).get("package", []):
        source = package.get("source", "")
        for name, url in (("framework", FRAMEWORK), ("scan", SCAN)):
            match = re.fullmatch(r"git\+" + re.escape(url) + r"\?rev=([0-9a-f]{40})#([0-9a-f]{40})", source)
            if match:
                if match.group(1) != match.group(2):
                    raise SystemExit(f"refused: {package['name']} is locked to {match.group(2)} but declared as {match.group(1)}")
                revs[name].add(match.group(1))
    return revs


def check_lock(lock_text, framework, scan, olds):
    revs = lock_identities(lock_text)
    problems = []
    if revs["framework"] != {framework}:
        problems.append(f"the lock resolves Framework revisions {sorted(revs['framework'])}, expected only {framework}")
    if revs["scan"] != {scan}:
        problems.append(f"the lock resolves Scan revisions {sorted(revs['scan'])}, expected only {scan}")
    for old in olds:
        if old and old in lock_text:
            problems.append(f"the old revision {old} still appears in Cargo.lock")
    return problems


def manifests_files():
    out = subprocess.run(["git", "-C", str(ROOT), "ls-files", "*Cargo.toml"], capture_output=True, text=True, check=True).stdout.split()
    return [ROOT / name for name in out if re.search(r"tokenscope-(framework|scan)\.git", (ROOT / name).read_text())]


def run(*cmd):
    done = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(f"refused: {' '.join(cmd)} failed:\n{done.stdout}{done.stderr}")
    return done.stdout


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--framework", required=True)
    p.add_argument("--scan", required=True)
    p.add_argument("--framework-checkout", required=True, type=Path)
    p.add_argument("--apply", action="store_true")
    a = p.parse_args(argv)
    for name in ("framework", "scan"):
        if not HEX40.match(getattr(a, name)):
            p.error(f"--{name} must be a full 40-character commit")
    head = subprocess.run(["git", "-C", str(a.framework_checkout), "rev-parse", "HEAD"], capture_output=True, text=True)
    if head.returncode or head.stdout.strip() != a.framework:
        raise SystemExit(f"refused: --framework-checkout is at {head.stdout.strip() or 'no repository'}, not {a.framework}")
    dirty = subprocess.run(["git", "-C", str(a.framework_checkout), "status", "--porcelain", "--untracked-files=no"], capture_output=True, text=True).stdout
    if dirty.strip():
        raise SystemExit("refused: the Framework checkout has uncommitted changes")
    sources = {n: (a.framework_checkout / "fixtures" / n) for n in MANIFESTS}
    missing = [n for n, path in sources.items() if not path.is_file()]
    if missing:
        raise SystemExit(f"refused: the Framework checkout has no fixtures/{', '.join(missing)}")

    components = (ROOT / "integration/components.toml").read_text()
    old = tomllib.loads(components)
    olds = {old["framework"]["rev"], old["scan"]["rev"]} - {a.framework, a.scan}
    files = manifests_files()
    print(f"Framework {old['framework']['rev'][:8]} -> {a.framework[:8]}; Scan {old['scan']['rev'][:8]} -> {a.scan[:8]}")
    for path in files:
        print(f"  rewrite git revisions in {path.relative_to(ROOT)}")
    changed = [n for n, src in sources.items() if (ROOT / "integration/fixtures" / n).read_bytes() != src.read_bytes()]
    print(f"  vendored fixture manifests that change: {', '.join(changed) or 'none'}")
    print("  refresh Cargo.lock with cargo, record its SHA-256, then verify the metadata and the lock")
    print("  NOT touched: the Web pin, evaluation-sources.toml, the public snapshot, receipts")
    if not a.apply:
        print("plan only; add --apply to make these changes")
        return 0

    for path in files:
        new, n = rewrite_manifest(path.read_text(), a.framework, a.scan)
        if n == 0:
            raise SystemExit(f"refused: no revision rewritten in {path}")
        path.write_text(new)
    for name, src in sources.items():
        shutil.copyfile(src, ROOT / "integration/fixtures" / name)
    components = set_in_section(components, "framework", "rev", a.framework)
    components = set_in_section(components, "scan", "rev", a.scan)
    components = set_in_section(components, "fixtures", "rev", a.framework)
    components = set_in_section(components, "fixtures", "manifest_sha256", sha(sources["SHA256SUMS"].read_bytes()))
    components = set_in_section(components, "fixtures", "anchor_darwin_manifest_sha256", sha(sources["anchor-darwin-arm64.SHA256SUMS"].read_bytes()))
    components = set_in_section(components, "fixtures", "anchor_linux_manifest_sha256", sha(sources["anchor-linux-x86_64.SHA256SUMS"].read_bytes()))
    (ROOT / "integration/components.toml").write_text(components)
    run("cargo", "metadata", "--format-version", "1")
    lock = (ROOT / "Cargo.lock").read_text()
    problems = check_lock(lock, a.framework, a.scan, olds)
    if problems:
        raise SystemExit("refused after cargo refreshed the lock:\n  " + "\n  ".join(problems))
    (ROOT / "integration/components.toml").write_text(set_in_section((ROOT / "integration/components.toml").read_text(), "product", "cargo_lock_sha256", sha(lock.encode())))
    run(sys.executable, "scripts/bootstrap-components.py", "--verify-metadata")
    print("applied and verified: one Framework revision, one Scan revision, metadata consistent")
    print("still to do by hand: the M04 receipt in docs/component-updates.md, the ledger, the export approval (owner), a private Verify run")
    return 0


if __name__ == "__main__":
    sys.exit(main())
