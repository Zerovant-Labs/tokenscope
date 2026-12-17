#!/usr/bin/env python3
"""Local alerting for a TokenScope HTTP provider (O18). Read-only; sends no notification off-host.

Each pass probes `/health`, `/api/ready`, `/api/metrics` and the embedded page, then evaluates the
alerts defined in deploy/operations/alerts.yaml that those signals can support. Alerts print as JSON
lines on stdout and, with --alert-log, append to a file you choose. Nothing is emailed or posted.

Platform signals (CPU, memory, temporary space, container restarts) and the reverse-proxy log are not
visible to this script. `provider-restarting` is inferred from `uptime_seconds` going backwards.

The bearer token is read from the environment variable named by --token-env (default
TOKENSCOPE_SERVE_TOKEN). It is sent only as an Authorization header and is never printed or logged.

The thresholds below are LOCAL DEFAULTS for a person running this by hand. They are not the
owner-approved production thresholds, which alerts.yaml still leaves unset.

    python3 scripts/monitor-service.py --url http://127.0.0.1:8787 --once
    python3 scripts/monitor-service.py --url http://127.0.0.1:8787 --interval 30 --alert-log alerts.jsonl

Exit status (--once, or --watch --passes N): 0 no alert firing, 1 an alert firing, 2 bad usage.
"""

import argparse
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

DEFAULTS = {
    "fail_passes": 3,  # consecutive failing passes before an unreachable/readiness alert fires
    "saturated_ratio": 1.0,  # active_workers / worker_limit at or above this is saturation
    "denials_per_pass": 20,  # new 401/403/429 responses in one interval
    "shed_per_pass": 1,  # new shed responses in one interval
    "deadline_stops_per_pass": 1,  # new workloads stopped at their deadline in one interval
    "timeout_seconds": 5.0,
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
)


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
    def __init__(self, base, token, digest, limits):
        self.base, self.token, self.digest, self.limits = base.rstrip("/"), token, digest, limits
        self.streaks = {}
        self.last = None  # previous metrics, for deltas
        self.passes = self.answered = self.alerting = 0  # observed availability, this run only

    def streak(self, key, failing):
        self.streaks[key] = self.streaks.get(key, 0) + 1 if failing else 0
        return self.streaks[key]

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
        """Probe once and return the list of firing alerts."""
        t = self.limits["timeout_seconds"]
        fire = []

        def alert(alert_id, detail):
            fire.append({"alert": alert_id, "detail": detail})

        status, body = get(self.base, "/health", None, t)
        unreachable = status is None
        self.answered += not unreachable
        if self.streak("unreachable", unreachable) >= self.limits["fail_passes"]:
            alert("provider-unreachable", f"no answer from /health ({body}) for {self.streaks['unreachable']} passes")
        if unreachable:
            self.streak("probe", True)
            return fire  # nothing else can be read; do not report health
        if status == 503:
            alert("provider-saturated", "/health returned 503: the process is up and has no free worker")

        if self.digest:
            page_status, page = get(self.base, "/", None, t)
            if page_status == 200 and hashlib.sha256(page).hexdigest() != self.digest:
                alert("page-digest-mismatch", "GET / does not match bundle_sha256 in integration/components.toml")
            elif page_status not in (200, 503):
                alert("page-digest-mismatch", f"GET / returned {page_status}")

        ready_status, ready_body = get(self.base, "/api/ready", self.token, t)
        metrics_status, metrics_body = get(self.base, "/api/metrics", self.token, t)
        if ready_status in (401, 404) or metrics_status in (401, 404):
            # The signals are unavailable (no token, wrong token, or the provider has none). Silence
            # must not read as health.
            detail = {401: "token missing or wrong", 404: "readiness is off: the provider has no token"}
            alert("probe-itself-failing", detail[ready_status if ready_status in detail else metrics_status])
        else:
            if ready_status == 503 and status != 503:
                checks = (parse(ready_body) or {}).get("checks", {})
                failed = sorted(k for k, v in checks.items() if v is False) or ["unknown"]
                if self.streak("ready", True) >= self.limits["fail_passes"]:
                    alert("readiness-failing", "failed checks: " + ", ".join(failed))
            else:
                self.streak("ready", False)
            metrics = parse(metrics_body) if metrics_status == 200 else None
            if metrics is None:
                alert("probe-itself-failing", f"/api/metrics returned {metrics_status} without metrics")
            else:
                self.read_metrics(metrics, alert)
        self.streak("probe", any(f["alert"] == "probe-itself-failing" for f in fire))
        return fire

    def read_metrics(self, m, alert):
        limit = max(int(m.get("worker_limit", 0)), 1)
        if m.get("active_workers", 0) / limit >= self.limits["saturated_ratio"]:
            alert("provider-saturated", f"{m['active_workers']} of {limit} workers busy")
        prev, self.last = self.last, m
        if prev is None:
            return
        if m["uptime_seconds"] < prev["uptime_seconds"]:
            alert("provider-restarting", "uptime went backwards: the process restarted and counters reset")
            return  # counters reset, deltas are meaningless this pass
        denied = sum(
            max(count - prev["responses_by_status"].get(code, 0), 0)
            for code, count in m["responses_by_status"].items()
            if code in ("401", "403", "429")
        )
        if denied >= self.limits["denials_per_pass"]:
            alert("denials-rising", f"{denied} new 401/403/429 responses since the last pass")
        if m["shed_total"] - prev["shed_total"] >= self.limits["shed_per_pass"]:
            alert("provider-saturated", f"{m['shed_total'] - prev['shed_total']} requests shed since the last pass")
        if m["deadline_stops_total"] - prev["deadline_stops_total"] >= self.limits["deadline_stops_per_pass"]:
            alert("provider-saturated", "workloads stopped at their deadline since the last pass")


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--url", required=True, help="provider base URL, e.g. http://127.0.0.1:8787")
    p.add_argument("--token-env", default="TOKENSCOPE_SERVE_TOKEN")
    p.add_argument("--once", action="store_true", help="two quick passes (so rate alerts have a baseline), then exit")
    p.add_argument("--interval", type=float, default=30.0)
    p.add_argument("--passes", type=int, default=0, help="stop after N passes (0 = run until interrupted)")
    p.add_argument("--alert-log", help="append each firing alert as a JSON line to this file")
    p.add_argument("--no-page-check", action="store_true")
    p.add_argument("--set", action="append", default=[], metavar="NAME=VALUE", help="override a local default")
    a = p.parse_args(argv)
    limits = dict(DEFAULTS)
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
    mon = Monitor(a.url, token, digest, limits)
    passes = 2 if a.once else a.passes
    if a.once:
        limits["fail_passes"] = min(limits["fail_passes"], 2)  # two passes must be able to alert
    firing_last = []
    n = 0
    try:
        while True:
            n += 1
            firing_last = mon.pass_once()
            stamp = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
            for f in firing_last:
                line = json.dumps({"time": stamp, **f})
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
    if a.alert_log:
        with open(a.alert_log, "a") as log:
            log.write(json.dumps({"time": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), **summary}) + "\n")
    return 1 if firing_last else 0


if __name__ == "__main__":
    sys.exit(main())
