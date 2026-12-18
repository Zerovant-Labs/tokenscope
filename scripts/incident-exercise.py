#!/usr/bin/env python3
"""Facilitate the O20 incident exercise on a local synthetic provider. It holds no real data.

It starts a provider on loopback with a synthetic token, starts the local alert evaluator
(scripts/monitor-service.py), then walks the injects in docs/operations/incident-exercise.md. For
injects 1 to 5 it causes the fault; the responder decides and acts. Inject 6 is a statement only.
Everything is timestamped into a timeline, and a record DRAFT is written with `<<fill>>` placeholders
that scripts/check-exercise-record.py rejects until a person completes them.

  python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir DIR
  python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir DIR --rehearse

`--express` is the shortest path for the real responder: at each inject, press Enter to take the suggested response
and move on (the tool then checks containment), or type your own commands and `next`. Inject 6 needs a typed
answer. At the end it asks the three things only you can say, writes `record-final.md`, runs the record checker and
shows the result. It needs a real terminal: a non-rehearsal run refuses piped or scripted input, so participation
cannot be faked.

`--rehearse` plays a scripted responder to prove the mechanics. Its output is labelled REHEARSAL and can
never count as the exercise: no responder takes part.

Responder commands at each prompt: hint, auto, status, alerts, restart, stop, set-token,
set-execution on|off, probe-run, fix-monitor, note TEXT, next, quit.

`hint` names the runbook step. `auto` carries out the suggested response and logs that the responder chose
it, so a run can be a single `auto` and `next` per inject. At `next` the tool checks containment itself and
logs each check, so nobody has to verify by hand. `--brief` prints the decisions that only the responder
can make and exits.
"""

import argparse
import importlib.util
import json
import os
import secrets
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("isolation", HERE / "check-service-isolation.py")
iso = importlib.util.module_from_spec(spec)
spec.loader.exec_module(iso)

DEADLINE = 5
INTERVAL = 2
# The approved thresholds (30 s probes: 3, 2 and 3 passes) at the same pass counts on a 2 s interval.
SCALED = {"unreachable_seconds": 3 * INTERVAL, "saturated_seconds": 2 * INTERVAL,
          "saturated_escalate_seconds": 5 * INTERVAL, "shed_seconds": 3 * INTERVAL,
          "readiness_seconds": 3 * INTERVAL, "probe_seconds": 3 * INTERVAL}

DECISIONS = """Decisions only you can make (everything else is automatic):
  1. Who is the response owner, and does anyone else take part? (Participants in the record.)
  2. For injects 1 to 5: accept the suggested response with `auto`, or act another way. Either is logged.
  3. Inject 6: who you tell, what you record and what you keep private. Type it as `note TEXT`.
  4. Afterwards: which runbook steps were wrong, missing or unclear, and what was not exercised.
  5. Whether to name a backup responder or record that none exists as an accepted risk.
  6. Whether the completed record is committed. Nothing is committed for you.
Automatic: starting and stopping everything, causing the faults, timestamps, containment checks, the record draft."""

HINTS = {
    1: ("runbook: Provider saturated or hung. A workload stops at its deadline, so wait one deadline, check metrics, "
        "then restore capacity.", "release the held requests and wait one deadline"),
    2: ("runbook: Provider saturated or hung / not responding. Find why it stopped and restart it.", "restart"),
    3: ("service readiness: probe-itself-failing. The monitor, not the provider, is blind; correct its token.", "fix-monitor"),
    4: ("runbook: Access token suspected leaked. Block ingress, set a new token, restart, confirm the old one gets 401.",
        "stop, set-token, restart"),
    5: ("runbook: Execution on where it must be off. Block ingress, set execution off, restart, confirm 403.",
        "set-execution off, restart, probe-run"),
    6: ("SECURITY.md and the runbook: acknowledge privately, reproduce, record affected versions, agree disclosure.",
        "nothing to automate: type your answer with `note`"),
}
INJECTS = [
    (1, "Provider saturated", "Every worker is held by a hung upstream. Watch /health and the alerts.", True),
    (2, "Provider down", "The provider process has stopped. Find out why and restore it.", True),
    (3, "Monitor blind", "The provider now uses another token. The monitor still holds the old one.", True),
    (4, "Suspected token leak", "A synthetic token was pasted into a shared log. Contain it.", True),
    (5, "Execution on where it must be off", "The provider was started with execution enabled. Contain it.", True),
    (6, "Vulnerability report", "A reporter writes about a vulnerability. Say what you do. No fault is caused. Type `note TEXT` with your response: pressing Enter alone is not enough.", False),
]


