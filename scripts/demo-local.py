#!/usr/bin/env python3
"""One-command local demonstration of the whole synthetic assessment workflow. Standard library; needs node and the Scan pilot binary.

    python3 scripts/demo-local.py --scan-bin PATH --web-checkout PATH [--home DIR] [--out DIR] [--keep-running]

What it does, in order, against the real components on loopback (PostgreSQL, OpenBao, Keycloak and the Web customer API from Web's
staging bring-up; Scan's pilot binary), with synthetic accounts and disposable keys:

  1  scan        runs Scan's pilot on the recorded fixtures: first assessment, then the fixed program
  2  stack       starts the staging stack if it is not already running (`bringup.mjs up`, `seed`), and remembers whether it did
  3  workflow    `bringup.mjs pilot`: staff reviewer invited, enrolled, linked and signed in with a second factor; an authorized engagement;
                 both reports imported; review, remediation, refused retest on wrong evidence, approved retest; isolation checks; consent
                 withdrawal checked live; the API restarted and every record re-read from PostgreSQL
  4  lifecycle   `engagement-lifecycle.py --from-walkthrough` over the identifiers and digests of that run: one engagement id, the evidence
                 digests recomputed from the reports, the program digests, finding keys and review, remediation and retest ids, delivery,
                 withdrawal and retention dates
  5  package     writes the sanitized assessment package (reports, run result, lifecycle records, a manifest with digests, a README) to --out
  6  shutdown    stops only what this run started

Data safety: --home (default ~/.tokenscope-staging) is reused if it exists, never reset or deleted. Run again and the existing stack data
is kept; the workflow adds a new synthetic engagement. A stack that was already running is left running. Nothing is published, sent or
deployed; no real customer, credential or production system is involved. A passing run shows the workflow runs and its records agree;
it does not show an assessment was good, and a person still approves any real report.

Exit status: 0 complete, 1 a step failed, 2 bad usage or a missing prerequisite.
"""

import argparse
import hashlib
import importlib.util
import json
import os
import re
import socket
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SECRET = re.compile(r"(?i)(bearer\s+[A-Za-z0-9._~+/=-]{12,}|(token|secret|api[_-]?key|password)\"?\s*[:=]\s*\"?[A-Za-z0-9+/=_-]{8,}|BEGIN [A-Z ]*PRIVATE KEY)")


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sh(cmd, cwd=None, env=None, quiet=True):
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def say(text):
    print(text, flush=True)


def stack_running(api, env):
    code, out, _ = sh(["node", "staging/bringup.mjs", "status"], cwd=api, env=env)
    return code == 0 and bool(re.search(r"\bup\b|running", out, re.I)) and not re.search(r"\b(down|stopped|not running)\b", out, re.I)


STACK_PORTS = {"customer API": 41901, "Keycloak": 41080, "Keycloak management": 41090, "OpenBao": 41200, "PostgreSQL": 41432}


def ports_in_use():
    """Staging ports something is already listening on. The ports are fixed, so another stack (this home's or any other) blocks a start."""
    busy = []
    for name, port in STACK_PORTS.items():
        with socket.socket() as sock:
            sock.settimeout(0.5)
            if sock.connect_ex(("127.0.0.1", port)) == 0:
                busy.append(f"{name} ({port})")
    return busy


