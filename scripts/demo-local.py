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

Isolation: --instance NAME gives a stack its own data directory and a free block of ports, so agents can each run one without touching another's.
It never stops a process it did not start. Data safety: --home (default ~/.tokenscope-staging) is reused if it exists, never reset or deleted. Run again and the existing stack data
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


# The stack's ports and their offsets from STAGING_PORT_BASE (Web's staging/stack.mjs PORT_TABLE), with the standard defaults.
PORT_OFFSETS = {"customer API": 0, "Keycloak": 1, "Keycloak management": 2, "OpenBao": 3, "OpenBao cluster": 4, "PostgreSQL": 5}
STANDARD_PORTS = {"customer API": 41901, "Keycloak": 41080, "Keycloak management": 41090, "OpenBao": 41200, "OpenBao cluster": 41201, "PostgreSQL": 41432}
SAVED_NAMES = {"api": "customer API", "keycloak": "Keycloak", "keycloak_management": "Keycloak management", "openbao": "OpenBao",
               "openbao_cluster": "OpenBao cluster", "postgres": "PostgreSQL"}
BLOCK = 20  # Web asks for 20 free ports from the base
STACK_PORTS = dict(STANDARD_PORTS)


def listening(port):
    with socket.socket() as sock:
        sock.settimeout(0.5)
        return sock.connect_ex(("127.0.0.1", port)) == 0


def ports_in_use():
    """Stack ports something is already listening on. Another stack (this home's or any other) holding one blocks a start."""
    return [f"{name} ({port})" for name, port in STACK_PORTS.items() if listening(port)]


def saved_ports(home):
    """The ports a home was set up with (config/ports.json), or None. A home keeps its ports, so they decide."""
    try:
        data = json.loads((home / "config" / "ports.json").read_text())
        return {SAVED_NAMES[k]: int(v) for k, v in data.items() if k in SAVED_NAMES}
    except (OSError, ValueError):
        return None


def free_block(low=42000, high=60000, taken=()):
    """The first start in [low, high) whose BLOCK consecutive ports nothing listens on and the OS lets us bind, starting
    from a random point so two agents asking at once rarely choose the same block. Bound and released: the choice is a
    check, not a reservation, and the stack's own preflight still refuses a block that is taken by the time it starts."""
    import random
    span = high - low - BLOCK
    start = random.randrange(span)
    for i in range(span):
        base = low + (start + i) % span
        if any(abs(base - t) < BLOCK for t in taken):
            continue
        ok = True
        for port in range(base, base + BLOCK):
            with socket.socket() as sock:
                try:
                    sock.bind(("127.0.0.1", port))
                except OSError:
                    ok = False
                    break
        if ok:
            return base
    return None


def planned_ports(home, base):
    """Ports the stack will use: the home's saved ones, else base + offsets, else the standard ports."""
    saved = saved_ports(home)
    if saved:
        return {**STANDARD_PORTS, **saved}
    if base is not None:
        return {name: base + off for name, off in PORT_OFFSETS.items()}
    return dict(STANDARD_PORTS)


def secrets_in(text):
    return [m.group(0)[:40] for m in SECRET.finditer(text)]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scan-bin", type=Path, required=True)
    ap.add_argument("--web-checkout", type=Path, required=True)
    ap.add_argument("--home", type=Path, default=None, help="staging data directory (reused, never reset; default ~/.tokenscope-staging, or ~/.tokenscope-staging-NAME with --instance)")
    ap.add_argument("--instance", metavar="NAME", help="an isolated stack: its own data directory and a free block of 20 ports chosen for it, so several agents can run demonstrations side by side")
    ap.add_argument("--port-base", type=int, help="place the stack's ports at this base (needs 20 free ports; a home that was already set up keeps its own ports)")
    ap.add_argument("--out", type=Path, default=Path("demo-package"), help="where the sanitized package is written (must be new or empty)")
    ap.add_argument("--monitor-bin", type=Path, help="Scan's tokenscope-scan-monitor binary: also run Web's receiver end to end against Scan's real sender (needs --monitor-fixtures)")
    ap.add_argument("--monitor-fixtures", type=Path, help="Scan's fixtures/monitoring directory")
    ap.add_argument("--keep-running", action="store_true", help="leave the stack running afterwards")
    a = ap.parse_args(argv)
    if a.instance is not None and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,31}", a.instance):
        say("--instance is a name of letters, digits, - and _ (at most 32)")
        return 2
    if a.home is None:
        a.home = Path.home() / (f".tokenscope-staging-{a.instance}" if a.instance else ".tokenscope-staging")
    if a.port_base is not None and not 1024 <= a.port_base <= 65535 - BLOCK:
        say(f"--port-base must be from 1024 to {65535 - BLOCK}")
        return 2
    api = a.web_checkout / "services/customer-api"
    for what, p in (("Scan pilot binary", a.scan_bin), ("Web staging bring-up", api / "staging/bringup.mjs"), ("node", None)):
        if p is not None and not p.exists():
            say(f"missing {what}: {p}")
            return 2
    if (a.monitor_bin is None) != (a.monitor_fixtures is None):
        say("--monitor-bin and --monitor-fixtures go together")
        return 2
    if a.monitor_bin is not None:
        for what, p in (("monitor binary", a.monitor_bin), ("monitoring fixtures", a.monitor_fixtures), ("Web delivery script", a.web_checkout / "scripts/scan-delivery-e2e.mjs")):
            if not p.exists():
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
    base = a.port_base
    if base is None and a.instance and not saved_ports(a.home):
        base = free_block()
        if base is None:
            say("no free block of 20 ports found; give --port-base")
            return 2
    if base is not None and not saved_ports(a.home):
        env["STAGING_PORT_BASE"] = str(base)
    STACK_PORTS.clear()
    STACK_PORTS.update(planned_ports(a.home, base))
    pw = load("pilot-walkthrough")
    started = False
    try:
        say("1/6 scan: Scan's pilot on the recorded fixtures")
        problems, reports = pw.stage_scan(a.scan_bin, api / "pilot/fixtures", a.out / "scan")
        if problems or "1" not in reports or "2" not in reports:
            say("   FAIL " + "; ".join(problems))
            return 1
        say("   first and fixed program assessed; both reports match Web's stored copies")

        say(f"2/6 stack: {a.home} (customer API port {STACK_PORTS['customer API']})")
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

        if a.monitor_bin is not None:
            # Web's own script: an in-process receiver on random loopback ports and a temporary directory, so it needs neither
            # the stack's ports nor its data, and stops nothing it did not start.
            say("   delivery: Scan's real sender against Web's receiver (delivery and replay, unregistered subscription, refused sources, sender killed, receiver down)")
            code, out, err = sh(["node", "scripts/scan-delivery-e2e.mjs", str(a.monitor_bin.resolve()), str(a.monitor_fixtures.resolve())], cwd=a.web_checkout, env=env)
            (a.out / "delivery-e2e.txt").write_text(out)
            if code:
                say(f"   FAIL delivery: {(err or out).strip()[-400:]}")
                return 1
            say(f"   {out.count(chr(10) + 'ok  ') + out.startswith('ok  ')} delivery checks passed (log: delivery-e2e.txt)")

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
