#!/usr/bin/env python3
"""One offline pre-release qualification command (R15, R19, R20, V11). Standard library; it runs the existing checks.

    python3 scripts/qualify-release.py [--release-dir DIR] [--revision SHA] [--receipt FILE ...] [--c04 FILE] [--c06 FILE]
                                       [--exception FILE ...] [--json]

It reuses, and does not reimplement, check-dependency-review.py (strict), bootstrap-components.py --verify-metadata (component
pins, lock and asset digests), check-dispositions.py (the external-evidence register), sign-release.py verify (signature and
file list) and check-release-evidence.py (checksums, SBOM and provenance against Cargo.lock). Nothing touches the network, signs,
tags or publishes.

Each stage reports one of:
  PASS              satisfied: the check ran and held, or structured evidence bound to this revision was verified
  EXCEPTED          not satisfied, but a structured owner exception bound to this exact revision and to the digests of every
                    archive in the release directory covers it. An exception is never evidence and never reads as PASS
  FAIL              the check ran and was refused, or evidence was given and does not hold (an unstructured file, a different
                    revision, a different lock or pin, an exception that does not bind to these archives): fix it
  MISSING-EXTERNAL  evidence only a person or a platform can supply (a maintainer key, an independent clean-machine receipt,
                    the C04 and C06 receipts). The tool names exactly what is missing and never treats absence as a pass
  NOT-RUN           needs --release-dir (a directory produced by package-release.py), which was not given

Evidence is structured JSON. --c06 takes the private Verify receipt (product_revision, inputs_digest, passed, pins and lock must
match this tree). --c04 takes {"kind": "C04", "revision", "snapshot_sha256", "run_url", "conclusion": "success"}, and the public
snapshot named in integration/public-snapshot.toml must contain this tree's Framework and Scan revisions. --exception takes
{"kind": "exception", "requirement": "R19"|"V11"|"C04"|"C06", "revision", "archive_sha256": [...], "authorized_by", "reference"}.
R15 (a maintainer signing key) cannot be excepted. Text files are not evidence.

--revision names the candidate when it is not HEAD; it must be an ancestor of HEAD with the same Cargo.lock and component pins.

Exit status: 0 every stage satisfied, 1 a stage failed, 2 bad usage, 3 nothing failed but external evidence is missing or a stage
was not run, 4 nothing failed or is missing, but at least one requirement stands on an owner exception. 3 is the expected result
for an unsigned candidate: it means "not releasable yet", and the report says why.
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
PASS, EXCEPTED, FAIL, MISSING, NOT_RUN = "PASS", "EXCEPTED", "FAIL", "MISSING-EXTERNAL", "NOT-RUN"
REQUIRED_CHECKS = {"fmt", "clippy", "clippy-fault-injection", "fixtures", "web-rebuild", "tests", "release-check",
                   "package-evidence", "doctor", "terminal", "cargo-audit", "live-demo", "sc02-scan-case", "invariant-audit"}
EXCEPTABLE = {"R19", "V11", "C04", "C06"}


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


def archive_digests(release_dir):
    return sorted(hashlib.sha256(p.read_bytes()).hexdigest() for p in release_dir.glob("*.tar.gz")) if release_dir else []


def load_json(path):
    try:
        data = json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return None
    return data if isinstance(data, dict) else None


def read_toml(path):
    import tomllib
    try:
        return tomllib.loads(Path(path).read_text())
    except (OSError, ValueError):
        return {}


def context(release_dir, revision):
    pins = read_toml(ROOT / "integration/components.toml")
    lock = hashlib.sha256((ROOT / "Cargo.lock").read_bytes()).hexdigest() if (ROOT / "Cargo.lock").exists() else None
    return {"revision": revision, "archives": archive_digests(release_dir), "lock": lock,
            "pins": {n: (pins.get(n) or {}).get("rev") for n in ("framework", "scan", "web")},
            "snapshot": read_toml(ROOT / "integration/public-snapshot.toml")}


def check_exception(requirement, exceptions, ctx):
    """None when no exception names the requirement; otherwise (PASS-equivalent EXCEPTED | FAIL, detail)."""
    mine = [e for e in exceptions if isinstance(e, dict) and e.get("requirement") == requirement]
    if not mine:
        return None
    e = mine[0]
    problems = []
    if e.get("kind") != "exception":
        problems.append("kind is not 'exception'")
    if requirement not in EXCEPTABLE:
        problems.append(f"{requirement} cannot be excepted")
    if not ctx["revision"] or e.get("revision") != ctx["revision"]:
        problems.append(f"names revision {str(e.get('revision'))[:12]}, not {str(ctx['revision'])[:12]}")
    bound = e.get("archive_sha256")
    if not ctx["archives"]:
        problems.append("no archive in the release directory to bind to")
    elif not isinstance(bound, list) or not set(ctx["archives"]) <= set(bound):
        problems.append("archive_sha256 does not list every archive digest of this release directory")
    if not e.get("authorized_by") or not e.get("reference"):
        problems.append("authorized_by and reference are required")
    if problems:
        return FAIL, f"exception for {requirement} does not bind: " + "; ".join(problems)
    return EXCEPTED, f"{requirement}: owner exception ({e['authorized_by']}; {e['reference']}) bound to revision {ctx['revision'][:12]} and {len(ctx['archives'])} archive digest(s); not evidence"


def evaluate_c06(path, ctx):
    data = load_json(path)
    if data is None:
        return FAIL, f"C06: {Path(path).name} is not a structured receipt (JSON object); an exception or a note is not evidence"
    if data.get("kind") == "exception":
        return None
    problems = []
    if data.get("product_revision") != ctx["revision"]:
        problems.append(f"receipt is for {str(data.get('product_revision'))[:12]}, not {str(ctx['revision'])[:12]}")
    if not re.fullmatch(r"[0-9a-f]{64}", str(data.get("inputs_digest", ""))):
        problems.append("no inputs_digest")
    missing = sorted(REQUIRED_CHECKS - set(data.get("passed") or []))
    if missing:
        problems.append("required checks not recorded as passed: " + ", ".join(missing))
    if data.get("cargo_lock_sha256") != ctx["lock"]:
        problems.append("receipt's lock differs from this tree's Cargo.lock")
    if {n: (data.get("pins") or {}).get(n) for n in ctx["pins"]} != ctx["pins"]:
        problems.append("receipt's component pins differ from integration/components.toml")
    if not str(data.get("credentials_during_verification", "")).startswith("none"):
        problems.append("receipt does not record that no credentials were present")
    if data.get("reused") and not data.get("reused_from_run"):
        problems.append("a reused receipt must name the run it relies on")
    if problems:
        return FAIL, "C06: " + "; ".join(problems)
    return PASS, f"C06: receipt for {ctx['revision'][:12]} with inputs digest {data['inputs_digest'][:12]} and all {len(REQUIRED_CHECKS)} checks"


def evaluate_c04(path, ctx):
    data = load_json(path)
    if data is None:
        return FAIL, f"C04: {Path(path).name} is not a structured receipt (JSON object); an exception or a note is not evidence"
    if data.get("kind") == "exception":
        return None
    snap, problems = ctx["snapshot"], []
    if data.get("kind") != "C04":
        problems.append("kind is not 'C04'")
    if data.get("revision") != ctx["revision"]:
        problems.append(f"names revision {str(data.get('revision'))[:12]}, not {str(ctx['revision'])[:12]}")
    if data.get("conclusion") != "success" or not str(data.get("run_url", "")).startswith("https://github.com/"):
        problems.append("no successful public run recorded")
    if data.get("snapshot_sha256") != snap.get("sha256"):
        problems.append("snapshot digest differs from integration/public-snapshot.toml")
    if (snap.get("framework_rev"), snap.get("scan_rev")) != (ctx["pins"]["framework"], ctx["pins"]["scan"]):
        problems.append("the public snapshot does not contain this tree's Framework and Scan revisions, so a public run cannot verify this candidate")
    if problems:
        return FAIL, "C04: " + "; ".join(problems)
    return PASS, f"C04: successful public run on snapshot {snap['sha256'][:12]} covering this tree's pins"


def worst(results):
    for state in (FAIL, MISSING, NOT_RUN, EXCEPTED, PASS):
        if any(r[0] == state for r in results):
            return state
    return PASS


def stage_distribution_receipts(c04, c06, exceptions=(), ctx=None):
    """R20: C04 and C06, each satisfied by a bound receipt, covered by a bound owner exception, or missing."""
    ctx = ctx or context(None, head_revision())
    exceptions = [e for e in exceptions if isinstance(e, dict)]
    results = []
    for name, path, evaluate in (("C04", c04, evaluate_c04), ("C06", c06, evaluate_c06)):
        outcome = evaluate(path, ctx) if path is not None else None
        if outcome is None:
            outcome = check_exception(name, exceptions, ctx)
        if outcome is None:
            outcome = (MISSING, f"{name}: no receipt (--{name.lower()}) and no owner exception")
        results.append(outcome)
    return worst(results), "; ".join(f"{r[1]}" for r in results)


def stage_clean_machine(receipts, revision, exceptions=(), ctx=None):
    """R19 and V11: an independent human's receipt per supported OS for this revision, or bound owner exceptions for both."""
    ctx = ctx or {"revision": revision, "archives": [], "lock": None, "pins": {}, "snapshot": {}}
    exceptions = [e for e in exceptions if isinstance(e, dict)]
    if not receipts:
        results = [check_exception(r, exceptions, ctx) or (MISSING, f"{r}: no independent clean-machine receipt and no owner exception") for r in ("R19", "V11")]
        if all(r[0] == MISSING for r in results):
            return MISSING, "R19/V11 platform and review: no independent clean-machine receipt (Linux x86-64 and macOS arm64) given with --receipt, and no owner exception. An agent or maintainer run does not count"
        return worst(results), "; ".join(r[1] for r in results)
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


