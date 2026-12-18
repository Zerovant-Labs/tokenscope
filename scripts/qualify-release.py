#!/usr/bin/env python3
"""One offline pre-release qualification command (R15, R19, R20, V11). Standard library; it runs the existing checks.

    python3 scripts/qualify-release.py [--release-dir DIR] [--receipt FILE ...] [--c04 FILE --c06 FILE] [--json]

It reuses, and does not reimplement, check-dependency-review.py (strict), bootstrap-components.py --verify-metadata (component
pins, lock and asset digests), check-dispositions.py (the external-evidence register), sign-release.py verify (signature and
file list) and check-release-evidence.py (checksums, SBOM and provenance against Cargo.lock). Nothing touches the network, signs,
tags or publishes.

Each stage reports one of:
  PASS              the check ran and held
  FAIL              the check ran and was refused: fix it before a release
  MISSING-EXTERNAL  evidence only a person or a platform can supply (a maintainer key, an independent clean-machine receipt,
                    the C04 and C06 receipts). The tool names exactly what is missing and never treats absence as a pass
  NOT-RUN           needs --release-dir (a directory produced by package-release.py), which was not given

Exit status: 0 every stage passed, 1 a stage failed, 2 bad usage, 3 nothing failed but external evidence is missing or a stage
was not run. 3 is the expected result today: it means "not releasable yet", and the report says why.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "scripts"
PASS, FAIL, MISSING, NOT_RUN = "PASS", "FAIL", "MISSING-EXTERNAL", "NOT-RUN"


def run(args, cwd=ROOT, env=None):
    done = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env, timeout=600)
    return done.returncode, (done.stdout + done.stderr).strip()


def last_line(text):
    lines = [line for line in text.splitlines() if line.strip()]
    return lines[-1] if lines else ""


def head_revision():
    code, out = run(["git", "rev-parse", "HEAD"])
    return out if code == 0 and re.fullmatch(r"[0-9a-f]{40}", out) else None


def signers(root=ROOT):
    """Public keys listed for release verification, ignoring comments."""
    path = root / "integration" / "release-signers"
    if not path.exists():
        return []
    return [line for line in path.read_text().splitlines() if line.strip() and not line.lstrip().startswith("#")]


def stage_dependency_review():
    code, out = run([sys.executable, str(SCRIPTS / "check-dependency-review.py"), "--strict"])
    return (PASS if code == 0 else FAIL), last_line(out) if code == 0 else out.replace("\n", "; ")


def stage_component_pins():
    code, out = run([sys.executable, str(SCRIPTS / "bootstrap-components.py"), "--verify-metadata"])
    return (PASS if code == 0 else FAIL), "component pins, Cargo.lock digest and asset digests verified" if code == 0 else out.replace("\n", "; ")


def stage_register():
    code, out = run([sys.executable, str(SCRIPTS / "check-dispositions.py")])
    return (PASS if code == 0 else FAIL), last_line(out)


def stage_signing_readiness(release_dir, revision):
    keys = signers()
    if not keys:
        return MISSING, "R15 identity: integration/release-signers lists no maintainer key, so no signature can verify. Generate none here; the owner supplies a public key in a reviewed change"
    if release_dir is None:
        return NOT_RUN, f"{len(keys)} signer key(s) listed; give --release-dir to verify a signed release"
    if not (release_dir / "release.sha256.sig").exists():
        return MISSING, "R15: the release directory is not signed (release.sha256.sig absent); signing is an offline owner action"
    args = [sys.executable, str(SCRIPTS / "sign-release.py"), "verify", str(release_dir), "--repo", str(ROOT)]
    if revision:
        args += ["--expect-revision", revision]
    code, out = run(args)
    return (PASS if code == 0 else FAIL), "signature, file list and release identity verified" if code == 0 else out.replace("\n", "; ")


def stage_release_files(release_dir, revision):
    """Checksum sidecars, SBOM and provenance of a packaged release."""
    if release_dir is None:
        return NOT_RUN, "give --release-dir (the output of scripts/package-release.py) to check checksums, SBOM and provenance"
    archives = sorted(release_dir.glob("*.tar.gz"))
    if not archives:
        return FAIL, "no archive (*.tar.gz) in the release directory"
    problems = []
    for path in sorted(p for p in release_dir.iterdir() if p.is_file() and not p.name.endswith(".sha256") and not p.name.startswith("release.")):
        sidecar = release_dir / (path.name + ".sha256")
        if not sidecar.exists():
            problems.append(f"{path.name}: no checksum sidecar")
        elif sidecar.read_text().split()[:1] != [hashlib.sha256(path.read_bytes()).hexdigest()]:
            problems.append(f"{path.name}: checksum differs from its sidecar")
    if not revision:
        problems.append("cannot read the git revision")
    if problems:
        return FAIL, "; ".join(problems)
    env = dict(os.environ, GITHUB_SHA=revision)
    code, out = run([sys.executable, str(SCRIPTS / "check-release-evidence.py"), str(ROOT)], cwd=release_dir, env=env)
    return (PASS if code == 0 else FAIL), last_line(out) if code == 0 else last_line(out) or "check-release-evidence refused the files"


def stage_clean_machine(receipts, revision):
    """R19 and V11: an independent human's receipt per supported OS for this revision."""
    if not receipts:
        return MISSING, "R19/V11 platform and review: no independent clean-machine receipt (Linux x86-64 and macOS arm64) given with --receipt. An agent or maintainer run does not count"
    problems, seen = [], set()
    for path in receipts:
        text = path.read_text() if path.is_file() else ""
        if not text:
            problems.append(f"{path.name}: unreadable or empty")
            continue
        if "UNATTRIBUTED DRAFT" in text:
            problems.append(f"{path.name}: still an unattributed draft")
        if "independent-human" not in text:
            problems.append(f"{path.name}: not recorded as an independent-human run")
        if revision and revision not in text:
            problems.append(f"{path.name}: does not name revision {revision[:12]}")
        low = text.lower()
        seen |= {name for name, words in (("linux", ("linux",)), ("macos", ("macos", "darwin"))) if any(w in low for w in words)}
    if problems:
        return FAIL, "; ".join(problems)
    if seen != {"linux", "macos"}:
        return MISSING, "receipts cover " + (", ".join(sorted(seen)) or "no named OS") + "; both Linux and macOS are required"
    return PASS, f"{len(receipts)} attributed receipt(s) name this revision and both OS families (a person still judges their content)"


