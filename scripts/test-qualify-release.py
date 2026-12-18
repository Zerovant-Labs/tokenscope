#!/usr/bin/env python3
"""Test scripts/qualify-release.py stage logic with synthetic inputs. Offline; no key, release or network."""

import importlib.util
import json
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
        self.assertEqual(qr.exit_code(s(qr.PASS, qr.EXCEPTED)), 4)
        self.assertEqual(qr.exit_code(s(qr.EXCEPTED, qr.MISSING)), 3)
        self.assertEqual(qr.exit_code(s(qr.EXCEPTED, qr.FAIL)), 1)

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

    def ctx(self, archives=("d" * 64,), snapshot=None):
        return {"revision": REV, "archives": list(archives), "lock": "e" * 64,
                "pins": {"framework": "f" * 40, "scan": "5" * 40, "web": "9" * 40},
                "snapshot": snapshot or {"sha256": "c" * 64, "framework_rev": "1" * 40, "scan_rev": "2" * 40}}

    def exception(self, requirement, **over):
        e = {"kind": "exception", "requirement": requirement, "revision": REV, "archive_sha256": ["d" * 64],
             "authorized_by": "owner", "reference": "2026-12-18 authorization"}
        e.update(over)
        return e

    def receipt(self, **over):
        r = {"product_revision": REV, "inputs_digest": "a" * 64, "passed": sorted(qr.REQUIRED_CHECKS), "cargo_lock_sha256": "e" * 64,
             "pins": {"framework": "f" * 40, "scan": "5" * 40, "web": "9" * 40}, "credentials_during_verification": "none (token revoked first)",
             "reused": False}
        r.update(over)
        return r

    def test_nothing_given_is_missing_not_pass(self):
        self.assertEqual(qr.stage_distribution_receipts(None, None, [], self.ctx())[0], qr.MISSING)

    def test_an_exception_given_as_a_receipt_is_never_a_pass(self):
        exc04 = self.write("c04.json", json.dumps(self.exception("C04")))
        good06 = self.write("c06.json", json.dumps(self.receipt()))
        status, detail = qr.stage_distribution_receipts(exc04, good06, [self.exception("C04")], self.ctx())
        self.assertEqual(status, qr.EXCEPTED)
        self.assertIn("not evidence", detail)
        self.assertIn("C06: receipt for", detail)

    def test_plain_text_and_empty_files_fail(self):
        note = self.write("c04", "C04 is waived")
        empty = self.write("c06", "")
        self.assertEqual(qr.stage_distribution_receipts(note, None, [], self.ctx())[0], qr.FAIL)
        self.assertEqual(qr.stage_distribution_receipts(None, empty, [], self.ctx())[0], qr.FAIL)

    def test_c06_is_bound_to_revision_lock_pins_and_checks(self):
        ok = self.write("ok.json", json.dumps(self.receipt()))
        self.assertEqual(qr.evaluate_c06(ok, self.ctx())[0], qr.PASS)
        for name, over in (("rev", {"product_revision": "b" * 40}), ("lock", {"cargo_lock_sha256": "0" * 64}),
                           ("pins", {"pins": {"framework": "0" * 40, "scan": "5" * 40, "web": "9" * 40}}),
                           ("checks", {"passed": ["fmt"]}), ("creds", {"credentials_during_verification": "token present"}),
                           ("reuse", {"reused": True})):
            path = self.write(name + ".json", json.dumps(self.receipt(**over)))
            self.assertEqual(qr.evaluate_c06(path, self.ctx())[0], qr.FAIL, name)

    def test_c04_needs_a_snapshot_that_contains_the_pins(self):
        rec = {"kind": "C04", "revision": REV, "snapshot_sha256": "c" * 64, "run_url": "https://github.com/x/y/actions/runs/1", "conclusion": "success"}
        path = self.write("c04.json", json.dumps(rec))
        status, detail = qr.evaluate_c04(path, self.ctx())
        self.assertEqual(status, qr.FAIL)
        self.assertIn("does not contain this tree's Framework and Scan", detail)
        covering = self.ctx(snapshot={"sha256": "c" * 64, "framework_rev": "f" * 40, "scan_rev": "5" * 40})
        self.assertEqual(qr.evaluate_c04(path, covering)[0], qr.PASS)

    def test_exceptions_bind_to_revision_and_every_archive(self):
        ctx = self.ctx(archives=("d" * 64, "9" * 64))
        self.assertEqual(qr.check_exception("C04", [self.exception("C04")], ctx)[0], qr.FAIL)  # one archive not listed
        both = self.exception("C04", archive_sha256=["d" * 64, "9" * 64])
        self.assertEqual(qr.check_exception("C04", [both], ctx)[0], qr.EXCEPTED)
        self.assertEqual(qr.check_exception("C04", [self.exception("C04", revision="b" * 40)], self.ctx())[0], qr.FAIL)
        self.assertEqual(qr.check_exception("C04", [self.exception("C04", authorized_by="")], self.ctx())[0], qr.FAIL)
        self.assertEqual(qr.check_exception("C04", [self.exception("C04")], self.ctx(archives=()))[0], qr.FAIL)
        self.assertIsNone(qr.check_exception("C04", [self.exception("R19")], self.ctx()))
        self.assertEqual(qr.check_exception("R15", [self.exception("R15")], self.ctx())[0], qr.FAIL)  # signing cannot be excepted

    def test_clean_machine_exceptions_need_both_requirements(self):
        ctx = self.ctx()
        both = [self.exception("R19"), self.exception("V11")]
        self.assertEqual(qr.stage_clean_machine([], REV, both, ctx)[0], qr.EXCEPTED)
        self.assertEqual(qr.stage_clean_machine([], REV, both[:1], ctx)[0], qr.MISSING)
        self.assertEqual(qr.stage_clean_machine([], REV, [], ctx)[0], qr.MISSING)
        bad = [self.exception("R19", revision="b" * 40), self.exception("V11")]
        self.assertEqual(qr.stage_clean_machine([], REV, bad, ctx)[0], qr.FAIL)

if __name__ == "__main__":
    unittest.main()