def stage_revision(candidate):
    """The candidate is HEAD, or an ancestor of HEAD whose lock and component pins are unchanged."""
    head = head_revision()
    if not candidate or not re.fullmatch(r"[0-9a-f]{40}", candidate):
        return FAIL, "the candidate revision is not a full commit SHA"
    if candidate == head:
        return PASS, f"candidate is HEAD {candidate[:12]}"
    if run(["git", "merge-base", "--is-ancestor", candidate, "HEAD"])[0] != 0:
        return FAIL, f"{candidate[:12]} is not an ancestor of HEAD, so the checks below would describe a different tree"
    code, _ = run(["git", "diff", "--quiet", candidate, "HEAD", "--", "Cargo.lock", "integration/components.toml"])
    if code != 0:
        return FAIL, f"Cargo.lock or the component pins changed between {candidate[:12]} and HEAD"
    return PASS, f"candidate {candidate[:12]} is an ancestor of HEAD with the same Cargo.lock and component pins"


def qualify(release_dir=None, receipts=(), c04=None, c06=None, exceptions=(), revision=None):
    revision = revision or head_revision()
    ctx = context(release_dir, revision)
    loaded = [load_json(p) or {"unreadable": str(p)} for p in exceptions]
    plan = (
        ("revision", "binding", lambda: stage_revision(revision)),
        ("dependency-review", "R15/O21", lambda: stage_dependency_review()),
        ("component-pins", "R04", lambda: stage_component_pins()),
        ("evidence-register", "register", lambda: stage_register()),
        ("signing-readiness", "R15", lambda: stage_signing_readiness(release_dir, revision)),
        ("checksums-sbom-provenance", "R15", lambda: stage_release_files(release_dir, revision)),
        ("clean-machine-receipts", "R19/V11", lambda: stage_clean_machine(list(receipts), revision, loaded, ctx)),
        ("distribution-receipts", "R20", lambda: stage_distribution_receipts(c04, c06, loaded, ctx)),
    )
    stages = []
    for name, task, fn in plan:
        status, detail = fn()
        stages.append({"stage": name, "task": task, "status": status, "detail": detail})
    return {"revision": revision, "offline": True, "stages": stages, "exit": exit_code(stages)}


