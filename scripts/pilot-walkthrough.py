#!/usr/bin/env python3
"""Scripted local pilot walkthrough on synthetic data: intake, compatibility findings, evidence review, remediation and retest.

    python3 scripts/pilot-walkthrough.py --scan-bin PATH --web-checkout PATH [--keep DIR] [--json]

Three stages, each driven by the real component, nothing simulated here:
  1 scan       Scan's `tokenscope-scan-pilot` writes the pilot report for the synthetic fixtures (first assessment, a changed program,
               and an unchanged program). Output must be byte-identical to the reports Web stores and must say what they say.
  2 web        Web's `pilot/walkthrough.mjs` loads those reports into an engagement in-process on loopback: intake and consent, the
               first report, a reviewer's decision, remediation, the second report (retest relation and what is no longer reported),
               a refused retest on the wrong evidence, and the retest decision. Synthetic accounts, no network beyond loopback.
  3 lifecycle  scripts/engagement-lifecycle.py checks the synthetic engagement records agree with one another across the stages.

--scan-bin is a built Scan `tokenscope-scan-pilot`; --web-checkout is a checkout of Web at or after the pilot review states (services/customer-api).
Both repositories are private, so they are passed in. Exit status: 0 every stage held, 1 a stage did not, 2 bad usage or a missing input.
A pass shows the pieces agree on synthetic data. It is not an assessment, certifies nothing, and no real customer data is involved.
"""

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = (("1", "scope-1.json", "scan-1.json", "pilot-report-1.json", "no_prior_assessment", 1),
         ("2", "scope-2.json", "scan-2.json", "pilot-report-2.json", "digest_changed", 0),
         ("unchanged", "scope-unchanged.json", "scan-1.json", "pilot-report-unchanged.json", "digest_unchanged", 1))


def run(cmd, cwd=None):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def stage_scan(scan_bin, fixtures, out):
    problems, reports = [], {}
    for name, scope, scan, stored, relation, findings in CASES:
        d = out / name
        d.mkdir(parents=True, exist_ok=True)
        code, _, err = run([str(scan_bin), "--scope", str(fixtures / scope), "--scan", str(fixtures / scan), "--out", str(d)])
        if code:
            problems.append(f"{name}: tokenscope-scan-pilot exited {code}: {err.strip()[:120]}")
            continue
        mine = (d / "pilot-report.json").read_bytes()
        doc = json.loads(mine)
        reports[name] = d / "pilot-report.json"
        if mine != (fixtures / stored).read_bytes():
            problems.append(f"{name}: output differs from Web's stored {stored}")
        r = doc["report"]
        if r["retest"] != relation:
            problems.append(f"{name}: retest is {r['retest']}, expected {relation}")
        if len(r["findings"]) != findings:
            problems.append(f"{name}: {len(r['findings'])} findings, expected {findings}")
        if not any(i["disposition"] == "unassessed" for i in r["items"]):
            problems.append(f"{name}: nothing listed as unassessed; the profile cannot check everything in scope")
        if any(k in json.dumps(doc).lower() for k in ('"score"', "coverage_percent", "percent_covered")):
            problems.append(f"{name}: carries a score or a coverage percentage")
    return problems, reports


def check_web(doc):
    problems = []
    requests = doc.get("requests", [])
    if not requests:
        problems.append("no requests recorded")
    if sum(1 for s in requests if s["status"] == 409) != 1:
        problems.append("expected exactly one refused request (the first report as fix evidence)")
    if any(s["status"] >= 400 and s["status"] != 409 for s in requests):
        problems.append("a request failed that should not have")
    rel = doc.get("relation", {})
    if rel.get("relation") != "digest_changed" or not rel.get("agrees_with_report") or not rel.get("prior_matches"):
        problems.append("the second report is not recorded as digest_changed, agreeing with the report and the pinned prior digest")
    if len(rel.get("findings", {}).get("no_longer_reported", [])) != 1 or rel.get("findings", {}).get("still_reported") or rel.get("findings", {}).get("new"):
        problems.append("expected one finding no longer reported, none still reported and none new")
    if len(doc.get("unassessed_first", [])) != 4:
        problems.append("the four unassessed items were not carried through")
    if doc.get("retests") != ["passed"] or doc.get("fixes") != ["closed"]:
        problems.append(f"retest/fix outcome is {doc.get('retests')}/{doc.get('fixes')}, expected passed/closed")
    return problems


def stage_web(web, reports):
    api = web / "services/customer-api"
    code, out, err = run(["node", "pilot/walkthrough.mjs", "--first", str(reports["1"]), "--second", str(reports["2"]), "--json"], cwd=api)
    if code:
        return [f"walkthrough exited {code}: {(err or out).strip()[-200:]}"], None
    try:
        doc = json.loads(out[out.index("{"):])
    except ValueError:
        return ["walkthrough printed no JSON"], None
    return check_web(doc), doc


def stage_lifecycle(web_doc, reports, out):
    """The lifecycle checker runs over the records this walkthrough produced, not over invented ones."""
    if web_doc is None:
        return ["skipped: the web stage produced no walkthrough JSON"], []
    (out / "web-walkthrough.json").write_text(json.dumps(web_doc, indent=2) + "\n")
    code, out_, err = run([sys.executable, "-B", str(HERE / "engagement-lifecycle.py"), "--from-walkthrough", str(out / "web-walkthrough.json"),
                           "--report1", str(reports["1"]), "--report2", str(reports["2"])])
    out = out_
    return ([] if code == 0 else [f"engagement-lifecycle.py exited {code}: {(out + err).strip()[-200:]}"]), out.strip().splitlines()[-1:] 


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scan-bin", type=Path, required=True)
    ap.add_argument("--web-checkout", type=Path, required=True)
    ap.add_argument("--keep", type=Path)
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    fixtures = a.web_checkout / "services/customer-api/pilot/fixtures"
    for what, p in (("Scan binary", a.scan_bin), ("Web pilot walkthrough", a.web_checkout / "services/customer-api/pilot/walkthrough.mjs"), ("fixtures", fixtures)):
        if not p.exists():
            print(f"missing {what}: {p}", file=sys.stderr)
            return 2
    with tempfile.TemporaryDirectory() as tmp:
        out = a.keep or Path(tmp)
        out.mkdir(parents=True, exist_ok=True)
        results = []
        p1, reports = stage_scan(a.scan_bin, fixtures, out)
        results.append(("scan", p1, "pilot reports for first assessment, changed program and unchanged program match the stored reports"))
        if len(reports) == len(CASES):
            p2, web_doc = stage_web(a.web_checkout, reports)
        else:
            p2, web_doc = ["skipped: the scan stage did not produce every report"], None
        results.append(("web", p2, "intake, report, review, remediation, second report, refused retest on wrong evidence, retest passed"))
        p3, _ = stage_lifecycle(web_doc, reports, out)
        results.append(("lifecycle", p3, "the engagement id, evidence digests, program digests, finding keys and review, remediation and retest ids from stages 1 and 2 carry through every lifecycle record"))
    bad = any(p for _, p, _ in results)
    if a.json:
        print(json.dumps({"stages": [{"stage": n, "ok": not p, "problems": p} for n, p, _ in results], "ok": not bad}, indent=2))
    else:
        for n, p, what in results:
            print(f"[{'ok' if not p else 'FAIL'}] {n}: {what if not p else '; '.join(p)}")
        print("walkthrough consistent on synthetic data" if not bad else "walkthrough FAILED")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
