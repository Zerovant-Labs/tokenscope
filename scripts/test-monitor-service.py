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
# Resource alerts: off until a threshold is set above zero; they read this machine, not the provider's answers.
import os
import tempfile


def resource_run(passes, pid=None, temp=None, clock=None, **changes):
    reset()
    m = mon.Monitor(base, TOKEN, digest, dict(limits, **changes), interval=30, pid=pid, temp_path=temp, clock=clock or (lambda: 0.0))
    out = []
    for _ in range(passes):
        out = m.pass_once()
    return [x["alert"] for x in out], out


assert mon.cpu_seconds("0:01.50") == 1.5 and mon.cpu_seconds("01:02:03") == 3723 and mon.cpu_seconds("1-00:00:10") == 86410
print("ok   cputime formats")
size = mon.read_process(os.getpid())
assert size and size[0] > 0 and size[1] >= 0, size
check("resources are off by default", resource_run(4, pid=os.getpid(), temp="/")[0], [])
check("memory above the limit waits 90 s", resource_run(2, pid=os.getpid(), memory_bytes=1)[0], [])
ids, full = resource_run(3, pid=os.getpid(), memory_bytes=1)
check("memory above the limit fires after 90 s", ids, ["provider-memory-high"]); assert full[0]["severity"] == "medium"
check("memory below the limit", resource_run(4, pid=os.getpid(), memory_bytes=1 << 40)[0], [])
check("a missing provider process is the monitor being blind", resource_run(3, pid=2 ** 22 + 12345, memory_bytes=1)[0], ["probe-itself-failing"])
check("a missing process waits 90 s", resource_run(2, pid=2 ** 22 + 12345, memory_bytes=1)[0], [])
ids, full = resource_run(3, temp=tempfile.gettempdir(), temp_free_min_ratio=1.1)
check("temp space below the ratio fires", ids, ["temp-space-low"]); assert full[0]["severity"] == "medium"
check("temp space with enough free", resource_run(4, temp=tempfile.gettempdir(), temp_free_min_ratio=0.0000001)[0], [])
check("an unreadable temp path is the monitor being blind", resource_run(3, temp="/no/such/dir/anywhere", temp_free_min_ratio=0.1)[0], ["probe-itself-failing"])

# CPU: cumulative CPU seconds between passes over elapsed wall time, with a fake reader and clock.
reading = {"cpu": 0.0, "t": 0.0}
real_read = mon.read_process
mon.read_process = lambda pid: (1024, reading["cpu"])
try:
    def cpu_passes(per_pass_cpu, passes, limit=50.0):
        per = per_pass_cpu if isinstance(per_pass_cpu, list) else [per_pass_cpu] * passes
        reading.update(cpu=0.0, t=0.0)
        reset()
        m = mon.Monitor(base, TOKEN, digest, dict(limits, cpu_percent=limit), interval=30, pid=1, clock=lambda: reading["t"])
        out = []
        for i in range(passes):
            out = m.pass_once()
            reading["cpu"] += per[i]
            reading["t"] += 30
        return [x["alert"] for x in out]
    check("CPU needs a baseline pass and four sustained passes (120 s)", cpu_passes(30, 4), [])
    check("sustained CPU of one full core fires after 120 s", cpu_passes(30, 5), ["provider-cpu-high"])
    check("CPU under the limit", cpu_passes(3, 8), [])
    check("one busy pass between quiet ones does not fire", cpu_passes([0, 30, 0, 30, 0, 30, 0], 7), [])
finally:
    mon.read_process = real_read
check("resource alerts are listed as supported", [a for a in ("provider-cpu-high", "provider-memory-high", "temp-space-low") if a in mon.SUPPORTED], ["provider-cpu-high", "provider-memory-high", "temp-space-low"])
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

