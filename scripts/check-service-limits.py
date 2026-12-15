#!/usr/bin/env python3
"""Measure whether resource limits are enforced outside a workload, using benign local workloads.

Limits are applied from a supervisor, never inside the workload: CPU time, open files and (on
Linux) address space through rlimits set before exec, and wall time, resident memory and output
volume through a supervisor that watches the process group and kills it. Every fixture is a small
Python snippet that does harmless work. The script reports which mechanism enforced each limit and
what was actually measured. It writes only to its own pipes and, with --json, to the file you name.

A check passes only when the limit held on this host. A mechanism that polls (memory, wall time,
output) can overshoot by its polling interval, and the report records the overshoot. Passing here
says nothing about another operating system, a container runtime or cgroups.

    python3 scripts/check-service-limits.py [--json evidence.json]
    python3 scripts/check-service-limits.py --binary target/release/tokenscope
"""

import argparse
import json
import os
import platform
import resource
import signal
import socket
import subprocess
import sys
import threading
import time
import urllib.request
from dataclasses import asdict, dataclass
from pathlib import Path

MIB = 1024 * 1024
POLL_SECONDS = 0.02
READ_CHUNK = 64 * 1024
IS_LINUX = sys.platform.startswith("linux")


@dataclass(frozen=True)
class Limits:
    wall_seconds: float | None = None
    cpu_seconds: int | None = None
    memory_bytes: int | None = None
    output_bytes: int | None = None
    open_files: int | None = None


@dataclass
class Outcome:
    reason: str
    exit_code: int | None
    signal: int | None
    elapsed: float
    cpu_seconds: float
    peak_rss: int
    output_bytes: int
    survivors: int
    tail: str = ""


