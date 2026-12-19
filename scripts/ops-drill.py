#!/usr/bin/env python3
"""Local alert drill: a rule fires, Alertmanager routes it, the local receiver gets it, and the resolution arrives. Standard library.

    python3 scripts/ops-drill.py --prometheus PATH --alertmanager PATH [--promtool PATH] [--amtool PATH] [--out DIR]

Starts, on loopback, a stand-in metrics target (it serves the metric names the Web rules use), Prometheus with the repository's
web-rules.yml (only the `for:` hold of WebUnreachable shortened, so the drill takes seconds not minutes; the expression is unchanged),
Alertmanager with alertmanager-local.yml (only its timers shortened), and the local notification receiver. It then stops the target so
WebUnreachable fires, requires the firing notice in the receiver's mailbox, restarts the target, and requires the resolved notice.
It stops only what it started. Checks first that promtool accepts the rules and the generated configs and that amtool accepts the
Alertmanager config, when those tools are given.

What it shows: the shipped rule expression and routing deliver a firing and a resolved notice to a local receiver. What it does not
show: a real mailbox or pager exists, delivery off this machine, the alerts on a real service (staging-monitoring-run.md did the
unreachable case against the real Web stack), or any other rule's firing. Exit status: 0 drill passed, 1 failed, 2 missing prerequisite.
"""

import argparse
import importlib.util
import json
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROM_DIR = HERE.parent / "deploy/operations/prometheus"
PORTS = {"target": 41991, "prometheus": 41992, "alertmanager": 41993, "receiver": 41990}
METRICS = "tokenscope_audit_writable 1\ntokenscope_records_quarantined 0\ntokenscope_process_start_time_seconds 1\n"


def say(text):
    print(text, flush=True)