def stage_distribution_receipts(c04, c06):
    """R20: the owner's C04 and C06 receipts for this release."""
    missing = [name for name, path in (("C04", c04), ("C06", c06)) if path is None]
    if missing:
        return MISSING, "R20 owner: " + " and ".join(missing) + " receipt not given (--c04, --c06); public export must contain only cleared inputs"
    empty = [str(p) for p in (c04, c06) if not p.is_file() or not p.read_text().strip()]
    return (FAIL, "empty or unreadable: " + ", ".join(empty)) if empty else (PASS, "C04 and C06 receipts present (their content is the owner's judgement)")


def qualify(release_dir=None, receipts=(), c04=None, c06=None):
    revision = head_revision()
    plan = (
        ("dependency-review", "R15/O21", lambda: stage_dependency_review()),
        ("component-pins", "R04", lambda: stage_component_pins()),
        ("evidence-register", "register", lambda: stage_register()),
        ("signing-readiness", "R15", lambda: stage_signing_readiness(release_dir, revision)),
        ("checksums-sbom-provenance", "R15", lambda: stage_release_files(release_dir, revision)),
        ("clean-machine-receipts", "R19/V11", lambda: stage_clean_machine(list(receipts), revision)),
        ("distribution-receipts", "R20", lambda: stage_distribution_receipts(c04, c06)),
    )
    stages = []
    for name, task, fn in plan:
        status, detail = fn()
        stages.append({"stage": name, "task": task, "status": status, "detail": detail})
    return {"revision": revision, "offline": True, "stages": stages, "exit": exit_code(stages)}


def exit_code(stages):
    states = {s["status"] for s in stages}
    return 1 if FAIL in states else 3 if states & {MISSING, NOT_RUN} else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--release-dir", type=Path)
    parser.add_argument("--receipt", type=Path, action="append", default=[])
    parser.add_argument("--c04", type=Path)
    parser.add_argument("--c06", type=Path)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    if args.release_dir is not None and not args.release_dir.is_dir():
        print(f"not a directory: {args.release_dir}", file=sys.stderr)
        return 2
    report = qualify(args.release_dir.resolve() if args.release_dir else None, args.receipt, args.c04, args.c06)
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print(f"pre-release qualification (offline) at {(report['revision'] or 'unknown')[:12]}")
        for s in report["stages"]:
            print(f"  [{s['status']:<16}] {s['stage']} ({s['task']}): {s['detail']}")
        verdict = {0: "qualified", 1: "NOT qualified: a check failed", 3: "NOT qualified: external evidence is missing or a stage did not run"}[report["exit"]]
        print(verdict)
    return report["exit"]


if __name__ == "__main__":
    sys.exit(main())
