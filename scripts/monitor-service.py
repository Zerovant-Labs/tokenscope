#!/usr/bin/env python3
"""Local alerting for a TokenScope HTTP provider (O18). Read-only; sends no notification off-host.

Each pass probes `/health`, `/api/ready`, `/api/metrics` and the embedded page, then evaluates the
alerts defined in deploy/operations/alerts.yaml that those signals can support. Alerts print as JSON
lines on stdout and, with --alert-log, append to a file you choose. Nothing is emailed or posted.

Platform signals (CPU, memory, temporary space, container restarts) and the reverse-proxy log are not
visible to this script. `provider-restarting` is inferred from `uptime_seconds` going backwards.

The bearer token is read from the environment variable named by --token-env (default
TOKENSCOPE_SERVE_TOKEN). It is sent only as an Authorization header and is never printed or logged.

The thresholds below are the starting baseline the owner approved on 2026-12-18 (owner decision packet,
section 2). They are a baseline to tune after the first month of recorded results, not a service level.
Monitoring stays local: there is no uptime guarantee, no external notification and no deployment.
Durations are in seconds and become a number of passes at the chosen interval (30 s by default).

    python3 scripts/monitor-service.py --url http://127.0.0.1:8787 --once
    python3 scripts/monitor-service.py --url http://127.0.0.1:8787 --interval 30 --alert-log alerts.jsonl

Exit status (--once, or --watch --passes N): 0 no alert firing, 1 an alert firing, 2 bad usage.
"""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

DEFAULTS = {
    "unreachable_seconds": 90,  # no answer from /health: High
    "saturated_seconds": 60,  # every worker busy (or /health 503): Medium
    "saturated_escalate_seconds": 150,  # busy past one deadline: marked escalated
    "shed_seconds": 90,  # requests shed on consecutive passes: Medium
    "readiness_seconds": 90,  # /api/ready failing: Medium
    "probe_seconds": 90,  # the monitor cannot read the signals: Medium
    "denials_per_pass": 20,  # new 401/403/429 responses in one pass
    "restart_window_seconds": 3600,  # two restarts inside this are Medium; one is Low
    "saturated_ratio": 1.0,  # active_workers / worker_limit at or above this is saturation
    "timeout_seconds": 5.0,
    # Resource alerts. Each is OFF at 0 because no baseline was measured on a real platform, so no threshold is approved.
    # They read the provider process (--provider-pid) and a temporary directory (--temp-path) on this machine only.
    "cpu_percent": 0.0,  # CPU of one core, averaged between passes; 0 disables
    "cpu_seconds": 120,
    "memory_bytes": 0,  # resident memory of the provider process; 0 disables
    "memory_seconds": 90,
    "temp_free_min_ratio": 0.0,  # free fraction of the temp filesystem below which it alerts; 0 disables
    "temp_seconds": 90,
}

SEVERITY = {
    "provider-unreachable": "high",
    "provider-saturated": "medium",
    "readiness-failing": "medium",
    "page-digest-mismatch": "high",
    "probe-itself-failing": "medium",
    "provider-cpu-high": "medium",
    "provider-memory-high": "medium",
    "temp-space-low": "medium",
}

# Alert ids come from deploy/operations/alerts.yaml. `source` marks which this script can observe.
SUPPORTED = (
    "provider-unreachable",
    "provider-saturated",
    "readiness-failing",
    "denials-rising",
    "provider-restarting",
    "page-digest-mismatch",
    "probe-itself-failing",
    "provider-cpu-high",
    "provider-memory-high",
    "temp-space-low",
)


def cpu_seconds(text):
    """Parse ps cputime: [[dd-]hh:]mm:ss[.cc] (Linux gives whole seconds, macOS hundredths)."""
    days, _, rest = text.strip().rpartition("-")
    parts = [float(x) for x in rest.split(":")]
    total = 0.0
    for value in parts:
        total = total * 60 + value
    return total + (int(days) * 86400 if days else 0)


def read_process(pid):
    """Resident bytes and cumulative CPU seconds of one process, or None if it cannot be read."""
    try:
        done = subprocess.run(["ps", "-o", "rss=,cputime=", "-p", str(int(pid))], capture_output=True, text=True, timeout=5)
        rss, cpu = done.stdout.split()
        return int(rss) * 1024, cpu_seconds(cpu)
    except (ValueError, OSError, subprocess.SubprocessError):
        return None


def pinned_page_digest():
    text = (ROOT / "integration" / "components.toml").read_text()
    match = re.search(r'^bundle_sha256\s*=\s*"([0-9a-f]{64})"', text, re.M)
    return match.group(1) if match else None