class Target:
    """The stand-in service: stop() makes the scrape fail, start() brings it back."""

    def __init__(self):
        self.server = None

    def start(self):
        class H(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def do_GET(self):
                body = METRICS.encode()
                self.send_response(200)
                self.send_header("Content-Type", "text/plain; version=0.0.4")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
        ThreadingHTTPServer.allow_reuse_address = True
        self.server = ThreadingHTTPServer(("127.0.0.1", PORTS["target"]), H)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def stop(self):
        if self.server:
            self.server.shutdown()
            self.server.server_close()
            self.server = None


def tool(path, *args):
    p = subprocess.run([str(path), *args], capture_output=True, text=True)
    return p.returncode, (p.stdout + p.stderr).strip()


def wait_for(check, seconds, label):
    end = time.time() + seconds
    while time.time() < end:
        got = check()
        if got:
            return got
        time.sleep(1)
    raise TimeoutError(f"timed out after {seconds}s waiting for {label}")


def messages():
    with urllib.request.urlopen(f"http://127.0.0.1:{PORTS['receiver']}/messages", timeout=5) as r:
        return json.load(r)["messages"]


def generate(work):
    rules = (PROM_DIR / "web-rules.yml").read_text()
    drill_rules, n = re.subn(r"(alert: WebUnreachable\n\s+expr: up\{job=\"tokenscope-web\"\} == 0\n\s+for: )90s", r"\g<1>4s", rules)
    if n != 1:
        raise SystemExit("web-rules.yml no longer has the WebUnreachable rule this drill shortens; update the drill")
    (work / "web-rules.yml").write_text(drill_rules)
    (work / "prometheus.yml").write_text(f"""global: {{scrape_interval: 2s, evaluation_interval: 2s}}
rule_files: [web-rules.yml]
alerting:
  alertmanagers: [{{static_configs: [{{targets: ["127.0.0.1:{PORTS['alertmanager']}"]}}]}}]
scrape_configs:
  - job_name: tokenscope-web
    metrics_path: /v1/metrics
    static_configs: [{{targets: ["127.0.0.1:{PORTS['target']}"]}}]
""")
    am = (PROM_DIR / "alertmanager-local.yml").read_text()
    am = am.replace("group_wait: 30s", "group_wait: 2s").replace("group_interval: 5m", "group_interval: 3s").replace("repeat_interval: 15m", "repeat_interval: 1h")
    (work / "alertmanager.yml").write_text(am)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--prometheus", type=Path, required=True)
    ap.add_argument("--alertmanager", type=Path, required=True)
    ap.add_argument("--promtool", type=Path)
    ap.add_argument("--amtool", type=Path)
    ap.add_argument("--out", type=Path, help="keep the mailbox and logs here (must be new or empty)")
    a = ap.parse_args(argv)
    for p in (a.prometheus, a.alertmanager):
        if not p.exists():
            say(f"missing {p}")
            return 2
    spec = importlib.util.spec_from_file_location("receiver", HERE / "local-notify-receiver.py")
    receiver = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(receiver)
    procs, target, server = [], Target(), None
    work = Path(tempfile.mkdtemp(prefix="ops-drill-"))
    try:
        generate(work)
        for tool_path, args, what in ((a.promtool, ["check", "rules", str(work / "web-rules.yml")], "rules"),
                                      (a.promtool, ["check", "config", str(work / "prometheus.yml")], "Prometheus config"),
                                      (a.amtool, ["check-config", str(work / "alertmanager.yml")], "Alertmanager config")):
            if tool_path:
                code, out = tool(tool_path, *args)
                if code:
                    say(f"FAIL {what}: {out[-300:]}")
                    return 1
                say(f"ok   {what} accepted")
        mailbox = work / "mailbox.jsonl"
        server = receiver.serve(mailbox, PORTS["receiver"])
        threading.Thread(target=server.serve_forever, daemon=True).start()
        target.start()
        (work / "logs").mkdir()
        for name, cmd in (("alertmanager", [str(a.alertmanager), f"--config.file={work/'alertmanager.yml'}", f"--storage.path={work/'am'}",
                                            f"--web.listen-address=127.0.0.1:{PORTS['alertmanager']}", "--cluster.listen-address="]),
                          ("prometheus", [str(a.prometheus), f"--config.file={work/'prometheus.yml'}", f"--storage.tsdb.path={work/'prom'}",
                                          f"--web.listen-address=127.0.0.1:{PORTS['prometheus']}"])):
            procs.append(subprocess.Popen(cmd, stdout=open(work / "logs" / f"{name}.log", "w"), stderr=subprocess.STDOUT))
        wait_for(lambda: _up(PORTS["prometheus"], "/-/ready") and _up(PORTS["alertmanager"], "/-/ready"), 30, "Prometheus and Alertmanager to be ready")
        say("ok   Prometheus, Alertmanager and the local receiver are running on loopback")
        wait_for(lambda: _target_up(), 20, "the target to be scraped")
        say("ok   the target is scraped and no alert is firing")
        if messages():
            say("FAIL a notice arrived while the target was healthy")
            return 1
        target.stop()
        say("..   target stopped; waiting for WebUnreachable to fire and be delivered")
        firing = wait_for(lambda: [m for m in messages() if m["alertname"] == "WebUnreachable" and m["status"] == "firing"], 60, "the firing notice")
        say(f"ok   firing delivered: {firing[0]['alertname']} ({firing[0]['severity']}): {firing[0]['summary']}")
        target.start()
        say("..   target restarted; waiting for the resolution")
        wait_for(lambda: [m for m in messages() if m["alertname"] == "WebUnreachable" and m["status"] == "resolved"], 60, "the resolved notice")
        say("ok   resolved delivered")
        if a.out:
            a.out.mkdir(parents=True, exist_ok=True)
            shutil.copy(mailbox, a.out / "mailbox.jsonl")
        say("drill passed: the rule fired, Alertmanager routed it, the local receiver got the firing and the resolved notice")
        return 0
    except (TimeoutError, OSError) as error:
        say(f"FAIL {error}")
        for log in sorted((work / "logs").glob("*.log")) if (work / "logs").exists() else []:
            say(f"--- {log.name} (tail)\n" + "\n".join(log.read_text().splitlines()[-6:]))
        return 1
    finally:
        target.stop()
        if server:
            server.shutdown()
            server.server_close()
        for p in procs:
            p.terminate()
        for p in procs:
            try:
                p.wait(10)
            except subprocess.TimeoutExpired:
                p.kill()
        shutil.rmtree(work, ignore_errors=True)


def _up(port, path):
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=2) as r:
            return r.status == 200
    except OSError:
        return False


def _target_up():
    try:
        url = f"http://127.0.0.1:{PORTS['prometheus']}/api/v1/query?query=" + urllib.parse.quote('up{job="tokenscope-web"}')
        with urllib.request.urlopen(url, timeout=3) as r:
            res = json.load(r)["data"]["result"]
        return bool(res) and res[0]["value"][1] == "1"
    except OSError:
        return False


import urllib.parse  # noqa: E402

if __name__ == "__main__":
    sys.exit(main())
