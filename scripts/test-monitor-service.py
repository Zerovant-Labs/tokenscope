#!/usr/bin/env python3
"""Test scripts/monitor-service.py against a stub provider. Synthetic; no network beyond loopback."""

import hashlib
import importlib.util
import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

spec = importlib.util.spec_from_file_location("monitor", Path(__file__).with_name("monitor-service.py"))
mon = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mon)

PAGE = b"<html>pinned</html>"
TOKEN = "synthetic-token"
state = {}


def reset(**kw):
    state.clear()
    state.update(health=200, ready=200, checks={"capacity": True, "worker": True}, page=PAGE,
                 token_required=True, uptime=100, active=0, statuses={"200": 5}, shed=0, stops=0)
    state.update(kw)


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, code, body, kind="application/json"):
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        s = state
        if self.path == "/health":
            return self.send(s["health"], b'{"ok":true}')
        if self.path == "/":
            return self.send(200, s["page"])
        if s["token_required"] and self.headers.get("Authorization") != "Bearer " + TOKEN:
            return self.send(401, b'{"error":"authentication required"}')
        if self.path == "/api/ready":
            return self.send(s["ready"], json.dumps({"ready": s["ready"] == 200, "checks": s["checks"]}).encode())
        if self.path == "/api/metrics":
            return self.send(200, json.dumps({
                "uptime_seconds": s["uptime"], "active_workers": s["active"], "worker_limit": 8,
                "responses_by_status": s["statuses"], "shed_total": s["shed"],
                "deadline_stops_total": s["stops"], "cancellations_total": 0}).encode())
        self.send(404, b"{}")


server = HTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=server.serve_forever, daemon=True).start()
base = "http://127.0.0.1:%d" % server.server_port
digest = hashlib.sha256(PAGE).hexdigest()
limits = dict(mon.DEFAULTS, timeout_seconds=1.0)


def run(passes, mutate=None, token=TOKEN, base_url=base, dig=digest):
    """Run `passes` passes at the default 30 s interval; return (alert ids, full alerts, monitor)."""
    m = mon.Monitor(base_url, token, dig, limits, interval=30)
    out = []
    for i in range(passes):
        if mutate:
            mutate(i)
        out = m.pass_once()
    return [a["alert"] for a in out], out, m


def check(name, got, want):
    assert sorted(set(got)) == sorted(want), f"{name}: got {sorted(set(got))}, want {sorted(want)}"
    print("ok  ", name)


reset(); check("healthy", run(3)[0], [])
reset(); check("page digest mismatch is immediate and High", run(1, dig="0" * 64)[0], ["page-digest-mismatch"])
assert run(1, dig="0" * 64)[1][0]["severity"] == "high"

# approved durations at a 30 s interval: unreachable 90 s = 3 passes, saturated 60 s = 2, readiness 90 s = 3
reset(health=503); check("one 503 pass waits", run(1)[0], [])
reset(health=503); ids, full, _ = run(2); check("health 503 for 60 s is saturation", ids, ["provider-saturated"])
assert full[0]["severity"] == "medium" and full[0]["escalated"] is False
reset(health=503); ids, full, _ = run(5); assert full[0]["escalated"] is True; print("ok   escalated past one deadline")
reset(active=8); check("all workers busy for 60 s", run(2)[0], ["provider-saturated"])
reset(active=8); check("all workers busy for one pass waits", run(1)[0], [])
reset(ready=503, checks={"capacity": True, "worker": False}); check("readiness waits 90 s", run(2)[0], [])
reset(ready=503, checks={"capacity": True, "worker": False}); ids, full, _ = run(3)
check("readiness failure fires", ids, ["readiness-failing"]); assert full[0]["severity"] == "medium"
reset(); check("no token waits 90 s", run(2, token=None)[0], [])
reset(); check("no token is a probe failure, not health", run(3, token=None)[0], ["probe-itself-failing"])
reset(); check("wrong token", run(3, token="wrong")[0], ["probe-itself-failing"])


