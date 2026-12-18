#!/usr/bin/env python3
"""Test scripts/engagement-lifecycle.py: the clean lifecycle passes and each broken cross-stage link is refused. Synthetic."""

import copy
import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("lc", Path(__file__).with_name("engagement-lifecycle.py"))
lc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lc)


class Lifecycle(unittest.TestCase):
    def world(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        return lc.build(t.name)

    def refused(self, mutate, text):
        w = self.world()
        mutate(w["records"])
        found = lc.stage_problems(w) + lc.consistency(w)
        self.assertTrue(any(text in p for p in found), (text, found))

    def test_clean_lifecycle(self):
        w = self.world()
        self.assertEqual(lc.stage_problems(w) + lc.consistency(w), [])

    def test_broken_links(self):
        self.refused(lambda r: r["retest"].update(engagement_reference="ENG-SYN-OTHER"), "different engagements")
        self.refused(lambda r: r["review"].update(commit="3" * 40), "different revision")
        self.refused(lambda r: r["retest"].update(finding_id="F-NOPE"), "did not record")
        self.refused(lambda r: r["report_v1"].update(manifest_sha256="9" * 64), "first evidence manifest digest")
        self.refused(lambda r: r["retest"].update(after_evidence_manifest_sha256="9" * 64), "second evidence manifest digest")
        self.refused(lambda r: r["intake"]["target"].update(elf_sha256="8" * 64), "program digest recorded at intake")
        self.refused(lambda r: r["report_v2"].update(original_manifest_sha256="7" * 64), "does not follow report v1")
        self.refused(lambda r: r["withdrawal"].update(superseded_by_version=3), "not report v2")
        self.refused(lambda r: r["withdrawal"].update(manifest_sha256="6" * 64), "withdrawal does not name")
        self.refused(lambda r: r["report_v2"].update(reviewer_role="other"), "roles change")
        self.refused(lambda r: r["report_v1"].update(date="2026-12-01"), "out of order")
        self.refused(lambda r: r["report_v2"].update(retention_deletion_date="2027-06-01"), "days after closure")
        self.refused(lambda r: r["report_v1"].update(real_customer=True), "real customer")

    def test_stage_validators_still_apply(self):
        self.refused(lambda r: r["withdrawal"].update(recipients_notified=False), "recipients are told")
        self.refused(lambda r: r["report_v1"].update(method="public link"), "method must be")
        self.refused(lambda r: r["retest"].update(retest_revision=lc.ORIGINAL_REV), "same as the original")

    def test_tampered_evidence_is_refused(self):
        w = self.world()
        (w["dirs"]["after"] / "run-results.json").write_text("{}")
        self.assertTrue(any("changed" in p for p in lc.consistency(w)))

    def test_identical_evidence_shows_no_remediation(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        w = lc.build(t.name)
        w["dirs"]["after"] = w["dirs"]["before"]
        self.assertTrue(any("identical" in p or "retest revision" in p for p in lc.consistency(w)))


if __name__ == "__main__":
    unittest.main()