# O18: deduplication, cooldown, recovery notices, history and the local-only config.
import tempfile as _tf
_a = lambda name="provider-saturated": {"alert": name, "severity": "medium", "detail": "d"}
_kinds = lambda evs: [(e["event"], e["notify"]) for e in evs]
_n = mon.Notifier({"repeat_seconds": 100, "cooldown_seconds": 50, "recover_passes": 2})
assert _kinds(_n.process([_a()], 0)) == [("fired", True)]
assert _n.process([_a()], 30) == [] and _n.process([_a()], 60) == [], "duplicates are silent"
_e = _n.process([_a()], 120)
assert _kinds(_e) == [("still-firing", True)] and _e[0]["duplicates_suppressed"] == 2
assert _n.process([], 150) == [], "one clear pass is not recovery"
assert _kinds(_n.process([_a()], 160)) == [], "back before recovery: same incident"
assert _n.process([], 190) == []
_r = _n.process([], 220)
assert _kinds(_r) == [("recovered", True)] and _r[0]["duration_seconds"] == 220
assert _kinds(_n.process([_a()], 240)) == [("suppressed-cooldown", False)], "re-fire inside cooldown is not announced"
assert _n.process([], 250) == [] and _kinds(_n.process([], 280)) == [("recovered", False)], "a never-announced alert has no recovery notice"
assert _kinds(_n.process([_a()], 340)) == [("fired", True)], "after the cooldown it announces again"
_n2 = mon.Notifier({"cooldown_seconds": 50, "recover_passes": 1})
_n2.process([_a()], 0), _n2.process([], 10)
_n2.process([_a()], 20)
assert _kinds(_n2.process([_a()], 70)) == [("fired", True)] and _n2.state["provider-saturated"]["notified"], "outlasting the cooldown announces once"
assert _kinds(_n.process([_a(), _a("temp-space-low")], 350)) == [("fired", True)], "alerts are keyed independently"
print("ok   notifier: dedup, repeat, recovery, cooldown")

with _tf.TemporaryDirectory() as _d:
    _h = Path(_d) / "history.jsonl"
    for _i in range(40):
        mon.append_history(_h, {"i": _i, "pad": "x" * 50}, 1000)
    assert _h.with_name("history.jsonl.1").exists() and _h.stat().st_size < 1200, "history rotates"
    _c = Path(_d) / "c.json"
    for _bad in ({"external_delivery": True}, {}, {"external_delivery": False, "thresholds": {"nope": 1}}):
        _c.write_text(json.dumps(_bad))
        try:
            mon.load_config(_c)
            raise SystemExit(f"accepted {_bad}")
        except ValueError:
            pass
cfg = mon.load_config(Path(__file__).resolve().parent.parent / "deploy/operations/monitoring.json")
assert cfg["external_delivery"] is False and cfg["thresholds"]["memory_bytes"] > 7 * 1024 * 1024
assert all(cfg["thresholds"][k] > 0 for k in ("memory_bytes", "cpu_percent", "temp_free_min_ratio")), "resource alerts are on"
print("ok   history rotation and local-only config")

# O18: Prometheus textfile export; the shipped rules use only metrics it emits; Alertmanager sends nothing off-host.
import yaml as _yaml
_m = mon.Monitor("http://127.0.0.1:1", None, None, dict(mon.DEFAULTS))
_m.up, _m.last = 1, {"active_workers": 2, "worker_limit": 8, "uptime_seconds": 50, "shed_total": 3, "responses_by_status": {"200": 9, "401": 2}}
_text = mon.prometheus_text(_m, [{"alert": "readiness-failing"}])
assert 'tokenscope_responses_total{code="401"} 2' in _text and 'tokenscope_alert_firing{alert="readiness-failing"} 1' in _text
assert 'tokenscope_alert_firing{alert="provider-unreachable"} 0' in _text and "tokenscope_provider_up 1" in _text
_emitted = set(_re.findall(r"^# TYPE (\w+)", _text, _re.M))
_rules = _yaml.safe_load((ROOT / "deploy/operations/prometheus/tokenscope-rules.yml").read_text())
_used = set()
for _g in _rules["groups"]:
    for _r in _g["rules"]:
        _used |= {n for n in _re.findall(r"\btokenscope_\w+", _r["expr"])}
assert _used and _used <= _emitted, f"rules use metrics the monitor does not emit: {_used - _emitted}"
_am = _yaml.safe_load((ROOT / "deploy/operations/prometheus/alertmanager.yml").read_text())
assert all(set(r) == {"name"} for r in _am["receivers"]), "an Alertmanager receiver has an integration: delivery must stay disabled"
_t = Path(_tf.mkdtemp()) / "t.prom"
mon.write_textfile(_t, _text)
assert _t.read_text() == _text and not _t.with_name("t.prom.tmp").exists()
print("ok   prometheus textfile, rules use emitted metrics, alertmanager delivery disabled")
