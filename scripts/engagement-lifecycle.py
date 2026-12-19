#!/usr/bin/env python3
"""End-to-end SYNTHETIC assessment lifecycle (S09, S16, O05). Standard library; reuses the record and evidence checkers.

    python3 scripts/engagement-lifecycle.py [--keep DIR] [--json]
    python3 scripts/engagement-lifecycle.py --from-walkthrough WEB.json --report1 FILE --report2 FILE [--keep DIR] [--json]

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

With --from-walkthrough the records are built from what a real run produced instead of invented values: the JSON that Web's
`pilot/walkthrough.mjs --json` printed, and the two pilot reports Scan wrote (the same files Web stored). The engagement id, the evidence
SHA-256 digests (each recomputed from the report file given, the way Web stores it), the observed program digests, the finding keys, and the review,
remediation and retest ids then travel through every stage and are checked against one another. The fixtures carry no source commit, so
the 40-character revision the evidence bundle must pin is a label derived from the program digest, and says so in the bundle note.

Exit status: 0 consistent, 1 a record or a cross-stage link is refused, 2 bad usage.
"""

import argparse
import datetime
import hashlib
import importlib.util
import io
import json
import re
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


def canonical(value):
    """Web's canonical JSON (sorted keys, no spaces), so a stored report's digest can be recomputed here."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def finding_key(f):
    return hashlib.sha256(f"{f['rule_id']}\0{f['instruction']}\0{f['title']}".encode()).hexdigest()[:16]


def stored_digest(document):
    """The digest Web records for a pilot report: the report with each finding keyed, Scan's rendered text dropped, canonical JSON."""
    report = json.loads(json.dumps(document["report"]))
    report["findings"] = [dict(f, key=finding_key(f)) for f in report["findings"]]
    return hashlib.sha256(canonical(report).encode()).hexdigest()


# The review record names an area from a fixed list; the pilot rule's own id stays in the finding's text and in Web's records.
AREA = {"FEE": "arithmetic"}


def label_revision(program_sha):
    """The pilot fixtures have no source commit; the bundle needs a 40-character pin, so one is derived from the program digest."""
    return hashlib.sha256(b"program-digest:" + program_sha.encode()).hexdigest()[:40]


def write_report_bundle(directory, revision, report_bytes):
    directory.mkdir(parents=True)
    (directory / "pilot-report.json").write_bytes(report_bytes)
    with redirect_stdout(io.StringIO()):
        bundles.create(directory, revision, "pilot report; revision is a label derived from the observed program digest, not a commit")
    return bundles.digest(directory / bundles.MANIFEST)


def build_from_walkthrough(root, web, path1, path2):
    """The same stages, built from the identifiers and digests a real Web run and Scan's reports carry."""
    root = Path(root)
    raw = {1: Path(path1).read_bytes(), 2: Path(path2).read_bytes()}
    reports = {n: json.loads(b)["report"] for n, b in raw.items()}
    ev = {e["report"]: e for e in web["evidence"]}
    first, second = web["program_digests"]["first"], web["program_digests"]["second"]
    rev1, rev2 = label_revision(first), label_revision(second)
    d1 = write_report_bundle(root / "evidence-v1", rev1, raw[1])
    d2 = write_report_bundle(root / "evidence-v2", rev2, raw[2])
    ref = "ENG-" + web["engagement_id"].split("_", 1)[-1].upper()
    findings = web["findings"]
    key = findings[0]["key"]
    intake = records.EXAMPLES["intake"] | {
        "engagement_reference": ref,
        "target": {"program_id": "SynthProgram1111111111111111111111111111111", "source_revision": rev1, "elf_sha256": first},
        "window": {"start": "2026-12-20", "end": "2026-12-27"}}
    review = records.EXAMPLES["review"] | {
        "scope_record_ref": ref, "commit": rev1, "repository": "synthetic/pilot-fixture",
        "findings": [{"id": f["key"], "area": AREA.get(f["rule_id"].split("-")[1] if "-" in f["rule_id"] else "", "architecture"), "file": "pilot-report.json", "line": 1,
                      "evidence": f"synthetic: {f['rule_id']}: {f['title']}", "disposition": "report"} for f in findings]}
    report_v1 = {
        "engagement_reference": ref, "report_version": 1, "manifest_sha256": d1, "disposition": "approved",
        "assessor_role": "assessor", "reviewer_role": "reviewer", "human_approval": True, "delivered": True,
        "method": "access-controlled", "recipient_role": "customer security lead", "date": "2026-12-28",
        "retention_deletion_date": "2027-01-20", "second_channel_digest": True,
        "claims_certification": False, "claims_guarantee": False, "real_customer": False}
    retest = records.EXAMPLES["retest"] | {
        "engagement_reference": ref, "finding_id": key, "original_revision": rev1, "retest_revision": rev2,
        "before_evidence_manifest_sha256": d1, "after_evidence_manifest_sha256": d2}
    report_v2 = report_v1 | {
        "report_version": 2, "manifest_sha256": d2, "kind": "retest", "human_retest_approval": True,
        "original_manifest_sha256": d1, "fix_revision": rev2, "artifact_sha256": second,
        "date": "2027-01-10", "retention_deletion_date": "2027-01-25"}
    withdrawal = records.EXAMPLES["withdrawal"] | {
        "engagement_reference": ref, "report_version": 1, "manifest_sha256": d1, "action": "superseded",
        "superseded_by_version": 2, "date": "2027-01-11", "closure_date": "2027-01-11"}
    return {"dirs": {"before": root / "evidence-v1", "after": root / "evidence-v2"},
            "program": {"before": first, "after": second},
            "walkthrough": {"web": web, "report_files": raw, "reports": reports, "evidence": ev},
            "records": {"intake": intake, "review": review, "report_v1": report_v1, "retest": retest, "report_v2": report_v2, "withdrawal": withdrawal}}


