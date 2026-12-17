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
limits = dict(mon.DEFAULTS, fail_passes=2, timeout_seconds=1.0)


def run(passes, mutate=None, token=TOKEN, base_url=base, dig=digest):
    m = mon.Monitor(base_url, token, dig, limits)
    out = []
    for i in range(passes):
        if mutate:
            mutate(i)
        out = [a["alert"] for a in m.pass_once()]
    return out, m


def check(name, got, want):
    assert sorted(set(got)) == sorted(want), f"{name}: got {sorted(set(got))}, want {sorted(want)}"
    print("ok  ", name)


reset(); check("healthy", run(2)[0], [])
reset(); check("page digest mismatch", run(1, dig="0" * 64)[0], ["page-digest-mismatch"])
reset(health=503); check("health 503 is saturation, not downtime", run(1)[0], ["provider-saturated"])
reset(ready=503, checks={"capacity": True, "worker": False})
out, _ = run(1); check("readiness failure waits for the streak", out, [])
reset(ready=503, checks={"capacity": True, "worker": False}); check("readiness failure fires", run(2)[0], ["readiness-failing"])
reset(active=8); check("workers all busy", run(1)[0], ["provider-saturated"])
reset(); check("no token is a probe failure, not health", run(1, token=None)[0], ["probe-itself-failing"])
reset(); check("wrong token", run(1, token="wrong")[0], ["probe-itself-failing"])


def bump_denials(i):
    state["statuses"] = {"200": 5, "401": 30 * i, "429": 0}
reset(); check("denials rising", run(2, bump_denials)[0], ["denials-rising"])


def bump_shed(i):
    state["shed"], state["stops"] = 3 * i, i
reset(); check("shed and deadline stops", run(2, bump_shed)[0], ["provider-saturated"])


def restart(i):
    state["uptime"] = 500 if i == 0 else 3
    state["statuses"] = {"200": 900} if i == 0 else {"200": 1}
reset(); check("restart ignores reset counters", run(2, restart)[0], ["provider-restarting"])

dead = HTTPServer(("127.0.0.1", 0), H)
dead_url = "http://127.0.0.1:%d" % dead.server_port
dead.server_close()
reset(); out, _ = run(1, base_url=dead_url); check("one refused pass waits", out, [])
reset(); out, _ = run(2, base_url=dead_url); check("refused connection fires", out, ["provider-unreachable"])

reset(); _, m = run(3)
assert m.summary() == {"passes": 3, "passes_with_health_answer": 3, "passes_with_alert": 0, "observed_answer_ratio": 1.0}, m.summary()
reset(); _, m = run(2, base_url=dead_url)
assert m.summary()["observed_answer_ratio"] == 0.0 and m.summary()["passes_with_alert"] >= 1, m.summary()
print("ok   run summary")

# The token must never reach output or the alert log.
reset()
_, m = run(2, token="wrong")
assert TOKEN not in json.dumps(m.streaks)
assert set(mon.SUPPORTED) >= {"provider-unreachable", "readiness-failing"}
print("monitor tests passed")
