#!/usr/bin/env python3
"""Measure service isolation behavior before launch, against the real provider and CLI.

Five groups of checks, all on loopback with synthetic requests and benign workloads:

  resource      the limiter and benign fixtures from check-service-limits.py, and the provider
                under benign load
  access        denial behavior: token, origin, rate limit, disabled execution, public mode
  cancellation  stopping the provider while every worker is busy, and whether a client that
                disconnects cancels the work it started
  artifacts     whether runs, tenants and the provider keep their files apart
  recovery      killing a saturated provider and starting a fresh one

Each check is PASS (the requirement held), GAP (a known requirement is not met by the product as
built) or FAIL (something unexpectedly broke). Acceptance needs no GAP and no FAIL. A check that
cannot run is SKIP and counts as not accepted. The RPC endpoints point at local sockets, so
nothing leaves the machine and no program is executed.

    python3 scripts/check-service-isolation.py --binary target/release/tokenscope
"""

import argparse
import importlib.util
import json
import os
import platform
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = "synthetic-token-0123456789"
VALID_SCAN = "/api/scan?input=11111111111111111111111111111111&cluster=devnet"
INVALID_SCAN = "/api/scan?input=not-an-address"
WORKERS = 8


def load_limits():
    sys.dont_write_bytecode = True  # a measurement tool should not leave files in the tree
    spec = importlib.util.spec_from_file_location("check_service_limits", ROOT / "scripts/check-service-limits.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def http(port, path, method="GET", headers=None, body=None, timeout=5):
    request = urllib.request.Request(f"http://127.0.0.1:{port}{path}", data=body, method=method, headers=headers or {})
    try:
        with urllib.request.urlopen(request, timeout=timeout) as reply:
            return reply.status, reply.read(), dict(reply.headers)
    except urllib.error.HTTPError as error:
        return error.code, error.read(), dict(error.headers)
    except OSError as error:
        return None, str(error).encode(), {}


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


class Tarpit:
    """A local socket that accepts connections and never answers, so an RPC call hangs."""

    def __init__(self):
        self.sock = socket.socket()
        self.sock.bind(("127.0.0.1", 0))
        self.sock.listen(64)
        self.port = self.sock.getsockname()[1]
        self.held = []
        threading.Thread(target=self._accept, daemon=True).start()

    def _accept(self):
        while True:
            try:
                conn, _ = self.sock.accept()
            except OSError:
                return
            self.held.append(conn)

    def close(self):
        for conn in self.held:
            conn.close()
        self.sock.close()


class Provider:
    def __init__(self, binary, env=None, bind="127.0.0.1:0", cwd=None, tmpdir=None, rpc_port=9):
        base = {k: v for k, v in os.environ.items() if not k.startswith("TOKENSCOPE_SERVE_")}
        for cluster in ("MAINNET", "DEVNET", "TESTNET"):
            base[f"TOKENSCOPE_RPC_{cluster}"] = f"http://127.0.0.1:{rpc_port}"
        if tmpdir:
            base["TMPDIR"] = str(tmpdir)
        base.update(env or {})
        self.process = subprocess.Popen(
            [str(binary), "serve", "--bind", bind], env=base, cwd=cwd, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, start_new_session=True, text=True)
        self.lines, self.port = [], None
        threading.Thread(target=self._read, daemon=True).start()
        deadline = time.monotonic() + 5
        while self.port is None and time.monotonic() < deadline and self.process.poll() is None:
            time.sleep(0.02)

    def _read(self):
        for line in self.process.stdout:
            self.lines.append(line.rstrip())
            if "listening on http://" in line and self.port is None:
                self.port = int(line.rsplit(":", 1)[1])

    def stop(self, sig=signal.SIGKILL):
        try:
            os.killpg(self.process.pid, sig)
        except ProcessLookupError:
            pass
        started = time.monotonic()
        try:
            self.process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait()
        return round(time.monotonic() - started, 3)

    def group_size(self):
        listing = subprocess.run(["ps", "-A", "-o", "pgid="], capture_output=True, text=True).stdout.split()
        return sum(1 for pgid in listing if pgid == str(self.process.pid))


def hold(port):
    sock = socket.create_connection(("127.0.0.1", port), timeout=5)
    sock.sendall(f"GET {VALID_SCAN} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n".encode())
    return sock


def saturate(provider):
    held = [hold(provider.port) for _ in range(WORKERS)]
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        if http(provider.port, "/health", timeout=2)[0] == 503:
            return held, True
        time.sleep(0.1)
    return held, False


class Report:
    def __init__(self):
        self.rows = []

    def add(self, group, name, result, measured, note=""):
        self.rows.append({"group": group, "check": name, "result": result, "measured": measured, "note": note})


def access_checks(binary, report):
    group = "access"
    with_token = Provider(binary, {"TOKENSCOPE_SERVE_TOKEN": TOKEN})
    try:
        p = with_token.port
        no_token = http(p, INVALID_SCAN)
        wrong = http(p, INVALID_SCAN, headers={"Authorization": "Bearer wrong-token-0123456789"})
        right = http(p, INVALID_SCAN, headers={"Authorization": f"Bearer {TOKEN}"})
        health = http(p, "/health")
        run = http(p, "/api/sbf-run", "POST", body=b"{}")
        report.add(group, "token: anonymous and wrong callers are denied", "PASS" if (no_token[0], wrong[0], run[0]) == (401, 401, 401) and right[0] == 200 and health[0] == 200 else "FAIL",
                   f"no token {no_token[0]}, wrong {wrong[0]}, execution route {run[0]}, right token {right[0]}, health {health[0]}")
        leaked = any(TOKEN in line for line in with_token.lines)
        report.add(group, "token: never printed at startup", "FAIL" if leaked else "PASS", f"banner lines: {len(with_token.lines)}")
    finally:
        with_token.stop()

    origin = Provider(binary, {"TOKENSCOPE_SERVE_ALLOW_ORIGINS": "https://app.example"})
    try:
        evil = http(origin.port, INVALID_SCAN, headers={"Origin": "https://evil.example"})
        listed = http(origin.port, INVALID_SCAN, headers={"Origin": "https://app.example"})
        run = http(origin.port, "/api/sbf-run", "POST", headers={"Origin": "https://evil.example"}, body=b"{}")
        ok = evil[0] == 403 and run[0] == 403 and listed[0] == 200 and listed[2].get("Access-Control-Allow-Origin") == "https://app.example"
        report.add(group, "origin: unlisted browsers are denied", "PASS" if ok else "FAIL", f"unlisted {evil[0]}, execution route {run[0]}, listed {listed[0]}")
    finally:
        origin.stop()

    limited = Provider(binary, {"TOKENSCOPE_SERVE_RATE_LIMIT": "3"})
    try:
        codes = [http(limited.port, INVALID_SCAN)[0] for _ in range(4)]
        retry = http(limited.port, INVALID_SCAN)[2].get("Retry-After")
        report.add(group, "rate limit: the request over budget is refused", "PASS" if codes == [200, 200, 200, 429] and retry else "FAIL", f"statuses {codes}, Retry-After {retry}")
    finally:
        limited.stop()

    off = Provider(binary, {"TOKENSCOPE_SERVE_EXECUTION": "off"})
    try:
        denied = http(off.port, "/api/sbf-run", "POST", body=b"{}")
        report.add(group, "execution can be disabled", "PASS" if denied[0] == 403 else "FAIL", f"execution route {denied[0]}")
    finally:
        off.stop()

    public_env = {"TOKENSCOPE_SERVE_MODE": "public", "TOKENSCOPE_SERVE_TOKEN": TOKEN, "TOKENSCOPE_SERVE_RATE_LIMIT": "50"}
    public = Provider(binary, public_env)
    try:
        bearer = {"Authorization": f"Bearer {TOKEN}"}
        anonymous = http(public.port, "/api/sbf-run", "POST", body=b"{}")
        authed = http(public.port, "/api/sbf-run", "POST", headers=bearer, body=b"{}")
        health = http(public.port, "/health")
        wildcard = health[2].get("Access-Control-Allow-Origin") == "*"
        ok = anonymous[0] == 401 and authed[0] == 403 and not wildcard
        report.add(group, "public mode: no execution, no wildcard CORS", "PASS" if ok else "FAIL", f"anonymous {anonymous[0]}, authenticated {authed[0]}, wildcard CORS {wildcard}")
    finally:
        public.stop()

    refused = subprocess.run([str(binary), "serve", "--bind", "127.0.0.1:0"], capture_output=True, text=True, timeout=10,
                             env={**os.environ, "TOKENSCOPE_SERVE_MODE": "public", "TOKENSCOPE_SERVE_TOKEN": TOKEN})
    ok = refused.returncode == 3 and "requires TOKENSCOPE_SERVE_RATE_LIMIT" in refused.stderr and TOKEN not in refused.stderr
    report.add(group, "public mode refuses an unsafe configuration", "PASS" if ok else "FAIL", f"exit {refused.returncode}, secret absent from output: {TOKEN not in refused.stderr}")


def cancellation_checks(binary, report):
    group = "cancellation"
    tarpit = Tarpit()
    provider = Provider(binary, rpc_port=tarpit.port)
    held = []
    try:
        held, saturated = saturate(provider)
        report.add(group, "setup: all workers held by a hung upstream", "PASS" if saturated else "FAIL", f"{WORKERS} requests hold {WORKERS} workers" if saturated else "never saturated")
        if not saturated:
            return
        for sock in held:
            sock.close()
        time.sleep(3)
        after = http(provider.port, "/health", timeout=2)[0]
        report.add(group, "a client that disconnects cancels the work it started", "GAP" if after == 503 else "PASS",
                   f"3 s after every client disconnected, health still {after}",
                   "In-flight work continues until the upstream call ends, up to about a minute. Only terminating the provider stops it.")
        elapsed = provider.stop(signal.SIGTERM)
        closed = http(provider.port, "/health", timeout=1)[0] is None
        report.add(group, "terminating a saturated provider stops it promptly", "PASS" if elapsed < 2 and closed and provider.group_size() == 0 else "FAIL",
                   f"SIGTERM, exited in {elapsed}s, port closed: {closed}, survivors: {provider.group_size()}")
    finally:
        for sock in held:
            sock.close()
        provider.stop()
        tarpit.close()


def artifact_checks(binary, programs, report):
    group = "artifacts"
    tarpit_free = Provider(binary)
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        cwd, tmp = work / "cwd", work / "tmp"
        cwd.mkdir()
        tmp.mkdir()
        tarpit_free.stop()
        provider = Provider(binary, cwd=cwd, tmpdir=tmp)
        try:
            for _ in range(150):
                http(provider.port, INVALID_SCAN)
                http(provider.port, "/health")
            http(provider.port, "/")
            leftovers = [str(p.relative_to(work)) for p in work.rglob("*")]
            leftovers = [p for p in leftovers if p not in ("cwd", "tmp")]
            report.add(group, "the provider writes no files on non-execution routes", "PASS" if not leftovers else "FAIL",
                       f"300 benign requests; files created in its working directory and temporary directory: {len(leftovers)}")
        finally:
            provider.stop()

        if programs is None or not (programs / "demo_escrow_vulnerable.so").exists():
            report.add(group, "runs write only inside their own output directory", "SKIP", "no fixtures: pass --programs")
            report.add(group, "tenants sharing an output directory stay apart", "SKIP", "no fixtures: pass --programs")
            return
        env = {**os.environ, "TOKENSCOPE_PROGRAM_DIR": str(programs), "TMPDIR": str(tmp)}
        out_a, out_b = work / "tenant-a", work / "tenant-b"
        for out in (out_a, out_b):
            subprocess.run([str(binary), "run", "--target", "demo-escrow-vulnerable", "--count", "0", "--out", str(out)],
                           env=env, cwd=cwd, capture_output=True, timeout=120)
        files_a = {p.relative_to(out_a) for p in out_a.rglob("*") if p.is_file()}
        files_b = {p.relative_to(out_b) for p in out_b.rglob("*") if p.is_file()}
        strays = [p for p in work.iterdir() if p.name not in ("cwd", "tmp", "tenant-a", "tenant-b")]
        stray_files = [p for p in list(cwd.rglob("*")) + list(tmp.rglob("*"))]
        ok = files_a and files_a == files_b and not strays and not stray_files
        report.add(group, "runs write only inside their own output directory", "PASS" if ok else "FAIL",
                   f"two runs, {len(files_a)} files each, stray files outside the output directories: {len(strays) + len(stray_files)}")

        other = work / "other-programs"
        shutil.copytree(programs, other)
        shutil.copy(other / "demo_escrow_corrected.so", other / "demo_escrow_vulnerable.so")
        shared = work / "shared"
        subprocess.run([str(binary), "run", "--target", "demo-escrow-vulnerable", "--count", "0", "--out", str(shared)],
                       env=env, cwd=cwd, capture_output=True, timeout=120)
        campaign = next(shared.glob("cp_*/campaign.json"))
        before = campaign.read_bytes()
        second = subprocess.run([str(binary), "run", "--target", "demo-escrow-vulnerable", "--count", "0", "--out", str(shared)],
                                env={**env, "TOKENSCOPE_PROGRAM_DIR": str(other)}, cwd=cwd, capture_output=True, timeout=120)
        replaced = campaign.read_bytes() != before
        report.add(group, "tenants sharing an output directory stay apart", "GAP" if replaced else "PASS",
                   f"second run exit {second.returncode}; the first run's campaign.json {'was replaced' if replaced else 'was kept'}; directories: {len(list(shared.iterdir()))}",
                   "Campaign IDs derive from the inputs, not the build or the caller, so two tenants running the same scenario name the same directory. Give each tenant its own output directory.")


def recovery_checks(binary, report):
    group = "recovery"
    tarpit = Tarpit()
    port = free_port()
    env = {"TOKENSCOPE_SERVE_TOKEN": TOKEN, "TOKENSCOPE_SERVE_RATE_LIMIT": "3"}
    first = Provider(binary, env, bind=f"127.0.0.1:{port}", rpc_port=tarpit.port)
    held = []
    second = None
    try:
        bearer = {"Authorization": f"Bearer {TOKEN}"}
        used = [http(port, INVALID_SCAN, headers=bearer)[0] for _ in range(4)]
        report.add(group, "setup: the rate limit is exhausted before the crash", "PASS" if used == [200, 200, 200, 429] else "FAIL", f"statuses {used}")
        elapsed = first.stop(signal.SIGKILL)
        report.add(group, "a killed provider leaves nothing running", "PASS" if first.group_size() == 0 and http(port, "/health", timeout=1)[0] is None else "FAIL",
                   f"SIGKILL, gone in {elapsed}s, survivors {first.group_size()}")
        restarted = time.monotonic()
        second = Provider(binary, env, bind=f"127.0.0.1:{port}", rpc_port=tarpit.port)
        status = None
        while time.monotonic() - restarted < 3:
            status = http(port, "/health", timeout=1)[0]
            if status == 200:
                break
            time.sleep(0.05)
        took = round(time.monotonic() - restarted, 2)
        report.add(group, "a replacement starts on the same port at once", "PASS" if status == 200 else "FAIL", f"health {status} after {took}s")
        denied = http(port, INVALID_SCAN)[0]
        report.add(group, "the access policy survives a restart", "PASS" if denied == 401 else "FAIL", f"anonymous request after restart: {denied}")
        fresh = http(port, INVALID_SCAN, headers=bearer)[0]
        report.add(group, "quota counters are not kept across a restart", "PASS" if fresh == 200 else "FAIL",
                   f"the exhausted caller gets {fresh} after restart",
                   "State is in memory. A restart gives every caller a fresh budget, so restarts must not be triggerable by callers.")
    finally:
        for sock in held:
            sock.close()
        first.stop()
        if second:
            second.stop()
        tarpit.close()

    # Recovery of a saturated provider: kill it while every worker is held, then serve again.
    tarpit = Tarpit()
    port = free_port()
    victim = Provider(binary, bind=f"127.0.0.1:{port}", rpc_port=tarpit.port)
    held, saturated = saturate(victim)
    try:
        victim.stop(signal.SIGKILL)
        replacement = Provider(binary, bind=f"127.0.0.1:{port}")
        try:
            status = None
            for _ in range(60):
                status = http(port, "/health", timeout=1)[0]
                if status == 200:
                    break
                time.sleep(0.05)
            report.add(group, "a provider killed while saturated is replaced cleanly", "PASS" if saturated and status == 200 else "FAIL",
                       f"saturated before the kill: {saturated}; replacement health {status}")
        finally:
            replacement.stop()
    finally:
        for sock in held:
            sock.close()
        victim.stop()
        tarpit.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--binary", required=True, type=Path, help="the tokenscope binary under test")
    parser.add_argument("--programs", type=Path, default=ROOT / "target/sbf-programs", help="pinned fixture ELF directory")
    parser.add_argument("--json", type=Path, help="write the measurements to this file")
    parser.add_argument("--skip-resource", action="store_true", help="skip the resource group, which check-service-limits.py runs")
    args = parser.parse_args()

    report = Report()
    if not args.skip_resource:
        limits = load_limits()
        for row in limits.verify_enforcement() + limits.provider_under_load(str(args.binary)):
            report.add("resource", row["check"], row["result"], row["measured"], row["caveat"])
    access_checks(args.binary, report)
    cancellation_checks(args.binary, report)
    artifact_checks(args.binary, args.programs, report)
    recovery_checks(args.binary, report)

    width = max(len(r["check"]) for r in report.rows)
    group = None
    for r in report.rows:
        if r["group"] != group:
            group = r["group"]
            print(f"\n[{group}]")
        print(f"{r['result']:4}  {r['check']:<{width}}  {r['measured']}")
        if r["note"]:
            print(f"      note: {r['note']}")
    counts = {k: sum(1 for r in report.rows if r["result"] == k) for k in ("PASS", "GAP", "FAIL", "SKIP")}
    host = {"system": platform.system(), "machine": platform.machine(), "python": platform.python_version(), "cpus": os.cpu_count()}
    print(f"\n{counts['PASS']} PASS, {counts['GAP']} GAP, {counts['FAIL']} FAIL, {counts['SKIP']} SKIP on {host['system']} {host['machine']}")
    print("not verified here: Linux, containers and cgroups, hostile workloads, execution of a program through the provider")
    if args.json:
        args.json.write_text(json.dumps({"host": host, "counts": counts, "results": report.rows}, indent=2) + "\n")
    if counts["FAIL"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
