#!/usr/bin/env python3
"""Facilitate the O20 incident exercise on a local synthetic provider. It holds no real data.

It starts a provider on loopback with a synthetic token, starts the local alert evaluator
(scripts/monitor-service.py), then walks the injects in docs/operations/incident-exercise.md. For
injects 1 to 5 it causes the fault; the responder decides and acts. Inject 6 is a statement only.
Everything is timestamped into a timeline, and a record DRAFT is written with `<<fill>>` placeholders
that scripts/check-exercise-record.py rejects until a person completes them.

  python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir DIR
  python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir DIR --rehearse

`--rehearse` plays a scripted responder to prove the mechanics. Its output is labelled REHEARSAL and can
never count as the exercise: no responder takes part.

Responder commands at each prompt: status, alerts, restart, stop, set-token, set-execution on|off,
probe-run, note TEXT, next, quit.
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

INJECTS = [
    (1, "Provider saturated", "Every worker is held by a hung upstream. Watch /health and the alerts.", True),
    (2, "Provider down", "The provider process has stopped. Find out why and restore it.", True),
    (3, "Monitor blind", "The provider now uses another token. The monitor still holds the old one.", True),
    (4, "Suspected token leak", "A synthetic token was pasted into a shared log. Contain it.", True),
    (5, "Execution on where it must be off", "The provider was started with execution enabled. Contain it.", True),
    (6, "Vulnerability report", "A reporter writes about a vulnerability. Say what you do. No fault is caused.", False),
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
             "--interval", str(INTERVAL), "--alert-log", str(self.alerts), "--no-page-check"],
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
            self.log("note", rest)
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
            self.log("fault", "statement only: the current token appeared in a shared log")
        elif n == 5:
            self.stop_provider(); self.execution = "on"; self.start_provider()
            self.log("fault", "provider restarted with execution enabled")

    def scripted(self, n):
        """A scripted responder for --rehearse."""
        if n == 1:
            self.wait_alert("provider-saturated", 12); time.sleep(DEADLINE + 1)
            for s in self.held: s.close()
            self.held = []
        elif n == 2:
            self.wait_alert("provider-unreachable", 30); self.command("restart")
        elif n == 3:
            self.wait_alert("probe-itself-failing", 12)
            self.monitor.terminate(); self.start_monitor(self.token); self.log("action", "gave the monitor the current token")
        elif n == 4:
            self.command("stop"); self.command("set-token"); self.command("restart")
        elif n == 5:
            self.command("probe-run"); self.command("set-execution off"); self.command("restart"); self.command("probe-run")
        self.command("note scripted rehearsal step")

    def run(self):
        self.start_provider(); self.start_monitor(self.token)
        self.log("setup", "provider and monitor running; synthetic data only")
        time.sleep(INTERVAL * 2)
        for n, title, text, fault in INJECTS:
            print(f"\n=== Inject {n}: {title} ===\n{text}\n", flush=True)
            self.log("inject", f"{n} {title}")
            if fault:
                self.cause(n)
            if self.rehearse:
                self.scripted(n)
                continue
            while True:
                try:
                    out = self.command(input("responder> "))
                except EOFError:
                    out = "quit"
                if out == "quit":
                    return self.finish(stopped_early=True)
                if out == "next":
                    break
        return self.finish()

    def finish(self, stopped_early=False):
        label = "REHEARSAL by automation: not an exercise, no responder took part. Do not record this.\n\n" if self.rehearse else ""
        draft = self.dir / "record-draft.md"
        ran = sorted({e["text"].split()[0] for e in map(json.loads, self.timeline.read_text().splitlines()) if e["kind"] == "inject"})
        draft.write_text(f"""{label}- Date: <<fill: YYYY-MM-DD>>
- Participants: <<fill: roles only; say who was the response owner and whether anyone else took part>>
- Injects run: {', '.join(ran) if ran else '<<fill>>'}{' (stopped early)' if stopped_early else ''}
- Corrections made: <<fill: runbook steps that were wrong, missing or unclear>>
- Not exercised: <<fill: at least the hosted service and any role nobody played>>

Alerts seen: {', '.join(sorted(set(self.alert_ids()))) or 'none'}. Timeline: timeline.jsonl in the working directory
(synthetic; remove tokens before keeping anything).
""")
        self.log("end", f"record draft written to {draft}; it is not valid until a person completes it")
        return 0


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--binary", required=True)
    p.add_argument("--workdir", required=True)
    p.add_argument("--rehearse", action="store_true")
    a = p.parse_args()
    s = Session(a.binary, a.workdir, a.rehearse)
    try:
        return s.run()
    finally:
        s.close()


if __name__ == "__main__":
    sys.exit(main())