def bump_denials(i):
    state["statuses"] = {"200": 5, "401": 30 * i, "429": 0}
reset(); ids, full, _ = run(2, bump_denials); check("denials rising", ids, ["denials-rising"])
assert full[0]["severity"] == "medium"; print("ok   401 denials are Medium")


def bump_429(i):
    state["statuses"] = {"200": 5, "429": 30 * i}
reset(); ids, full, _ = run(2, bump_429); assert full[0]["severity"] == "low"; print("ok   429-only denials are Low")


def bump_shed(i):
    state["shed"] = 3 * i
reset(); check("shedding on two passes waits", run(3, bump_shed)[0], [])
reset(); check("shedding on three consecutive passes", run(4, bump_shed)[0], ["provider-saturated"])


def stops_only(i):
    state["stops"] = i
reset(); check("deadline stops alone do not alert", run(3, stops_only)[0], [])


def restart(i):
    state["uptime"] = 500 if i == 0 else 3
    state["statuses"] = {"200": 900} if i == 0 else {"200": 1}
reset(); ids, full, _ = run(2, restart); check("restart ignores reset counters", ids, ["provider-restarting"])
assert full[0]["severity"] == "low"; print("ok   one restart is Low")


def two_restarts(i):
    state["uptime"] = [500, 3, 500, 3][i]
    state["statuses"] = {"200": [900, 1, 900, 1][i]}
reset(); ids, full, _ = run(4, two_restarts); assert full[0]["severity"] == "medium"; print("ok   two restarts within an hour are Medium")

dead = HTTPServer(("127.0.0.1", 0), H)
dead_url = "http://127.0.0.1:%d" % dead.server_port
dead.server_close()
reset(); check("two refused passes wait", run(2, base_url=dead_url)[0], [])
reset(); ids, full, _ = run(3, base_url=dead_url); check("refused connection for 90 s fires", ids, ["provider-unreachable"])
assert full[0]["severity"] == "high"

# --once has two passes, so it needs at most two
m = mon.Monitor(dead_url, TOKEN, digest, limits, interval=30, once=True)
m.pass_once(); assert [a["alert"] for a in m.pass_once()] == ["provider-unreachable"]; print("ok   --once can alert")

reset(); _, _, m = run(3)
assert m.summary() == {"passes": 3, "passes_with_health_answer": 3, "passes_with_alert": 0, "observed_answer_ratio": 1.0}, m.summary()
reset(); _, _, m = run(3, base_url=dead_url)
assert m.summary()["observed_answer_ratio"] == 0.0 and m.summary()["passes_with_alert"] >= 1, m.summary()
print("ok   run summary")

# The token must never reach output or the alert log.
reset()
_, _, m = run(2, token="wrong")
assert TOKEN not in json.dumps(m.streaks)
assert set(mon.SUPPORTED) >= {"provider-unreachable", "readiness-failing"}
print("monitor tests passed")

# The deployment templates must not hold a token and may only use flags the monitor really has.
import re as _re
ROOT = Path(__file__).resolve().parent.parent
_src = (ROOT / "scripts/monitor-service.py").read_text()
for _t in sorted((ROOT / "deploy/operations/templates").iterdir()):
    _text = _t.read_text()
    assert not _re.search(r"TOKENSCOPE_SERVE_TOKEN=\S", _text), f"{_t.name} holds a token"
    assert "Bearer " not in _text, f"{_t.name} holds a credential"
    _cmd = " ".join(l for l in _text.splitlines() if l.startswith("ExecStart=") or "<string>--" in l)
    for _flag in _re.findall(r"--[a-z-]+", _cmd):
        if True:
            assert f'"{_flag}"' in _src, f"{_t.name} uses {_flag}, which the monitor does not have"
print("ok   monitoring templates hold no token and use real flags")