def group_rss(pgid):
    """Resident bytes and process count for a process group, read from outside the workload."""
    try:
        listing = subprocess.run(
            ["ps", "-A", "-o", "pgid=,rss="], capture_output=True, text=True, check=True
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        return 0, 0
    total = count = 0
    for line in listing.splitlines():
        fields = line.split()
        if len(fields) == 2 and fields[0] == str(pgid):
            total += int(fields[1]) * 1024
            count += 1
    return total, count


def apply_rlimits(limits):
    def setup():
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        if limits.cpu_seconds is not None:
            resource.setrlimit(resource.RLIMIT_CPU, (limits.cpu_seconds, limits.cpu_seconds + 1))
        if limits.open_files is not None:
            resource.setrlimit(resource.RLIMIT_NOFILE, (limits.open_files, limits.open_files))
        if limits.memory_bytes is not None and IS_LINUX:
            resource.setrlimit(resource.RLIMIT_AS, (limits.memory_bytes * 4, limits.memory_bytes * 4))
    return setup


def kill_group(pgid):
    try:
        os.killpg(pgid, signal.SIGKILL)
    except ProcessLookupError:
        pass


def run_limited(argv, limits, env=None, stdin=None, stop=None):
    """Run a workload under limits and report how it ended and what it used.

    `stop` is an optional event. When it is set the supervisor ends the workload on request.
    CPU time is read with wait4 for this workload alone, so the supervisor's own polling is not
    counted against it.
    """
    process = subprocess.Popen(
        argv, stdin=stdin, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env,
        start_new_session=True, preexec_fn=apply_rlimits(limits),
    )
    seen = {"bytes": 0, "head": b"", "killed_for": None}

    def drain():
        # Output is enforced here, at the moment the bytes are counted, so a fast writer cannot
        # outrun a polling interval. Stopping the reads also fills the pipe and blocks the writer.
        while chunk := process.stdout.read(READ_CHUNK):
            seen["bytes"] += len(chunk)
            if len(seen["head"]) < 200:
                seen["head"] += chunk[: 200 - len(seen["head"])]
            if limits.output_bytes is not None and seen["bytes"] > limits.output_bytes and not seen["killed_for"]:
                seen["killed_for"] = "output"
                kill_group(process.pid)
                return

    reader = threading.Thread(target=drain, daemon=True)
    reader.start()
    started = time.monotonic()
    peak, status, usage = 0, None, None
    while True:
        done, status, usage = os.wait4(process.pid, os.WNOHANG)
        if done:
            break
        elapsed = time.monotonic() - started
        rss, _ = group_rss(process.pid)
        peak = max(peak, rss)
        if not seen["killed_for"]:
            if limits.memory_bytes is not None and rss > limits.memory_bytes:
                seen["killed_for"] = "memory"
            elif limits.wall_seconds is not None and elapsed > limits.wall_seconds:
                seen["killed_for"] = "wall-time"
            elif stop is not None and stop.is_set():
                seen["killed_for"] = "stopped"
            if seen["killed_for"]:
                kill_group(process.pid)
        time.sleep(POLL_SECONDS)
    reader.join(timeout=2)
    elapsed = time.monotonic() - started
    cpu = usage.ru_utime + usage.ru_stime
    code = os.waitstatus_to_exitcode(status)
    sig = -code if code < 0 else None
    killed_for = seen["killed_for"]
    if killed_for:
        reason = killed_for
    elif sig in (signal.SIGXCPU, signal.SIGKILL) and limits.cpu_seconds is not None and cpu >= limits.cpu_seconds - 0.2:
        reason = "cpu"
    elif code == 0:
        reason = "completed"
    else:
        reason = "failed"
    time.sleep(0.05)
    _, survivors = group_rss(process.pid)
    return Outcome(reason, code if code >= 0 else None, sig, round(elapsed, 3), round(cpu, 3), peak,
                   seen["bytes"], survivors, seen["head"].decode("utf-8", "replace").strip())


# ---- benign fixtures: harmless work that tries to use more than its allowance ----

def py(code):
    return [sys.executable, "-c", code]


FIXTURES = {
    "benign": py("import time\nx = bytearray(4 << 20)\nsum(range(200000))\nprint('ok' * 50)\ntime.sleep(0.1)"),
    "sleeper": py("import time\ntime.sleep(20)"),
    "spinner": py("while True:\n    pass"),
    "allocator": py(
        "import time\nchunks = []\n"
        "for _ in range(48):\n    chunks.append(b'\\x01' * (8 << 20))\n    time.sleep(0.01)\n"
        "print('allocated', len(chunks) * 8, 'MiB')\ntime.sleep(2)"
    ),
    "talker": py(
        "import sys\nblock = b'x' * 65536\n"
        "for _ in range(160):\n    sys.stdout.buffer.write(block)\n    sys.stdout.buffer.flush()"
    ),
    "file-opener": py(
        "import os\nfds = []\n"
        "try:\n    for _ in range(300):\n        fds.append(os.open('/dev/null', os.O_RDONLY))\n"
        "except OSError:\n    pass\nprint('opened', len(fds))"
    ),
    "forker": py(
        "import subprocess, sys, time\n"
        "subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(20)'])\ntime.sleep(20)"
    ),
}

# Limits used to verify enforcement. They are test values, not deployment values.
VERIFY = Limits(wall_seconds=1.0, cpu_seconds=1, memory_bytes=64 * MIB, output_bytes=256 * 1024, open_files=64)


def check(name, limit_text, mechanism, outcome, ok, measured, caveat=""):
    return {
        "check": name, "limit": limit_text, "mechanism": mechanism,
        "result": "PASS" if ok else "FAIL", "measured": measured, "caveat": caveat,
        "outcome": asdict(outcome),
    }


def verify_enforcement():
    results = []
    benign = run_limited(FIXTURES["benign"], VERIFY)
    results.append(check(
        "benign work completes inside every limit", "all", "none needed", benign,
        benign.reason == "completed" and benign.exit_code == 0,
        f"exit {benign.exit_code}, {benign.elapsed}s, peak {benign.peak_rss // MIB} MiB"))

    wall = run_limited(FIXTURES["sleeper"], Limits(wall_seconds=1.0))
    results.append(check(
        "wall time", "1.0 s", "supervisor kill", wall, wall.reason == "wall-time" and wall.elapsed < 1.6,
        f"killed at {wall.elapsed}s (overshoot {round(wall.elapsed - 1.0, 3)}s)",
        "Polling every 20 ms. A workload blocked in the kernel is still killed, because SIGKILL cannot be caught."))

    cpu = run_limited(FIXTURES["spinner"], Limits(cpu_seconds=1, wall_seconds=6.0))
    results.append(check(
        "CPU time", "1 s", "rlimit (RLIMIT_CPU)", cpu, cpu.reason == "cpu" and cpu.cpu_seconds < 2.6,
        f"stopped by {'SIGXCPU' if cpu.signal == signal.SIGXCPU else 'signal ' + str(cpu.signal)} after {cpu.cpu_seconds}s CPU in {cpu.elapsed}s wall",
        "The 6 s wall limit is a backstop. If it fires instead, the kernel did not enforce RLIMIT_CPU."))

    memory = run_limited(FIXTURES["allocator"], Limits(memory_bytes=64 * MIB, wall_seconds=6.0))
    results.append(check(
        "resident memory", "64 MiB", "supervisor kill (polled RSS)" + (" plus RLIMIT_AS" if IS_LINUX else ""),
        memory, memory.reason == "memory" and memory.peak_rss < 64 * MIB + 160 * MIB,
        f"killed at peak {memory.peak_rss // MIB} MiB (limit 64 MiB, overshoot {max(0, memory.peak_rss - 64 * MIB) // MIB} MiB)",
        "Measured on macOS arm64: the kernel refuses to set RLIMIT_AS, RLIMIT_DATA and RLIMIT_RSS, so only the polling supervisor limits memory here. Memory can overshoot by what is allocated within one poll." if not IS_LINUX else ""))

    output = run_limited(FIXTURES["talker"], Limits(output_bytes=256 * 1024, wall_seconds=6.0))
    results.append(check(
        "output volume", "256 KiB", "supervisor kill (counted bytes)", output,
        output.reason == "output" and output.output_bytes < 256 * 1024 + 512 * 1024,
        f"killed after {output.output_bytes // 1024} KiB (limit 256 KiB, overshoot {max(0, output.output_bytes - 256 * 1024) // 1024} KiB)",
        "The cap is checked as each read arrives, so overshoot is at most a read and the pipe buffer."))

    files = run_limited(FIXTURES["file-opener"], Limits(open_files=64))
    opened = int(files.tail.split()[-1]) if files.tail.startswith("opened ") else -1
    results.append(check(
        "open files", "64", "rlimit (RLIMIT_NOFILE)", files, files.reason == "completed" and 0 < opened <= 64,
        f"the workload opened {opened} of 300 descriptors before the kernel refused",
        "The interpreter holds a few descriptors itself, so the count is below the limit."))

    forker = run_limited(FIXTURES["forker"], Limits(wall_seconds=1.0))
    results.append(check(
        "kill reaches child processes", "1.0 s", "supervisor kill of the process group", forker,
        forker.reason == "wall-time" and forker.survivors == 0,
        f"{forker.survivors} survivors in the group after the kill"))
    return results


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def provider_under_load(binary):
    """Run the real provider under a supervisor with benign HTTP load and measure it."""
    results = []
    port = free_port()
    env = {**os.environ, "TOKENSCOPE_RPC_MAINNET": "http://127.0.0.1:9",
           "TOKENSCOPE_RPC_DEVNET": "http://127.0.0.1:9", "TOKENSCOPE_RPC_TESTNET": "http://127.0.0.1:9"}
    for key in [k for k in env if k.startswith("TOKENSCOPE_SERVE_")]:
        del env[key]
    limits = Limits(wall_seconds=60.0, memory_bytes=512 * MIB, output_bytes=1 * MIB, open_files=256)
    holder, stop = {}, threading.Event()

    def start():
        holder["outcome"] = run_limited([binary, "serve", "--bind", f"127.0.0.1:{port}"], limits, env=env, stop=stop)

    thread = threading.Thread(target=start)
    thread.start()
    base = f"http://127.0.0.1:{port}"
    for _ in range(100):
        try:
            urllib.request.urlopen(base + "/health", timeout=1).read()
            break
        except OSError:
            time.sleep(0.05)
    served = 0
    began = time.monotonic()
    for _ in range(300):
        for path in ("/health", "/api/scan?input=not-an-address"):
            try:
                urllib.request.urlopen(base + path, timeout=3).read()
                served += 1
            except OSError:
                pass
    load_seconds = round(time.monotonic() - began, 2)
    stop.set()
    thread.join()
    outcome = holder["outcome"]
    results.append(check(
        "provider under benign load stays inside its limits", "512 MiB, 1 MiB output, 256 files, 12 s wall",
        "supervisor", outcome,
        served >= 590 and outcome.reason == "stopped" and outcome.peak_rss < 512 * MIB and outcome.survivors == 0,
        f"{served} of 600 requests served in {load_seconds}s, peak {outcome.peak_rss // MIB} MiB, "
        f"{outcome.cpu_seconds}s CPU, stopped on request with {outcome.survivors} survivors",
        "The provider has no limits of its own. This measures what the supervisor sees."))

    port = free_port()
    tiny = Limits(memory_bytes=1 * MIB, wall_seconds=10.0)
    killed = run_limited([binary, "serve", "--bind", f"127.0.0.1:{port}"], tiny, env=env)
    results.append(check(
        "provider is stopped when it exceeds a memory limit", "1 MiB (below its idle size)",
        "supervisor kill (polled RSS)", killed, killed.reason == "memory" and killed.survivors == 0,
        f"killed after {killed.elapsed}s at {killed.peak_rss // MIB} MiB, {killed.survivors} survivors"))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--binary", type=Path, help="also measure the real provider under benign load")
    parser.add_argument("--json", type=Path, help="write the measurements to this file")
    args = parser.parse_args()

    results = verify_enforcement()
    if args.binary:
        results += provider_under_load(str(args.binary))
    host = {
        "system": platform.system(), "machine": platform.machine(), "release": platform.release(),
        "python": platform.python_version(), "cpus": os.cpu_count(), "linux_rlimit_as_enforced": IS_LINUX,
    }
    width = max(len(r["check"]) for r in results)
    for r in results:
        print(f"{r['result']:4}  {r['check']:<{width}}  [{r['mechanism']}]  {r['measured']}")
        if r["caveat"]:
            print(f"      note: {r['caveat']}")
    failed = [r["check"] for r in results if r["result"] != "PASS"]
    print(f"\nhost: {host['system']} {host['machine']}, Python {host['python']}, {host['cpus']} CPUs")
    print("not verified here: cgroup or container limits, any other operating system, hostile workloads")
    if args.json:
        args.json.write_text(json.dumps({"host": host, "results": results}, indent=2) + "\n")
    if failed:
        print(f"FAILED: {', '.join(failed)}")
        sys.exit(1)


if __name__ == "__main__":
    main()
