#!/usr/bin/env python3
"""Test scripts/engagement-lifecycle.py: the clean lifecycle passes and each broken cross-stage link is refused. Synthetic."""

import copy
import importlib.util
import json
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


FIX = Path(__file__).with_name("fixtures") / "pilot-lifecycle"


class FromWalkthrough(unittest.TestCase):
    """The lifecycle built from a recorded Web walkthrough and Scan's two reports (synthetic fixtures from Scan a2e23c0 and Web a931fd9)."""

    def build(self, web=None, r1=None, r2=None):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        web = web or json.loads((FIX / "web-walkthrough.json").read_text())
        return lc.build_from_walkthrough(t.name, web, r1 or FIX / "pilot-report-1.json", r2 or FIX / "pilot-report-2.json")

    def problems(self, world):
        return lc.stage_problems(world) + lc.consistency(world)

    def test_recorded_walkthrough_is_consistent_and_carries_its_identifiers(self):
        w = self.build()
        self.assertEqual(self.problems(w), [])
        web = w["walkthrough"]["web"]
        r = w["records"]
        self.assertEqual(r["intake"]["engagement_reference"], "ENG-" + web["engagement_id"][4:].upper())
        self.assertEqual(r["retest"]["finding_id"], web["finding_keys"][0])
        self.assertEqual(r["intake"]["target"]["elf_sha256"], web["program_digests"]["first"])
        self.assertEqual(r["report_v2"]["artifact_sha256"], web["program_digests"]["second"])

    def refused(self, mutate, text):
        web = json.loads((FIX / "web-walkthrough.json").read_text())
        mutate(web)
        found = self.problems(self.build(web))
        self.assertTrue(any(text in p for p in found), (text, found))

    def test_changed_evidence_digest_is_refused(self):
        self.refused(lambda w: w["evidence"][0].update(sha256="0" * 64), "not the digest of the report given")

    def test_unrelated_program_digest_is_refused(self):
        self.refused(lambda w: w["evidence"][1].update(observed_program_sha256="1" * 64), "differs from the one in Scan's report")

    def test_other_finding_key_is_refused(self):
        def swap(w):
            w["finding_keys"] = ["f" * 16]
        self.refused(swap, "finding keys")

    def test_missing_remediation_id_is_refused(self):
        self.refused(lambda w: w["remediation_ids"].clear(), "review, remediation or retest id")

    def test_unclosed_finding_is_refused(self):
        self.refused(lambda w: w["findings"][0].update(final_status="open"), "not closed")

    def signed(self, web):
        ids = web["pilot_report_ids"]
        web["authenticity"] = [{"pilot_report_id": i, "status": "authenticated", "key_id": "k1", "signer": "synthetic", "signed_at": 1, "current": "authenticated"} for i in ids]
        web["signer_set_id"] = "sgs_1"
        web["monitoring"] = {"subscription_id": "mon_1", "deliveries": [
            {"delivery_id": "s:1", "content_sha256": "a" * 64, "status": "accepted"}, {"delivery_id": "s:2", "content_sha256": "b" * 64, "status": "accepted"}],
            "last_sequence": 2, "retest_request_states": ["approved_not_run"]}

    def test_signed_and_monitored_run_is_consistent(self):
        web = json.loads((FIX / "web-walkthrough.json").read_text())
        self.signed(web)
        self.assertEqual(self.problems(self.build(web)), [])

    def test_origin_and_monitoring_faults_are_refused(self):
        cases = [(lambda w: w["authenticity"][0].update(status="rejected"), "rejected"),
                 (lambda w: w["authenticity"][1].update(status="unauthenticated"), "not authenticated"),
                 (lambda w: w["authenticity"].reverse(), "authenticity records do not name"),
                 (lambda w: w["authenticity"][0].update(key_id=None), "without a key"),
                 (lambda w: w["monitoring"].update(last_sequence=1), "last sequence"),
                 (lambda w: w["monitoring"]["retest_request_states"].append("approved"), "nothing here runs a retest"),
                 (lambda w: w["monitoring"]["deliveries"][0].update(content_sha256="x"), "no content digest")]
        for mutate, text in cases:
            web = json.loads((FIX / "web-walkthrough.json").read_text())
            self.signed(web)
            mutate(web)
            found = self.problems(self.build(web))
            self.assertTrue(any(text in x for x in found), (text, found))

    def test_same_report_twice_shows_no_remediation(self):
        found = self.problems(self.build(r2=FIX / "pilot-report-1.json"))
        self.assertTrue(found)


if __name__ == "__main__":
    unittest.main()