def authenticity_problems(web):
    """When Web recorded how each report's origin was established: it must name the recorded reports, and a signed run must be authenticated."""
    entries = web.get("authenticity")
    if entries is None:
        return []
    p = []
    if [e.get("pilot_report_id") for e in entries] != web["pilot_report_ids"]:
        p.append("the authenticity records do not name the pilot reports that were recorded, in order")
    for e in entries:
        if e.get("status") not in ("authenticated", "unauthenticated"):
            p.append(f"report {e.get('pilot_report_id')}: origin is {e.get('status')!r}; a rejected report must not be part of an engagement")
        elif e["status"] == "authenticated" and not (e.get("key_id") and e.get("signer") and e.get("signed_at")):
            p.append(f"report {e.get('pilot_report_id')}: authenticated without a key, signer and signing time")
    if web.get("signer_set_id") and any(e.get("status") != "authenticated" for e in entries):
        p.append("a signer set was registered but a report is not authenticated")
    return p


def monitoring_problems(web):
    """When monitor events were delivered: sequences ordered, acknowledged, and any retest request left approved but not run."""
    m = web.get("monitoring")
    if not m:
        return []
    p, seen = [], []
    for d in m.get("deliveries", []):
        try:
            seen.append((int(str(d["delivery_id"]).rsplit(":", 1)[1]), d["status"]))
        except (KeyError, ValueError, IndexError):
            p.append("a delivery has no '<subscription>:<sequence>' id or no acknowledgement status")
            continue
        if not re.fullmatch(r"[0-9a-f]{64}", str(d.get("content_sha256", ""))):
            p.append(f"delivery {d.get('delivery_id')}: no content digest")
    accepted = [n for n, st in seen if st == "accepted"]
    if not accepted:
        p.append("no monitor event was accepted")
    elif accepted != sorted(accepted) or m.get("last_sequence") != max(accepted):
        p.append("the receiver's last sequence is not the highest accepted sequence, or acceptances are out of order")
    if any(st != "approved_not_run" for st in m.get("retest_request_states", [])):
        p.append("a retest request is in a state other than approved_not_run: nothing here runs a retest")
    return p


