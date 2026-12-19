#!/usr/bin/env python3
"""Test scripts/local-notify-receiver.py: stores firing and resolved notices, refuses bad bodies, binds loopback only."""

import importlib.util
import json
import tempfile
import threading
import unittest
import urllib.error
import urllib.request
from pathlib import Path

spec = importlib.util.spec_from_file_location("r", Path(__file__).with_name("local-notify-receiver.py"))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


class Receiver(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.server = r.serve(Path(self.dir.name) / "mb.jsonl", 0)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"

    def post(self, body, path="/alert"):
        req = urllib.request.Request(self.base + path, data=body if isinstance(body, bytes) else json.dumps(body).encode(), method="POST",
                                     headers={"Content-Length": str(len(body if isinstance(body, bytes) else json.dumps(body).encode()))})
        try:
            with urllib.request.urlopen(req) as resp:
                return resp.status
        except urllib.error.HTTPError as e:
            return e.code

    def test_stores_firing_and_resolved(self):
        alert = lambda s: {"receiver": "local-notify", "alerts": [{"status": s, "labels": {"alertname": "X", "severity": "critical"}, "annotations": {"summary": "s"}}]}
        self.assertEqual(self.post(alert("firing")), 200)
        self.assertEqual(self.post(alert("resolved")), 200)
        with urllib.request.urlopen(self.base + "/messages") as resp:
            got = json.load(resp)["messages"]
        self.assertEqual([m["status"] for m in got], ["firing", "resolved"])

    def test_refuses_bad_bodies_and_paths(self):
        self.assertEqual(self.post(b"not json"), 400)
        self.assertEqual(self.post(b""), 413)
        self.assertEqual(self.post({"alerts": []}, "/other"), 404)

    def test_binds_loopback_only(self):
        self.assertEqual(self.server.server_address[0], "127.0.0.1")


if __name__ == "__main__":
    unittest.main()
