#!/usr/bin/env python3
"""RG-1 regression case for SC02: a scan with nothing to compare has no score.

Serves the pinned Anchor escrow to `tokenscope scan` from a local JSON-RPC stand-in.
Usage: rg1-scan-case.py <tokenscope binary> <directory with escrow.so and escrow-idl.json>
"""

import base64
import json
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

PROGRAM = "3o3jk7aj2aGCGsbChkgeNdHcBmeEmGA7BtpnTXdVSgtr"
LOADER = "BPFLoader2111111111111111111111111111111111"


def serve(elf):
    account = {"data": [base64.b64encode(elf).decode(), "base64"], "executable": True,
               "lamports": 1, "owner": LOADER, "rentEpoch": 0}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_POST(self):
            query = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            value = account if query["params"][0] == PROGRAM else None
            body = json.dumps({"jsonrpc": "2.0", "id": query["id"],
                               "result": {"context": {"slot": 1}, "value": value}}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def scan(binary, url, idl, scratch):
    path = scratch / "idl.json"
    path.write_text(json.dumps(idl))
    env = {f"TOKENSCOPE_RPC_{name}": url for name in ("MAINNET", "DEVNET", "TESTNET")}
    env["PATH"] = "/usr/bin:/bin"
    run = subprocess.run(
        [binary, "scan", PROGRAM, "--cluster", "devnet", "--format", "json", "--idl", str(path)],
        env=env, capture_output=True, text=True, timeout=300)
    auto = json.loads(run.stdout)["autoscan"]
    return (run.returncode, auto.get("score"),
            [(c["instruction"], c["outcome"]) for c in auto["checks"]],
            sorted((f["rule_id"], f["instruction"]) for f in auto["findings"]))


def main():
    binary, programs = str(Path(sys.argv[1]).resolve()), Path(sys.argv[2])
    idl = json.loads((programs / "escrow-idl.json").read_text())
    nothing = {key: value for key, value in idl.items() if key != "accounts"}
    nothing["instructions"] = [i for i in idl["instructions"] if i["name"] == "make_offer"]
    server = serve((programs / "escrow.so").read_bytes())
    url = f"http://127.0.0.1:{server.server_port}"
    with tempfile.TemporaryDirectory() as scratch:
        # Defect case: nothing can be compared, so there is no score and no `ok`.
        code, score, checks, findings = scan(binary, url, nothing, Path(scratch))
        assert (code, score, findings) == (0, None, []), (code, score, findings)
        assert checks == [("make_offer", "not-compared")] * 2, checks
        print("ok  nothing to compare: two not-compared checks, no score")
        # Positive control: the full IDL compares amounts and finds the fee defect.
        code, score, checks, findings = scan(binary, url, idl, Path(scratch))
        assert code == 1 and score == 55, (code, score)
        assert ("take_offer", "mismatch") in checks, checks
        assert ("T22-FEE-ACCOUNTING", "take_offer") in findings, findings
        print("ok  full IDL: take_offer mismatch, score 55")
    server.shutdown()


if __name__ == "__main__":
    main()
