#!/usr/bin/env python3
"""Test scripts/demo-local.py without starting a stack: usage errors, the credential screen, and that it never resets data."""

import importlib.util
import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

spec = importlib.util.spec_from_file_location("demo", Path(__file__).with_name("demo-local.py"))
demo = importlib.util.module_from_spec(spec)
spec.loader.exec_module(demo)


class DemoLocal(unittest.TestCase):
    def run_main(self, args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = demo.main(args)
        return code, out.getvalue()

    def test_missing_prerequisites_are_a_usage_error(self):
        with tempfile.TemporaryDirectory() as t:
            code, text = self.run_main(["--scan-bin", t + "/none", "--web-checkout", t + "/none", "--out", t + "/o"])
        self.assertEqual(code, 2)
        self.assertIn("missing", text)

    def test_credential_screen(self):
        self.assertTrue(demo.secrets_in('{"password": "hunter2hunter2"}'))
        self.assertTrue(demo.secrets_in("Authorization: Bearer abcdefghijklmnop12345"))
        self.assertTrue(demo.secrets_in("-----BEGIN PRIVATE KEY-----"))
        self.assertEqual(demo.secrets_in('{"engagement_id": "eng_14289e6b5ed4f832", "sha256": "' + "a" * 64 + '"}'), [])

    def test_ports_in_use_names_a_busy_port(self):
        import socket
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            sock.listen(1)
            port = sock.getsockname()[1]
            old = dict(demo.STACK_PORTS)
            demo.STACK_PORTS.clear()
            demo.STACK_PORTS["probe"] = port
            try:
                self.assertEqual(demo.ports_in_use(), [f"probe ({port})"])
            finally:
                demo.STACK_PORTS.clear()
                demo.STACK_PORTS.update(old)

    def test_free_block_is_bindable_and_avoids_a_taken_block(self):
        a = demo.free_block()
        self.assertIsNotNone(a)
        b = demo.free_block(taken=(a,))
        self.assertGreaterEqual(abs(a - b), demo.BLOCK)
        import socket
        for port in range(a, a + demo.BLOCK):
            with socket.socket() as sock:
                sock.bind(("127.0.0.1", port))

    def test_free_block_skips_a_block_with_a_busy_port(self):
        import socket
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            sock.listen(1)
            busy = sock.getsockname()[1]
            for _ in range(5):
                base = demo.free_block(low=max(1024, busy - 30), high=busy + 31 + demo.BLOCK)
                if base is not None:
                    self.assertFalse(base <= busy < base + demo.BLOCK)

    def test_planned_ports_prefer_the_homes_saved_ports(self):
        with tempfile.TemporaryDirectory() as t:
            home = Path(t)
            self.assertEqual(demo.planned_ports(home, None)["customer API"], 41901)
            self.assertEqual(demo.planned_ports(home, 50000)["PostgreSQL"], 50005)
            (home / "config").mkdir()
            (home / "config" / "ports.json").write_text('{"api": 43001, "postgres": 43005}')
            ports = demo.planned_ports(home, 50000)
            self.assertEqual((ports["customer API"], ports["PostgreSQL"]), (43001, 43005))

    def test_bad_instance_and_port_base_are_usage_errors(self):
        with tempfile.TemporaryDirectory() as t:
            base = ["--scan-bin", t, "--web-checkout", t, "--out", t + "/o"]
            for extra in (["--instance", "../x"], ["--instance", ""], ["--port-base", "80"], ["--port-base", "70000"]):
                code, _ = self.run_main(base + extra)
                self.assertEqual(code, 2, extra)

    def test_script_never_resets_or_deletes_data(self):
        text = Path(demo.__file__).read_text()
        for forbidden in ('"reset"', "rmtree", ".unlink(", "os.remove"):
            self.assertNotIn(forbidden, text)


if __name__ == "__main__":
    unittest.main()