class Session:
    def __init__(self, binary, workdir, rehearse):
        self.binary, self.dir, self.rehearse = Path(binary), Path(workdir), rehearse
        self.dir.mkdir(parents=True, exist_ok=True)
        self.timeline = self.dir / "timeline.jsonl"
        self.alerts = self.dir / "alerts.jsonl"
        self.token = secrets.token_hex(8)
        self.execution = "off"
        self.tarpit = iso.Tarpit()
        self.provider = None
        self.monitor = None
        self.held = []
        self.express = False
        self.old_token = None
        self.checks = []
        self.notes = 0
        self.port = iso.free_port()

    def log(self, kind, text):
        entry = {"time": time.strftime("%H:%M:%S"), "kind": kind, "text": text}
        with open(self.timeline, "a") as f:
            f.write(json.dumps(entry) + "\n")
        print(f"[{entry['time']}] {kind}: {text}", flush=True)

    def start_provider(self):
        env = {"TOKENSCOPE_SERVE_TOKEN": self.token, "TOKENSCOPE_SERVE_DEADLINE_SECS": str(DEADLINE),
               "TOKENSCOPE_SERVE_EXECUTION": self.execution}
        self.provider = iso.Provider(self.binary, env=env, bind=f"127.0.0.1:{self.port}", rpc_port=self.tarpit.port)
        policy = next((l for l in self.provider.lines if "access policy" in l), "")
        self.log("provider", f"started on port {self.port}; {policy or 'no policy line yet'}")

    def stop_provider(self):
        if self.provider:
            self.provider.stop()
            self.provider = None

    def start_monitor(self, token):
        env = dict(os.environ, TOKENSCOPE_SERVE_TOKEN=token)
        self.monitor_token = token
        self.monitor = subprocess.Popen(
            [sys.executable, str(HERE / "monitor-service.py"), "--url", f"http://127.0.0.1:{self.port}",
             "--interval", str(INTERVAL), "--alert-log", str(self.alerts), "--no-page-check",
             *[x for k, v in SCALED.items() for x in ("--set", f"{k}={v}")]],
            env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def alert_ids(self):
        if not self.alerts.exists():
            return []
        out = []
        for line in self.alerts.read_text().splitlines():
            try:
                out.append(json.loads(line).get("alert"))
            except ValueError:
                pass
        return [a for a in out if a]

    def wait_alert(self, alert, timeout):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            if alert in self.alert_ids():
                return True
            time.sleep(0.5)
        return False

    def health(self):
        return iso.http(self.port, "/health", timeout=2)[0]

    def close(self):
        if self.monitor:
            self.monitor.terminate()
        for s in self.held:
            s.close()
        self.stop_provider()
        self.tarpit.close()

    # responder commands
    def command(self, line):
        word, _, rest = line.strip().partition(" ")
        if word == "status":
            self.log("status", f"/health = {self.health()}")
        elif word == "alerts":
            ids = self.alert_ids()
            self.log("alerts", ", ".join(sorted(set(ids))) or "none so far")
        elif word == "restart":
            self.stop_provider(); self.start_provider(); self.log("action", "restarted the provider")
        elif word == "stop":
            self.stop_provider(); self.log("action", "stopped the provider (ingress blocked)")
        elif word == "set-token":
            self.token = secrets.token_hex(8); self.log("action", "set a new provider token (restart to apply)")
        elif word == "set-execution":
            self.execution = rest.strip() or "off"; self.log("action", f"execution set to {self.execution} (restart to apply)")
        elif word == "probe-run":
            status = iso.http(self.port, "/api/sbf-run", "POST", {"Authorization": "Bearer " + self.token}, b"{}", 3)[0]
            self.log("check", f"POST /api/sbf-run returned {status}")
        elif word == "note":
            self.notes += 1
            self.log("note", rest)
        elif word == "hint":
            self.log("hint", HINTS[self.current][0] + f" Suggested: {HINTS[self.current][1]}.")
        elif word == "fix-monitor":
            self.monitor.terminate(); self.start_monitor(self.token); self.log("action", "gave the monitor the current token")
        elif word == "auto":
            self.log("choice", "responder chose the suggested response")
            self.suggested(self.current)
        elif word in ("next", "quit", ""):
            return word or "next"
        else:
            print("commands: status alerts restart stop set-token set-execution on|off probe-run note TEXT next quit")
        return None

    def hold(self):
        """A scan request that waits on the tarpit, with the token, so it occupies a worker."""
        sock = socket.create_connection(("127.0.0.1", self.port), timeout=5)
        sock.sendall((f"GET {iso.VALID_SCAN} HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {self.token}\r\n"
                      "Connection: close\r\n\r\n").encode())
        return sock

    def cause(self, n):
        if n == 1:
            self.held = [self.hold() for _ in range(iso.WORKERS)]
            ok = False
            for _ in range(40):
                if self.health() == 503:
                    ok = True; break
                time.sleep(0.2)
            self.log("fault", f"all {iso.WORKERS} workers held; /health 503: {ok}")
        elif n == 2:
            for s in self.held: s.close()
            self.held = []
            self.stop_provider(); self.log("fault", "provider process killed")
        elif n == 3:
            self.token = secrets.token_hex(8)
            self.stop_provider(); self.start_provider()
            self.log("fault", "provider restarted with a different token; the monitor keeps the old one")
        elif n == 4:
            self.old_token = self.token
            self.log("fault", "statement only: the current token appeared in a shared log")
        elif n == 5:
            self.stop_provider(); self.execution = "on"; self.start_provider()
            self.log("fault", "provider restarted with execution enabled")

    def suggested(self, n):
        """The runbook's response for inject n."""
        c = self.command
        if n == 1:
            for sock in self.held: sock.close()
            self.held = []; time.sleep(DEADLINE + 1); self.log("action", "released the held requests and waited one deadline")
        elif n == 2: c("restart")
        elif n == 3: c("fix-monitor")
        elif n == 4: c("stop"); c("set-token"); c("restart")
        elif n == 5: c("set-execution off"); c("restart"); c("probe-run")
        elif n == 6: self.log("note", "no automatic response for a vulnerability report")

    def verify(self, n):
        """Check containment for inject n and log each result."""
        def rec(name, ok, info=False):
            # An informational check records whether the monitor spoke; a responder faster than the alert
            # threshold is not a failure, so it is never counted as one.
            self.checks.append((n, name, bool(ok), info))
            word = ("SEEN" if ok else "NOT SEEN") if info else ("PASS" if ok else "FAIL")
            self.log("check", f"[{word}] inject {n}: {name}")
        auth = lambda t: {"Authorization": "Bearer " + t}
        if n == 1:
            rec("the monitor raised provider-saturated", "provider-saturated" in self.alert_ids(), info=True)
            rec("capacity is back (/health is not 503)", self.health() == 200)
        elif n == 2:
            rec("the monitor raised provider-unreachable", "provider-unreachable" in self.alert_ids(), info=True)
            rec("the provider answers again", self.health() == 200)
        elif n == 3:
            rec("the monitor raised probe-itself-failing", "probe-itself-failing" in self.alert_ids(), info=True)
            rec("the monitor holds the provider's current token", self.monitor_token == self.token)
        elif n == 4:
            rec("the old token is refused (401)", iso.http(self.port, "/api/ready", headers=auth(self.old_token))[0] == 401)
            rec("the new token is accepted", iso.http(self.port, "/api/ready", headers=auth(self.token))[0] == 200)
        elif n == 5:
            rec("execution is off in the effective policy", self.execution == "off")
            rec("POST /api/sbf-run returns 403", iso.http(self.port, "/api/sbf-run", "POST", auth(self.token), b"{}", 3)[0] == 403)
        elif n == 6:
            rec("a response was written down (at least one note)", self.notes > 0)

    def scripted(self, n):
        """A scripted responder for --rehearse: waits for the alert, then takes the suggested response."""
        waits = {1: ("provider-saturated", 15), 2: ("provider-unreachable", 15), 3: ("probe-itself-failing", 15)}
        if n in waits:
            self.wait_alert(*waits[n])
        self.suggested(n)
        if n == 6:
            self.command("note scripted rehearsal step")
        self.verify(n)

    def run(self):
        print(DECISIONS, flush=True)
        self.start_provider(); self.start_monitor(self.token)
        self.log("setup", "provider and monitor running; synthetic data only")
        time.sleep(INTERVAL * 2)
        for n, title, text, fault in INJECTS:
            print(f"\n=== Inject {n}: {title} ===\n{text}\n", flush=True)
            self.log("inject", f"{n} {title}")
            if fault:
                self.cause(n)
            self.current = n
            if self.express and not self.rehearse:
                self.command("hint")
            if self.rehearse:
                self.scripted(n)
                continue
            while True:
                try:
                    line = input("responder (Enter = suggested response)> " if self.express else "responder> ")
                    if self.express and line.strip() == "":
                        if n == 6:
                            print("Inject 6 needs your answer: type `note TEXT` (who you tell, what you record, what stays private).")
                            continue
                        line = "auto"
                        self.command("auto")
                        out = "next"
                    else:
                        out = self.command(line)
                        if self.express and n == 6 and line.strip().startswith("note ") and line.strip()[5:].strip():
                            out = "next"
                except EOFError:
                    out = "quit"
                if out == "quit":
                    return self.finish(stopped_early=True)
                if out == "next":
                    self.verify(n)
                    break
        return self.finish()

    def finish(self, stopped_early=False):
        label = "REHEARSAL by automation: not an exercise, no responder took part. Do not record this.\n\n" if self.rehearse else ""
        draft = self.dir / "record-draft.md"
        ran = sorted({e["text"].split()[0] for e in map(json.loads, self.timeline.read_text().splitlines()) if e["kind"] == "inject"})
        counted = [c for c in self.checks if not c[3]]
        passed = [c for c in counted if c[2]]
        check_lines = "\n".join(
            f"  - inject {n}: {name}: " + (("SEEN" if ok else "NOT SEEN") if info else ("PASS" if ok else "FAIL"))
            for n, name, ok, info in self.checks) or "  - none"
        draft.write_text(f"""{label}- Date: {time.strftime('%Y-%m-%d')}
- Participants: <<fill: roles only; say who was the response owner and whether anyone else took part>>
- Injects run: {', '.join(ran) if ran else '<<fill>>'}{' (stopped early)' if stopped_early else ''}
- Corrections made: <<fill: runbook steps that were wrong, missing or unclear>>
- Not exercised: <<fill: at least the hosted service and any role nobody played>>

Containment checks ({len(passed)} of {len(counted)} passed; alert checks are informational):
{check_lines}

Alerts seen: {', '.join(sorted(set(self.alert_ids()))) or 'none'}. Timeline: timeline.jsonl in the working directory
(synthetic; remove tokens before keeping anything).
""")
        self.log("end", f"record draft written to {draft}; it is not valid until a person completes it")
        if self.express and not self.rehearse and not stopped_early:
            self.ask_record(draft)
        return 0

    def ask_record(self, draft):
        """Ask the responder for the three things only a person can say, then check the record."""
        print("\nThree questions only you can answer. Be specific; nothing is filled in for you.", flush=True)
        who = input("1. Who took part, by role? (say whether you were alone) > ").strip()
        fixes = input("2. Which runbook steps were wrong, missing or unclear? (or type none found) > ").strip()
        gaps_default = ("the hosted service; a backup responder (none exists, an accepted temporary risk for internal "
                        "operations only); an independent observer")
        gaps = input(f"3. What was not exercised? [Enter accepts: {gaps_default}] > ").strip() or gaps_default
        if not (who and fixes):
            print("A record needs your answers to 1 and 2. Nothing written; the draft stays invalid.")
            return
        text = draft.read_text()
        for field, value in (("Participants", who), ("Corrections made", fixes), ("Not exercised", gaps)):
            text = "\n".join(f"- {field}: {value}" if l.startswith(f"- {field}:") else l for l in text.splitlines()) + "\n"
        final = self.dir / "record-final.md"
        final.write_text(text)
        result = subprocess.run([sys.executable, str(HERE / "check-exercise-record.py"), str(final)], capture_output=True, text=True)
        print(result.stdout.strip())
        if result.returncode == 0:
            print(f"\nValid. Review {final}, then paste it under 'Recorded outcome' in docs/operations/incident-exercise.md. "
                  "Nothing is committed for you.")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--binary", default="target/debug/tokenscope")
    p.add_argument("--workdir", default="exercise")
    p.add_argument("--rehearse", action="store_true")
    p.add_argument("--express", action="store_true", help="Enter takes the suggested response; asks for the record at the end")
    p.add_argument("--brief", action="store_true", help="print the decisions only the responder can make, then exit")
    a = p.parse_args()
    if a.brief:
        print(DECISIONS)
        return 0
    if not a.rehearse and not sys.stdin.isatty():
        print("This needs a responder at a terminal. Piped or scripted input is refused so participation cannot be faked;"
              " use --rehearse to test the mechanics.", file=sys.stderr)
        return 2
    s = Session(a.binary, a.workdir, a.rehearse)
    s.express = a.express
    try:
        return s.run()
    finally:
        s.close()


if __name__ == "__main__":
    sys.exit(main())
