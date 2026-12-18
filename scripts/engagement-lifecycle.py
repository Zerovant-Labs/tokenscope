#!/usr/bin/env python3
"""End-to-end SYNTHETIC assessment lifecycle (S09, S16, O05). Standard library; reuses the record and evidence checkers.

    python3 scripts/engagement-lifecycle.py [--keep DIR] [--json]

Builds one synthetic engagement in a temporary directory and walks it through every stage:

  1 intake         scope, authority, target digest              (check-engagement-records.py intake)
  2 evidence       scoped evidence bundle, pinned revision      (check-evidence-bundle.py create/verify)
  3 findings       human-led source review with findings        (review)
  4 report v1      approval and delivery receipt                (receipt)
  5 remediation    fix revision and a second evidence bundle    (check-evidence-bundle.py compare)
  6 retest         evidence-based retest of one finding         (retest, then receipt for report v2)
  7 withdrawal     report v1 superseded by v2                   (withdrawal)

Each record must pass its own validator, and then `consistency()` checks the stages against one another: one engagement reference,
the same revisions and digests passed from stage to stage, finding ids that exist, evidence bundles that verify and differ, delivery
before withdrawal, retention within 30 days of closure, and a reviewer who is never the assessor. Every name, digest and revision is
synthetic. Nothing is sent, signed or delivered, and no real customer record is created. A passing run shows the records agree with
one another; it does not show an assessment was good, and a person still approves each real report.

Exit status: 0 consistent, 1 a record or a cross-stage link is refused, 2 bad usage.
"""

import argparse
import datetime
import hashlib
import importlib.util
import io
import json
import sys
import tempfile
from contextlib import redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


records = load("check-engagement-records")
bundles = load("check-evidence-bundle")
REF = "ENG-SYN-LIFE-1"
ORIGINAL_REV, FIX_REV = "1" * 40, "2" * 40
D = datetime.date.fromisoformat


def sha(data):
    return hashlib.sha256(data).hexdigest()


def write_bundle(directory, revision, program, notes):
    directory.mkdir(parents=True)
    (directory / "program.so").write_bytes(program)
    (directory / "run-results.json").write_text(json.dumps(notes, sort_keys=True))
    with redirect_stdout(io.StringIO()):
        bundles.create(directory, revision, "synthetic")
    return bundles.digest(directory / bundles.MANIFEST)


def build(root):
    """Create every stage's record and evidence for one synthetic engagement. Returns the world as a dict."""
    root = Path(root)
    before, after = root / "evidence-v1", root / "evidence-v2"
    program_v1, program_v2 = b"synthetic program v1", b"synthetic program v2 (fixed)"
    before_digest = write_bundle(before, ORIGINAL_REV, program_v1, {"INV-ACCT-001": "violated"})
    after_digest = write_bundle(after, FIX_REV, program_v2, {"INV-ACCT-001": "held"})

    intake = records.EXAMPLES["intake"] | {
        "engagement_reference": REF,
        "target": {"program_id": "SynthProgram1111111111111111111111111111111", "source_revision": ORIGINAL_REV, "elf_sha256": sha(program_v1)},
        "window": {"start": "2026-12-20", "end": "2026-12-27"}}
    review = records.EXAMPLES["review"] | {
        "scope_record_ref": REF, "commit": ORIGINAL_REV, "repository": "synthetic/escrow",
        "findings": [{"id": "F-SYN-001", "area": "account validation", "file": "src/lib.rs", "line": 10,
                      "evidence": "synthetic: owner check absent on the vault account", "disposition": "report"}]}
    report_v1 = {
        "engagement_reference": REF, "report_version": 1, "manifest_sha256": before_digest, "disposition": "approved",
        "assessor_role": "assessor", "reviewer_role": "reviewer", "human_approval": True, "delivered": True,
        "method": "access-controlled", "recipient_role": "customer security lead", "date": "2026-12-28",
        "retention_deletion_date": "2027-01-20", "second_channel_digest": True,
        "claims_certification": False, "claims_guarantee": False, "real_customer": False}
    retest = records.EXAMPLES["retest"] | {
        "engagement_reference": REF, "finding_id": "F-SYN-001", "original_revision": ORIGINAL_REV, "retest_revision": FIX_REV,
        "before_evidence_manifest_sha256": before_digest, "after_evidence_manifest_sha256": after_digest}
    report_v2 = report_v1 | {
        "report_version": 2, "manifest_sha256": after_digest, "kind": "retest", "human_retest_approval": True,
        "original_manifest_sha256": before_digest, "fix_revision": FIX_REV, "artifact_sha256": sha(program_v2),
        "date": "2027-01-10", "retention_deletion_date": "2027-01-25"}
    withdrawal = records.EXAMPLES["withdrawal"] | {
        "engagement_reference": REF, "report_version": 1, "manifest_sha256": before_digest, "action": "superseded",
        "superseded_by_version": 2, "date": "2027-01-11", "closure_date": "2027-01-11"}
    return {"dirs": {"before": before, "after": after},
            "records": {"intake": intake, "review": review, "report_v1": report_v1, "retest": retest, "report_v2": report_v2, "withdrawal": withdrawal}}


KIND = {"intake": "intake", "review": "review", "report_v1": "receipt", "retest": "retest", "report_v2": "receipt", "withdrawal": "withdrawal"}


def stage_problems(world):
    """Each record against its own validator."""
    return [f"{name}: {p}" for name, rec in world["records"].items() for p in records.KINDS[KIND[name]](rec)]