def exit_code(stages):
    states = {s["status"] for s in stages}
    return 1 if FAIL in states else 3 if states & {MISSING, NOT_RUN} else 4 if EXCEPTED in states else 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--release-dir", type=Path)
    parser.add_argument("--receipt", type=Path, action="append", default=[])
    parser.add_argument("--c04", type=Path)
    parser.add_argument("--c06", type=Path)
    parser.add_argument("--exception", type=Path, action="append", default=[])
    parser.add_argument("--revision")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    if args.release_dir is not None and not args.release_dir.is_dir():
        print(f"not a directory: {args.release_dir}", file=sys.stderr)
        return 2
    report = qualify(args.release_dir.resolve() if args.release_dir else None, args.receipt, args.c04, args.c06, args.exception, args.revision)
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print(f"pre-release qualification (offline) at {(report['revision'] or 'unknown')[:12]}")
        for s in report["stages"]:
            print(f"  [{s['status']:<16}] {s['stage']} ({s['task']}): {s['detail']}")
        verdict = {0: "qualified", 1: "NOT qualified: a check failed", 3: "NOT qualified: external evidence is missing or a stage did not run",
                   4: "qualified ONLY WITH OWNER EXCEPTIONS: the excepted requirements are not satisfied"}[report["exit"]]
        print(verdict)
    return report["exit"]


if __name__ == "__main__":
    sys.exit(main())