def secrets_in(text):
    return [m.group(0)[:40] for m in SECRET.finditer(text)]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scan-bin", type=Path, required=True)
    ap.add_argument("--web-checkout", type=Path, required=True)
    ap.add_argument("--home", type=Path, default=Path.home() / ".tokenscope-staging", help="staging data directory (reused, never reset)")
    ap.add_argument("--out", type=Path, default=Path("demo-package"), help="where the sanitized package is written (must be new or empty)")
    ap.add_argument("--keep-running", action="store_true", help="leave the stack running afterwards")
    a = ap.parse_args(argv)
    api = a.web_checkout / "services/customer-api"
    for what, p in (("Scan pilot binary", a.scan_bin), ("Web staging bring-up", api / "staging/bringup.mjs"), ("node", None)):
        if p is not None and not p.exists():
            say(f"missing {what}: {p}")
            return 2
    if sh(["node", "--version"])[0]:
        say("node is required")
        return 2
    if a.out.exists() and any(a.out.iterdir()):
        say("--out must be a new or empty directory")
        return 2
    a.out.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, STAGING_HOME=str(a.home))
    pw = load("pilot-walkthrough")
    started = False
    try:
        say("1/6 scan: Scan's pilot on the recorded fixtures")
        problems, reports = pw.stage_scan(a.scan_bin, api / "pilot/fixtures", a.out / "scan")
        if problems or "1" not in reports or "2" not in reports:
            say("   FAIL " + "; ".join(problems))
            return 1
        say("   first and fixed program assessed; both reports match Web's stored copies")

        say(f"2/6 stack: {a.home}")
        if stack_running(api, env):
            say("   already running: left as it is")
        else:
            busy = ports_in_use()
            if busy:
                say("   REFUSED: " + ", ".join(busy) + " already in use, and this home's stack is not the one running there.")
                say("   Another staging stack (another checkout or STAGING_HOME) is probably running; stop it yourself, or point --home at it so it is reused.")
                return 2
            for step in ("up", "seed"):
                code, out, err = sh(["node", "staging/bringup.mjs", step], cwd=api, env=env)
                started = started or step == "up"
                if code:
                    say(f"   FAIL {step}: {(err or out).strip()[-300:]}")
                    return 1
            say("   started (PostgreSQL, OpenBao, Keycloak, customer API) and seeded")

        say("3/6 workflow: reviewer, engagement, review, remediation, retest, isolation, consent withdrawal, restart")
        code, out, err = sh(["node", "staging/bringup.mjs", "pilot", "--first", str(reports["1"]), "--second", str(reports["2"]), "--json"], cwd=api, env=env)
        if code:
            say(f"   FAIL pilot: {(err or out).strip()[-400:]}")
            return 1
        result = json.loads(out[out.index('\n{') + 1:] if "\n{" in out else out[out.index("{"):])
        checks = result.get("live_checks", [])
        say(f"   {len(checks)} live checks passed; after the API restart every record was read again from PostgreSQL")
        (a.out / "pilot-result.json").write_text(json.dumps(result, indent=2) + "\n")

        say("4/6 lifecycle: the same engagement through every stage")
        life = load("engagement-lifecycle")
        world, found = life.run(a.out / "lifecycle-evidence", (result, reports["1"], reports["2"]))
        for name, rec in world["records"].items():
            (a.out / "lifecycle-evidence" / f"{name}.json").write_text(json.dumps(rec, indent=2) + "\n")
        if found:
            for line in found:
                say("   -" + line)
            return 1
        say(f"   consistent: {world['records']['intake']['engagement_reference']}, finding {result['finding_keys'][0]}, closed and retested")

        say("5/6 package: sanitized assessment package")
        files = {}
        for path in sorted(a.out.rglob("*")):
            if path.is_file():
                text = path.read_text(errors="replace")
                if secrets_in(text):
                    say(f"   FAIL {path.name} looks like it holds a credential; the package is not written")
                    return 1
        for path in sorted(a.out.rglob("*")):
            if path.is_file():
                files[path.relative_to(a.out).as_posix()] = hashlib.sha256(path.read_bytes()).hexdigest()
        (a.out / "MANIFEST.json").write_text(json.dumps({"synthetic": True, "engagement_id": result["engagement_id"], "files": files}, indent=2) + "\n")
        (a.out / "README.txt").write_text(
            "Synthetic assessment package from scripts/demo-local.py.\n"
            "Every account, engagement and key was created for this run; nothing is a real customer record. The reports and records here\n"
            "show that the workflow ran and that its records agree; they are not an assessment of any real program.\n"
            "MANIFEST.json lists each file's SHA-256. Unassessed items stay listed as unassessed in the reports; there is no score.\n")
        say(f"   {len(files)} files in {a.out}")
        say("complete: the workflow ran end to end and the records agree")
        return 0
    finally:
        if started and not a.keep_running:
            say("6/6 shutdown: stopping the stack this run started")
            sh(["node", "staging/bringup.mjs", "down"], cwd=api, env=env)
        elif started:
            say("6/6 left running (--keep-running); stop with: node staging/bringup.mjs down (STAGING_HOME=%s)" % a.home)
        else:
            say("6/6 shutdown: nothing started by this run, nothing stopped")


if __name__ == "__main__":
    sys.exit(main())
