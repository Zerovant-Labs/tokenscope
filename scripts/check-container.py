#!/usr/bin/env python3
"""Exercise the real Docker image without egress or installed test fixtures."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time


ROOT = Path(__file__).resolve().parents[1]


def docker(*args):
    return subprocess.check_output(["docker", *args])


def request(container, method, path, body=b"", extra_headers=""):
    wire = (f"{method} {path} HTTP/1.1\r\nHost: localhost\r\n"
            f"Content-Length: {len(body)}\r\n{extra_headers}\r\n").encode() + body
    # stdin avoids shell interpolation of request bodies and argument size limits.
    response = subprocess.check_output([
        "docker", "exec", "-i", container, "bash", "-c",
        'exec 3<>/dev/tcp/127.0.0.1/8080; cat >&3; cat <&3',
    ], input=wire, stderr=subprocess.DEVNULL, timeout=20)
    head, data = response.split(b"\r\n\r\n", 1)
    lines = head.decode().split("\r\n")
    status = int(lines[0].split()[1])
    headers = dict(line.split(": ", 1) for line in lines[1:])
    assert int(headers["Content-Length"]) == len(data)
    assert headers["X-Content-Type-Options"] == "nosniff"
    return status, headers, data


def check(image):
    version = docker("run", "--rm", "--network=none", image, "--version").decode().strip()
    assert version == "tokenscope 0.3.0-rc.2", version
    docker("run", "--rm", "--network=none", image, "--help")
    container = docker(
        "run", "--detach", "--network=none", "--read-only", "--tmpfs=/tmp",
        "--user=65532:65532", "--cap-drop=ALL", "--security-opt=no-new-privileges",
        image,
    ).decode().strip()
    try:
        for _ in range(40):
            try:
                status, _, data = request(container, "GET", "/health")
                assert status == 200
                break
            except (subprocess.CalledProcessError, ValueError, AssertionError):
                time.sleep(0.25)
        else:
            raise AssertionError("container never became healthy")
        assert json.loads(data) == {"ok": True, "service": "tokenscope", "version": "0.3.0-rc.2"}
        expected = (ROOT / "integration/web/web.html").read_bytes()
        for path in ("/", "/index.html"):
            status, headers, data = request(container, "GET", path)
            assert status == 200 and data == expected
            assert headers["Cache-Control"] == "no-cache"
        for method, path, body, expected_status in (
            ("OPTIONS", "/api/scan", b"", 204),
            ("GET", "/api/scan", b"", 400),
            ("POST", "/api/scan", b"{", 400),
            ("POST", "/api/sbf-run", b'{"config":{"target_id":"x","elf_path":"/etc/passwd"}}', 400),
            ("POST", "/health", b"", 405),
            ("GET", "/missing", b"", 404),
        ):
            status, _, data = request(container, method, path, body)
            assert status == expected_status, (method, path, status)
            if status >= 400:
                assert "error" in json.loads(data)
        status, _, data = request(container, "GET", "/api/scan?input=not-an-address")
        assert status == 200 and json.loads(data)["status"] == "invalid_input"
        license_data = docker("exec", container, "cat", "/usr/share/licenses/tokenscope/LICENSE")
        assert license_data == (ROOT / "LICENSE").read_bytes()
        assert docker("exec", container, "id", "-u").strip() == b"65532"
        print(json.dumps({
            "image_id": docker("image", "inspect", "--format={{.Id}}", image).decode().strip(),
            "version": version, "embedded_web_sha256": hashlib.sha256(expected).hexdigest(),
            "checks": "health, both HTML routes, API errors, CLI, license, non-root/read-only/no-egress",
        }, indent=2))
    finally:
        subprocess.run(["docker", "rm", "--force", container], check=True, stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--image", required=True)
    check(parser.parse_args().image)