def consistency(world):
    """Cross-stage links. Returns a list of problems; empty means the stages agree."""
    r, p = world["records"], []
    intake, review, v1, retest, v2, wd = (r[k] for k in ("intake", "review", "report_v1", "retest", "report_v2", "withdrawal"))
    refs = {intake["engagement_reference"], v1["engagement_reference"], retest["engagement_reference"], v2["engagement_reference"], wd["engagement_reference"], review["scope_record_ref"]}
    if len(refs) != 1:
        p.append(f"stages name different engagements: {sorted(refs)}")
    manifests = {}
    for label, directory in world["dirs"].items():
        try:
            manifest, issues = bundles.problems(directory)
        except SystemExit as error:
            p.append(f"{label} evidence: {error}")
            continue
        manifests[label] = manifest
        p.extend(f"{label} evidence {i}" for i in issues)
        manifests[label + "_digest"] = bundles.digest(directory / bundles.MANIFEST)
    if "before" in manifests and "after" in manifests:
        b, a = manifests["before"], manifests["after"]
        if b["revision"] != intake["target"]["source_revision"]:
            p.append("the first evidence bundle is pinned to a revision other than the intake's source revision")
        if b["files"].get("program.so") != intake["target"]["elf_sha256"]:
            p.append("the program in the first evidence bundle is not the program digest recorded at intake")
        if a["revision"] != retest["retest_revision"]:
            p.append("the second evidence bundle is not pinned to the retest revision")
        if a["files"] == b["files"] or a["revision"] == b["revision"]:
            p.append("before and after evidence are identical: no remediation is shown")
        if manifests["before_digest"] != retest["before_evidence_manifest_sha256"] or manifests["before_digest"] != v1["manifest_sha256"]:
            p.append("the original report and the retest do not name the first evidence manifest digest")
        if manifests["after_digest"] != retest["after_evidence_manifest_sha256"] or manifests["after_digest"] != v2["manifest_sha256"]:
            p.append("the retest report and the retest do not name the second evidence manifest digest")
        if a["files"].get("program.so") != v2["artifact_sha256"]:
            p.append("the retest report's artifact is not the remediated program in the second bundle")
    if review["commit"] != intake["target"]["source_revision"]:
        p.append("the source review covers a different revision than the intake scoped")
    if retest["finding_id"] not in {f.get("id") for f in review["findings"]}:
        p.append("the retest names a finding that the review did not record")
    if retest["original_revision"] != intake["target"]["source_revision"] or v2["fix_revision"] != retest["retest_revision"]:
        p.append("revisions do not carry from intake to retest to the retest report")
    if v2["original_manifest_sha256"] != v1["manifest_sha256"] or v2["report_version"] != v1["report_version"] + 1:
        p.append("report v2 does not follow report v1 (its original manifest and version must)")
    if wd["manifest_sha256"] != v1["manifest_sha256"] or wd["report_version"] != v1["report_version"]:
        p.append("the withdrawal does not name report v1's version and manifest")
    if wd.get("action") == "superseded" and wd.get("superseded_by_version") != v2["report_version"]:
        p.append("the withdrawal is superseded by a version that is not report v2")
    roles = {(x.get("assessor_role"), x.get("reviewer_role")) for x in (intake, v1, retest, v2, wd)}
    if len(roles) != 1:
        p.append("assessor and reviewer roles change between stages")
    if any(x.get("real_customer") is not False for x in r.values()):
        p.append("a record is marked as a real customer: this lifecycle is synthetic only")
    try:
        start, end = D(intake["window"]["start"]), D(intake["window"]["end"])
        d1, d2, dw = D(v1["date"]), D(v2["date"]), D(wd["date"])
        closure = D(wd["closure_date"])
        if not (start <= end < d1 < d2 <= dw <= closure):
            p.append("stages are out of order: window, report v1, report v2, withdrawal and closure must follow in that order")
        for label, x in (("report v1", v1), ("report v2", v2)):
            if (D(x["retention_deletion_date"]) - closure).days > records.MAX_RETENTION_DAYS:
                p.append(f"{label} is kept more than {records.MAX_RETENTION_DAYS} days after closure")
        if d1 > dw:
            p.append("report v1 was delivered after it was withdrawn")
    except (KeyError, ValueError) as error:
        p.append(f"a lifecycle date is missing or malformed ({error})")
    return p


def run(root):
    world = build(root)
    found = stage_problems(world) + consistency(world)
    return world, found


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--keep", type=Path, help="write the synthetic records and evidence here (must be new or empty)")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    with tempfile.TemporaryDirectory() as temp:
        root = args.keep or Path(temp)
        if args.keep and args.keep.exists() and any(args.keep.iterdir()):
            print("--keep must be a new or empty directory", file=sys.stderr)
            return 2
        root.mkdir(parents=True, exist_ok=True)
        world, found = run(root)
        if args.keep:
            for name, rec in world["records"].items():
                (root / f"{name}.json").write_text(json.dumps(rec, indent=2) + "\n")
    stages = ["intake", "evidence", "findings", "report v1", "remediation", "retest", "withdrawal"]
    if args.json:
        print(json.dumps({"stages": stages, "problems": found, "consistent": not found}, indent=2))
    else:
        print("synthetic lifecycle: " + " -> ".join(stages))
        for line in found:
            print("  -", line)
        print("lifecycle consistent" if not found else f"lifecycle refused: {len(found)} problem(s)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