def get(base, path, token, timeout):
    """Return (status, body_bytes), or (None, error_kind). Never raises on HTTP errors."""
    request = urllib.request.Request(base + path)
    if token:
        request.add_header("Authorization", "Bearer " + token)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return response.status, response.read(4 * 1024 * 1024)
    except urllib.error.HTTPError as error:
        return error.code, error.read(1024 * 1024)
    except (urllib.error.URLError, TimeoutError, ConnectionError, OSError) as error:
        reason = getattr(error, "reason", error)
        return None, "timeout" if isinstance(reason, TimeoutError) else type(reason).__name__


def parse(body):
    try:
        value = json.loads(body)
        return value if isinstance(value, dict) else None
    except (ValueError, TypeError):
        return None


class Monitor:
    def __init__(self, base, token, digest, limits, interval=30.0, once=False, pid=None, temp_path=None, clock=time.monotonic):
        self.base, self.token, self.digest, self.limits = base.rstrip("/"), token, digest, limits
        self.pid, self.temp_path, self.clock, self.cpu_last = pid, temp_path, clock, None
        self.interval, self.once = interval, once
        self.restarts = []  # pass numbers of observed restarts
        self.streaks = {}
        self.last = None  # previous metrics, for deltas
        self.up = None  # 1 if /health answered on the last pass, 0 if not
        self.passes = self.answered = self.alerting = 0  # observed availability, this run only

    def streak(self, key, failing):
        self.streaks[key] = self.streaks.get(key, 0) + 1 if failing else 0
        return self.streaks[key]

    def need(self, seconds):
        """Consecutive passes that cover `seconds`. A --once run has two passes, so it needs at most two."""
        passes = max(1, -(-int(seconds) // max(int(self.interval), 1)))
        return min(passes, 2) if self.once else passes

    def pass_once(self):
        """Probe once, count it toward the run's availability, and return the firing alerts."""
        fire = self.probe()
        self.passes += 1
        self.alerting += bool(fire)
        return fire

    def summary(self):
        """What this run observed. It is not an uptime measurement of the service over time."""
        return {
            "passes": self.passes,
            "passes_with_health_answer": self.answered,
            "passes_with_alert": self.alerting,
            "observed_answer_ratio": round(self.answered / self.passes, 4) if self.passes else None,
        }

    def probe(self):
        """Probe once and return the list of firing alerts, each with its approved severity."""
        t = self.limits["timeout_seconds"]
        fire = []
        busy = []  # reasons this pass shows saturation

        def alert(alert_id, detail, severity=None, **extra):
            fire.append({"alert": alert_id, "severity": severity or SEVERITY[alert_id], "detail": detail, **extra})

        status, body = get(self.base, "/health", None, t)
        unreachable = status is None
        self.up = 0 if unreachable else 1
        self.answered += not unreachable
        count = self.streak("unreachable", unreachable)
        if count >= self.need(self.limits["unreachable_seconds"]):
            alert("provider-unreachable", f"no answer from /health ({body}) for {count} passes")
        self.resources(alert)  # independent of whether the provider answers: a hung process still has a size
        if unreachable:
            self.streak("probe", True)
            self.streak("busy", False)
            return fire  # nothing else can be read; do not report health
        if status == 503:
            busy.append("/health returned 503: the process is up and has no free worker")

        if self.digest:
            page_status, page = get(self.base, "/", None, t)
            if page_status == 200 and hashlib.sha256(page).hexdigest() != self.digest:
                alert("page-digest-mismatch", "GET / does not match bundle_sha256 in integration/components.toml")
            elif page_status not in (200, 503):
                alert("page-digest-mismatch", f"GET / returned {page_status}")

        ready_status, ready_body = get(self.base, "/api/ready", self.token, t)
        metrics_status, metrics_body = get(self.base, "/api/metrics", self.token, t)
        blind = None
        if ready_status in (401, 404) or metrics_status in (401, 404):
            # The signals are unavailable (no token, wrong token, or the provider has none). Silence
            # must not read as health.
            detail = {401: "token missing or wrong", 404: "readiness is off: the provider has no token"}
            blind = detail[ready_status if ready_status in detail else metrics_status]
        else:
            failing = ready_status == 503 and status != 503
            count = self.streak("ready", failing)
            if failing and count >= self.need(self.limits["readiness_seconds"]):
                checks = (parse(ready_body) or {}).get("checks", {})
                failed = sorted(k for k, v in checks.items() if v is False) or ["unknown"]
                alert("readiness-failing", f"failed checks: {', '.join(failed)} for {count} passes")
            metrics = parse(metrics_body) if metrics_status == 200 else None
            if metrics is None:
                blind = f"/api/metrics returned {metrics_status} without metrics"
            else:
                self.read_metrics(metrics, alert, busy)
        count = self.streak("probe", blind is not None)
        if blind and count >= self.need(self.limits["probe_seconds"]):
            alert("probe-itself-failing", f"{blind} for {count} passes")
        # Saturation: every worker busy (or /health 503) for the approved duration, or shedding on
        # consecutive passes. A longer run is marked escalated; the severity does not change.
        count = self.streak("busy", bool(busy))
        shed_count = self.streaks.get("shed", 0)
        reasons = list(busy) if count >= self.need(self.limits["saturated_seconds"]) else []
        if shed_count >= self.need(self.limits["shed_seconds"]):
            reasons.append(f"requests shed on {shed_count} consecutive passes")
        if reasons:
            escalated = count >= self.need(self.limits["saturated_escalate_seconds"])
            alert("provider-saturated", "; ".join(reasons), escalated=escalated)
        return fire

    def resources(self, alert):
        """CPU, memory and temporary space of this machine. Each is off until its threshold is set above zero."""
        lim = self.limits
        if self.pid is not None and (lim["cpu_percent"] > 0 or lim["memory_bytes"] > 0):
            sample = read_process(self.pid)
            blind = self.streak("resource-blind", sample is None)
            if sample is None:
                if blind >= self.need(lim["probe_seconds"]):
                    alert("probe-itself-failing", f"provider process {self.pid} cannot be read for {blind} passes (not running, or not permitted)")
            else:
                rss, cpu = sample
                if lim["memory_bytes"] > 0:
                    count = self.streak("memory", rss >= lim["memory_bytes"])
                    if count >= self.need(lim["memory_seconds"]):
                        alert("provider-memory-high", f"resident memory {rss} bytes is at or above {int(lim['memory_bytes'])} for {count} passes")
                if lim["cpu_percent"] > 0:
                    now = self.clock()
                    if self.cpu_last is not None and now > self.cpu_last[0] and cpu >= self.cpu_last[1]:
                        used = (cpu - self.cpu_last[1]) / (now - self.cpu_last[0]) * 100
                        count = self.streak("cpu", used >= lim["cpu_percent"])
                        if count >= self.need(lim["cpu_seconds"]):
                            alert("provider-cpu-high", f"CPU {used:.0f}% of one core is at or above {lim['cpu_percent']:g}% for {count} passes")
                    self.cpu_last = (now, cpu)
        if self.temp_path and lim["temp_free_min_ratio"] > 0:
            try:
                usage = shutil.disk_usage(self.temp_path)
                low = usage.free / usage.total < lim["temp_free_min_ratio"]
                count = self.streak("temp", low)
                if low and count >= self.need(lim["temp_seconds"]):
                    alert("temp-space-low", f"{usage.free / usage.total:.1%} free under {self.temp_path}, below {lim['temp_free_min_ratio']:.1%}, for {count} passes")
            except OSError as error:
                if self.streak("temp-blind", True) >= self.need(lim["probe_seconds"]):
                    alert("probe-itself-failing", f"temporary space {self.temp_path} cannot be read ({error.strerror})")

    def read_metrics(self, m, alert, busy):
        limit = max(int(m.get("worker_limit", 0)), 1)
        if m.get("active_workers", 0) / limit >= self.limits["saturated_ratio"]:
            busy.append(f"{m['active_workers']} of {limit} workers busy")
        prev, self.last = self.last, m
        if prev is None:
            self.streak("shed", False)
            return
        if m["uptime_seconds"] < prev["uptime_seconds"]:
            self.restarts.append(self.passes)
            window = self.limits["restart_window_seconds"] / max(self.interval, 1)
            recent = [n for n in self.restarts if self.passes - n <= window]
            alert("provider-restarting", "uptime went backwards: the process restarted and counters reset",
                  "medium" if len(recent) >= 2 else "low")
            self.streak("shed", False)
            return  # counters reset, deltas are meaningless this pass
        delta = {code: max(count - prev["responses_by_status"].get(code, 0), 0)
                 for code, count in m["responses_by_status"].items() if code in ("401", "403", "429")}
        if sum(delta.values()) >= self.limits["denials_per_pass"]:
            alert("denials-rising", f"{sum(delta.values())} new 401/403/429 responses since the last pass: {delta}",
                  "medium" if delta.get("401") else "low")
        self.streak("shed", m["shed_total"] > prev["shed_total"])

def prometheus_text(mon, firing):
    """Prometheus text exposition of the last pass, for the node_exporter textfile collector. Local file only; nothing is pushed."""
    lines = []

    def metric(name, kind, help_text, samples):
        lines.append(f"# HELP {name} {help_text}")
        lines.append(f"# TYPE {name} {kind}")
        lines.extend(f"{name}{labels} {value}" for labels, value in samples)

    metric("tokenscope_provider_up", "gauge", "1 if /health answered on the last pass.", [("", 0 if mon.up is None else mon.up)])
    m = mon.last or {}
    if m:
        metric("tokenscope_workers_active", "gauge", "Busy provider workers.", [("", m.get("active_workers", 0))])
        metric("tokenscope_workers_limit", "gauge", "Provider worker limit.", [("", m.get("worker_limit", 0))])
        metric("tokenscope_uptime_seconds", "gauge", "Provider uptime; a drop means a restart.", [("", m.get("uptime_seconds", 0))])
        metric("tokenscope_shed_total", "counter", "Requests shed for capacity.", [("", m.get("shed_total", 0))])
        metric("tokenscope_responses_total", "counter", "Responses by status code.",
               [(f'{{code="{code}"}}', n) for code, n in sorted(m.get("responses_by_status", {}).items())])
    on = {f["alert"] for f in firing}
    metric("tokenscope_alert_firing", "gauge", "1 while the local evaluator has this alert firing.",
           [(f'{{alert="{a}"}}', int(a in on)) for a in SUPPORTED])
    return "\n".join(lines) + "\n"


def write_textfile(path, text):
    """Replace the file atomically so a scrape never reads half of it."""
    target = Path(path)
    temp = target.with_name(target.name + ".tmp")
    temp.write_text(text)
    temp.replace(target)


NOTIFY_DEFAULTS = {
    "repeat_seconds": 900.0,  # a still-firing alert is repeated at most this often
    "cooldown_seconds": 300.0,  # a re-fire this soon after recovery is recorded but not announced
    "recover_passes": 2,  # consecutive clear passes before an alert counts as recovered
    "history_max_bytes": 1048576,  # the history file rotates to <name>.1 beyond this
}


class Notifier:
    """Turns each pass's firing alerts into local events: fired, still-firing, recovered, and suppressed duplicates.

    Delivery is a line on stdout and in files you choose. There is no external channel and none can be configured:
    the evaluator is local by design. Alerts are keyed by alert id. `now` is seconds on any steady clock.
    """

    def __init__(self, settings=None):
        self.cfg = {**NOTIFY_DEFAULTS, **(settings or {})}
        self.state = {}

    def process(self, fire, now):
        """Return events: [{event, alert, notify, ...}]. `notify` says whether a person should be told."""
        c, events, firing = self.cfg, [], {a["alert"]: a for a in fire}
        for alert_id, a in firing.items():
            st = self.state.setdefault(alert_id, {"active": False, "notified": False, "since": now, "last_emit": None,
                                                  "duplicates": 0, "clear": 0, "recovered_at": None})
            st["clear"] = 0
            base = {"alert": alert_id, "severity": a["severity"], "detail": a["detail"]}
            if "escalated" in a:
                base["escalated"] = a["escalated"]
            if not st["active"]:
                st.update(active=True, since=now, duplicates=0, notified=False)
                if st["recovered_at"] is not None and now - st["recovered_at"] < c["cooldown_seconds"]:
                    events.append({"event": "suppressed-cooldown", "notify": False, **base})
                    continue
                st.update(notified=True, last_emit=now)
                events.append({"event": "fired", "notify": True, **base})
            elif not st["notified"] and now - st["recovered_at"] >= c["cooldown_seconds"]:
                st.update(notified=True, last_emit=now)  # it outlasted the cooldown: announce it once
                events.append({"event": "fired", "notify": True, "after_cooldown": True, **base})
            elif st["notified"] and now - st["last_emit"] >= c["repeat_seconds"]:
                st["last_emit"] = now
                events.append({"event": "still-firing", "notify": True, "duplicates_suppressed": st["duplicates"], **base})
                st["duplicates"] = 0
            else:
                st["duplicates"] += 1
        for alert_id, st in self.state.items():
            if st["active"] and alert_id not in firing:
                st["clear"] += 1
                if st["clear"] >= c["recover_passes"]:
                    st.update(active=False, recovered_at=now)
                    events.append({"event": "recovered", "alert": alert_id, "notify": st["notified"],
                                   "duration_seconds": round(now - st["since"], 1)})
        return events


def append_history(path, record, max_bytes):
    """Append one JSON line; keep one rotated generation so the file cannot grow without bound."""
    path = Path(path)
    if path.exists() and path.stat().st_size >= max_bytes:
        path.replace(path.with_name(path.name + ".1"))
    with open(path, "a") as out:
        out.write(json.dumps(record) + "\n")


def load_config(path):
    """Read a monitoring config; refuse anything that would deliver outside this machine."""
    cfg = json.loads(Path(path).read_text())
    if cfg.get("external_delivery") is not False:
        raise ValueError("external_delivery must be false: this monitor never sends a notification off-host")
    for group, known in (("thresholds", DEFAULTS), ("notifications", NOTIFY_DEFAULTS)):
        for name in cfg.get(group, {}):
            if name not in known:
                raise ValueError(f"unknown {group} setting {name!r}")
    return cfg


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--url", required=True, help="provider base URL, e.g. http://127.0.0.1:8787")
    p.add_argument("--token-env", default="TOKENSCOPE_SERVE_TOKEN")
    p.add_argument("--once", action="store_true", help="two quick passes (so rate alerts have a baseline), then exit")
    p.add_argument("--interval", type=float, default=30.0)
    p.add_argument("--passes", type=int, default=0, help="stop after N passes (0 = run until interrupted)")
    p.add_argument("--alert-log", help="append each firing alert as a JSON line to this file")
    p.add_argument("--no-page-check", action="store_true")
    p.add_argument("--provider-pid", type=int, help="process id of the provider on this machine, for the CPU and memory alerts")
    p.add_argument("--temp-path", help="directory whose filesystem the temp-space alert watches")
    p.add_argument("--config", help="monitoring config (JSON); deploy/operations/monitoring.json holds the provisional local thresholds")
    p.add_argument("--history", help="append every event, including suppressed duplicates and recoveries, to this JSONL file")
    p.add_argument("--prom-textfile", help="write the last pass as Prometheus text (node_exporter textfile collector) to this file; nothing is pushed")
    p.add_argument("--set", action="append", default=[], metavar="NAME=VALUE", help="override a local default")
    a = p.parse_args(argv)
    limits = dict(DEFAULTS)
    notify = {}
    if a.config:
        try:
            cfg = load_config(a.config)
        except (OSError, ValueError) as error:
            print(f"bad --config: {error}", file=sys.stderr)
            return 2
        for name, value in cfg.get("thresholds", {}).items():
            limits[name] = type(DEFAULTS[name])(value)
        notify = cfg.get("notifications", {})
    for item in a.set:
        name, _, value = item.partition("=")
        if name not in limits or not value:
            print(f"unknown or empty setting: {name!r}; known: {', '.join(sorted(limits))}", file=sys.stderr)
            return 2
        try:
            limits[name] = type(DEFAULTS[name])(value)
        except ValueError:
            print(f"bad value for {name}", file=sys.stderr)
            return 2
    token = os.environ.get(a.token_env) or None
    digest = None if a.no_page_check else pinned_page_digest()
    mon = Monitor(a.url, token, digest, limits, interval=a.interval, once=a.once, pid=a.provider_pid, temp_path=a.temp_path)
    passes = 2 if a.once else a.passes
    firing_last = []
    notifier = Notifier(notify)
    history_max = int(notifier.cfg["history_max_bytes"])
    n = 0
    try:
        while True:
            n += 1
            firing_last = mon.pass_once()
            if a.prom_textfile:
                write_textfile(a.prom_textfile, prometheus_text(mon, firing_last))
            stamp = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
            for event in notifier.process(firing_last, time.monotonic()):
                line = json.dumps({"time": stamp, **event})
                if a.history:
                    append_history(a.history, {"time": stamp, **event}, history_max)
                if event["notify"]:
                    print(line, flush=True)
                    if a.alert_log:
                        with open(a.alert_log, "a") as log:
                            log.write(line + "\n")
            if passes and n >= passes:
                break
            time.sleep(0.2 if a.once else a.interval)
    except KeyboardInterrupt:
        pass
    summary = {"status": "alert firing" if firing_last else "no alert firing", **mon.summary()}
    print(json.dumps(summary), flush=True)
    if a.history:
        append_history(a.history, {"time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "event": "run-summary", "notify": False, **summary}, history_max)
    if a.alert_log:
        with open(a.alert_log, "a") as log:
            log.write(json.dumps({"time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), **summary}) + "\n")
    return 1 if firing_last else 0


if __name__ == "__main__":
    sys.exit(main())
