#!/usr/bin/env python3
"""A local notification receiver for development and drills. Standard library. Loopback only.

    python3 scripts/local-notify-receiver.py [--port 41990] --mailbox FILE

Alertmanager's webhook (POST /alert) is appended to the mailbox file as one JSON line per alert (status firing|resolved, name,
labels, summary, received time). GET /messages returns them; GET /health answers ok. It binds 127.0.0.1 only, accepts bodies up to
1 MiB, and stores nothing but what Alertmanager sent, which carries no credentials. It stands in for a mailbox during development:
it proves routing and delivery of firing and resolved notices, not that a real channel exists or that a person is reached.
"""

import argparse
import datetime
import json
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

LIMIT = 1 << 20
LOCK = threading.Lock()


def notices(payload):
    """One record per alert in an Alertmanager webhook payload."""
    now = datetime.datetime.now(datetime.timezone.utc).isoformat()
    for alert in payload.get("alerts", []):
        yield {"received": now, "status": alert.get("status"), "alertname": alert.get("labels", {}).get("alertname"),
               "severity": alert.get("labels", {}).get("severity"), "summary": alert.get("annotations", {}).get("summary"),
               "starts_at": alert.get("startsAt"), "ends_at": alert.get("endsAt"), "receiver": payload.get("receiver")}


def handler(mailbox):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def reply(self, code, body):
            data = json.dumps(body).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_POST(self):
            if self.path != "/alert":
                return self.reply(404, {"error": "not found"})
            size = int(self.headers.get("Content-Length") or 0)
            if size <= 0 or size > LIMIT:
                return self.reply(413, {"error": "body missing or over 1 MiB"})
            try:
                payload = json.loads(self.rfile.read(size))
                records = list(notices(payload))
            except (ValueError, AttributeError):
                return self.reply(400, {"error": "not an Alertmanager webhook"})
            with LOCK, open(mailbox, "a") as f:
                for r in records:
                    f.write(json.dumps(r) + "\n")
            self.reply(200, {"stored": len(records)})

        def do_GET(self):
            if self.path == "/health":
                return self.reply(200, {"status": "ok"})
            if self.path == "/messages":
                with LOCK:
                    lines = Path(mailbox).read_text().splitlines() if Path(mailbox).exists() else []
                return self.reply(200, {"messages": [json.loads(x) for x in lines]})
            self.reply(404, {"error": "not found"})

    return Handler


def serve(mailbox, port=41990):
    return ThreadingHTTPServer(("127.0.0.1", port), handler(mailbox))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", type=int, default=41990)
    ap.add_argument("--mailbox", type=Path, required=True)
    a = ap.parse_args(argv)
    server = serve(a.mailbox, a.port)
    print(f"local notification receiver on 127.0.0.1:{a.port}, mailbox {a.mailbox}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