def walkthrough_consistency(world):
    """Links that only exist when real records are used: the identifiers and digests Web and Scan produced."""
    w, p = world["walkthrough"], []
    web, ev, reports, raw = w["web"], w["evidence"], w["reports"], w["report_files"]
    r = world["records"]
    if not str(web.get("engagement_id", "")).startswith("eng_") or r["intake"]["engagement_reference"] != "ENG-" + web["engagement_id"][4:].upper():
        p.append("the engagement reference is not derived from the engagement id Web recorded")
    for n in (1, 2):
        if n not in ev:
            p.append(f"Web recorded no evidence for report {n}")
            continue
        if ev[n]["sha256"] != stored_digest(json.loads(raw[n])):
            p.append(f"report {n}: the digest Web recorded for its evidence is not the digest of the report given (recomputed from the file)")
        if ev[n]["observed_program_sha256"] != reports[n]["observed_program_sha256"]:
            p.append(f"report {n}: Web's observed program digest differs from the one in Scan's report")
        if ev[n]["pilot_report_id"] != web["pilot_report_ids"][n - 1]:
            p.append(f"report {n}: the evidence names a different pilot report than the one recorded")
    if (reports[1]["observed_program_sha256"], reports[2]["observed_program_sha256"]) != (web["program_digests"]["first"], web["program_digests"]["second"]):
        p.append("the program digests in Scan's reports are not the ones Web recorded")
    if reports[1]["observed_program_sha256"] == reports[2]["observed_program_sha256"]:
        p.append("both reports observed the same program: no remediation is shown")
    if reports[2]["retest"] != "digest_changed":
        p.append("Scan's second report does not say the program digest changed")
    keys = {f["key"] for f in web["findings"]}
    if keys != set(web["finding_keys"]):
        p.append("the findings listed differ from the finding keys recorded")
    for label, rep in (("first", reports[1]),):
        if not any(i["disposition"] == "unassessed" for i in rep["items"]):
            p.append(f"the {label} report lists nothing as unassessed")
    for f in web["findings"]:
        if f["review_id"] not in web["review_ids"] or f["remediation_id"] not in web["remediation_ids"] or f["retest_id"] not in web["retest_ids"]:
            p.append(f"finding {f['key']}: its review, remediation or retest id is not among those recorded")
        if f["final_status"] != "closed":
            p.append(f"finding {f['key']} is {f['final_status']}, not closed")
    p.extend(authenticity_problems(web))
    p.extend(monitoring_problems(web))
    if r["retest"]["finding_id"] not in keys or {x["id"] for x in r["review"]["findings"]} != keys:
        p.append("the review and retest records do not carry the same finding keys as Web")
    if {finding_key(f) for f in reports[1]["findings"]} != keys:
        p.append("the finding keys Web recorded are not those recomputed from the first report's findings")
    return p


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
        if world.get("program", {}).get("before", b["files"].get("program.so")) != intake["target"]["elf_sha256"]:
            p.append("the program in the first evidence bundle is not the program digest recorded at intake")
        if a["revision"] != retest["retest_revision"]:
            p.append("the second evidence bundle is not pinned to the retest revision")
        if a["files"] == b["files"] or a["revision"] == b["revision"]:
            p.append("before and after evidence are identical: no remediation is shown")
        if manifests["before_digest"] != retest["before_evidence_manifest_sha256"] or manifests["before_digest"] != v1["manifest_sha256"]:
            p.append("the original report and the retest do not name the first evidence manifest digest")
        if manifests["after_digest"] != retest["after_evidence_manifest_sha256"] or manifests["after_digest"] != v2["manifest_sha256"]:
            p.append("the retest report and the retest do not name the second evidence manifest digest")
        if world.get("program", {}).get("after", a["files"].get("program.so")) != v2["artifact_sha256"]:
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
    if "walkthrough" in world:
        p.extend(walkthrough_consistency(world))
    return p


def run(root, walkthrough=None):
    world = build_from_walkthrough(root, *walkthrough) if walkthrough else build(root)
    found = stage_problems(world) + consistency(world)
    return world, found


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--keep", type=Path, help="write the synthetic records and evidence here (must be new or empty)")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--from-walkthrough", type=Path, help="JSON printed by Web's pilot/walkthrough.mjs --json")
    parser.add_argument("--report1", type=Path)
    parser.add_argument("--report2", type=Path)
    args = parser.parse_args(argv)
    walkthrough = None
    if args.from_walkthrough:
        if not (args.report1 and args.report2):
            print("--from-walkthrough needs --report1 and --report2 (the pilot reports the walkthrough used)", file=sys.stderr)
            return 2
        text = args.from_walkthrough.read_text()
        try:
            walkthrough = (json.loads(text[text.index("{"):]), args.report1, args.report2)
        except (ValueError, KeyError):
            print("--from-walkthrough is not the walkthrough JSON", file=sys.stderr)
            return 2
    with tempfile.TemporaryDirectory() as temp:
        root = args.keep or Path(temp)
        if args.keep and args.keep.exists() and any(args.keep.iterdir()):
            print("--keep must be a new or empty directory", file=sys.stderr)
            return 2
        root.mkdir(parents=True, exist_ok=True)
        try:
            world, found = run(root, walkthrough)
        except (KeyError, IndexError, TypeError) as error:
            print(f"the walkthrough JSON lacks a field the lifecycle needs: {error}", file=sys.stderr)
            return 2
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
