#!/usr/bin/env python3
"""Test scripts/qualify-release.py stage logic with synthetic inputs. Offline; no key, release or network."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("qr", Path(__file__).with_name("qualify-release.py"))
qr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qr)
REV = "a" * 40


class Qualify(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.dir = Path(t.name)

    def write(self, name, text):
        p = self.dir / name
        p.write_text(text)
        return p

    def test_exit_codes(self):
        s = lambda *states: [{"status": x} for x in states]
        self.assertEqual(qr.exit_code(s(qr.PASS)), 0)
        self.assertEqual(qr.exit_code(s(qr.PASS, qr.MISSING)), 3)
        self.assertEqual(qr.exit_code(s(qr.NOT_RUN)), 3)
        self.assertEqual(qr.exit_code(s(qr.MISSING, qr.FAIL)), 1)

    def test_empty_signers_is_missing_not_pass(self):
        self.assertEqual(qr.stage_signing_readiness(None, REV)[0] if not qr.signers() else qr.MISSING, qr.MISSING)

    def test_release_files_not_run_without_dir(self):
        self.assertEqual(qr.stage_release_files(None, REV)[0], qr.NOT_RUN)

    def test_checksum_sidecar_mismatch_fails(self):
        (self.dir / "x.tar.gz").write_bytes(b"data")
        (self.dir / "x.tar.gz.sha256").write_text("0" * 64 + "  x.tar.gz\n")
        status, detail = qr.stage_release_files(self.dir, REV)
        self.assertEqual(status, qr.FAIL)
        self.assertIn("checksum differs", detail)

    def test_receipts(self):
        self.assertEqual(qr.stage_clean_machine([], REV)[0], qr.MISSING)
        draft = self.write("d.md", "# UNATTRIBUTED DRAFT\nindependent-human linux " + REV)
        self.assertEqual(qr.stage_clean_machine([draft], REV)[0], qr.FAIL)
        linux = self.write("l.md", f"independent-human Linux {REV}")
        self.assertEqual(qr.stage_clean_machine([linux], REV)[0], qr.MISSING)  # one OS is not enough
        mac = self.write("m.md", f"independent-human macOS {REV}")
        self.assertEqual(qr.stage_clean_machine([linux, mac], REV)[0], qr.PASS)
        other = self.write("o.md", "independent-human macOS " + "b" * 40)
        self.assertEqual(qr.stage_clean_machine([linux, other], REV)[0], qr.FAIL)

    def test_distribution_receipts(self):
        self.assertEqual(qr.stage_distribution_receipts(None, None)[0], qr.MISSING)
        empty = self.write("c04", "")
        full = self.write("c06", "receipt")
        self.assertEqual(qr.stage_distribution_receipts(empty, full)[0], qr.FAIL)
        self.assertEqual(qr.stage_distribution_receipts(full, full)[0], qr.PASS)


if __name__ == "__main__":
    unittest.main()
