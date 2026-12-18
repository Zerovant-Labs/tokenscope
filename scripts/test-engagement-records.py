#!/usr/bin/env python3
"""Test scripts/check-engagement-records.py on synthetic records."""
import copy
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("rec", Path(__file__).with_name("check-engagement-records.py"))
rec = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rec)


def ok(kind, r): assert rec.KINDS[kind](r) == [], (kind, rec.KINDS[kind](r))
def bad(kind, r, text):
    problems = rec.KINDS[kind](r)
    assert any(text in p for p in problems), (kind, text, problems)


def variant(which, /, **changes):
    r = copy.deepcopy(rec.EXAMPLES[which])
    for key, value in changes.items():
        if "." in key:
            a, b = key.split(".")
            r[a][b] = value
        elif value is ...:
            del r[key]
        else:
            r[key] = value
    return r


for kind in rec.KINDS:
    ok(kind, rec.EXAMPLES[kind])
    bad(kind, variant(kind, real_customer=True), "professional review")
    r = variant(kind, real_customer=True, professional_review_ref="REVIEW-1")
    assert not any("professional review" in p for p in rec.KINDS[kind](r)), kind

# intake: the approved policy
bad("intake", variant("intake", customer_owned=False), "customer-owned")
bad("intake", variant("intake", written_authorization=False), "written authorization")
bad("intake", variant("intake", execution="remote"), "local")
bad("intake", variant("intake", live_transactions=True), "live_transactions")
bad("intake", variant("intake", rpc="write"), "rpc must be")
bad("intake", variant("intake", rpc="read-only"), "rpc_permitted_by")
ok("intake", variant("intake", rpc="read-only", rpc_permitted_by="SCOPE-SYN-0001"))
bad("intake", variant("intake", **{"data_handling.retention_days_after_closure": 90}), "retention over 30")
ok("intake", variant("intake", **{"data_handling.retention_days_after_closure": 90, "data_handling.retention_override_ref": "TERMS-1"}))
bad("intake", variant("intake", **{"data_handling.encrypted_at_rest": False}), "encrypted")
bad("intake", variant("intake", **{"data_handling.tenant_isolated": False}), "tenant")
bad("intake", variant("intake", secrets_supplied="a seed phrase"), "secrets_supplied")
bad("intake", variant("intake", reviewer_role="assessor"), "reviewer must not be the assessor")
bad("intake", variant("intake", engagement_reference="Acme Corp"), "opaque")
bad("intake", variant("intake", **{"target.elf_sha256": "abc"}), "elf_sha256")
bad("intake", variant("intake", properties=[{"id": "X"}]), "defined check")
bad("intake", variant("intake", companions=[{"name": "x"}]), "in or out of scope")

# receipt: approval, integrity and delivery
bad("receipt", variant("receipt", manifest_sha256="short"), "manifest_sha256")
bad("receipt", variant("receipt", reviewer_role="assessor"), "approving reviewer")
bad("receipt", variant("receipt", disposition="maybe"), "disposition")
bad("receipt", variant("receipt", claims_certification=True), "certification")
delivered = dict(disposition="approved", delivered=True, human_approval=True, method="encrypted", recipient_role="customer security lead",
                 date="2026-12-28", retention_deletion_date="2027-01-27", second_channel_digest=True)
ok("receipt", variant("receipt", **delivered))
bad("receipt", variant("receipt", **{**delivered, "disposition": "returned"}), "only an approved report")
bad("receipt", variant("receipt", **{**delivered, "method": "public link"}), "method must be")
bad("receipt", variant("receipt", **{**delivered, "human_approval": False}), "human approval")
bad("receipt", variant("receipt", **{**delivered, "second_channel_digest": False}), "second channel")
retest = dict(kind="retest", human_retest_approval=True, original_manifest_sha256="3" * 64, fix_revision="4" * 40, artifact_sha256="5" * 64)
ok("receipt", variant("receipt", **retest))
bad("receipt", variant("receipt", **{**retest, "human_retest_approval": False}), "retest needs human approval")
bad("receipt", variant("receipt", **{**retest, "original_manifest_sha256": "x"}), "original")

# review: human-led, evidence-bearing
bad("review", variant("review", led_by="tool"), "led by a person")
bad("review", variant("review", authorization="third party"), "owned or customer-authorized")
bad("review", variant("review", author_role="reviewer"), "independence_limitation")
ok("review", variant("review", author_role="reviewer", independence_limitation="single maintainer"))
bad("review", variant("review", commit="main"), "40-character")
bad("review", variant("review", findings=[{"area": "style", "file": "a", "line": 1, "evidence": "x", "disposition": "y"}]), "area")
bad("review", variant("review", findings=[{"area": "tests", "file": "a", "evidence": "x", "disposition": "y"}]), "file and line")
bad("review", variant("review", findings=[{"area": "tests", "file": "a", "line": 1, "evidence": "x", "disposition": "y", "tool_output_only": True}]), "tool output")
bad("review", variant("review", limits=[]), "limits")
# notice: advisory, human-approved, private, no promises, no secrets
bad("notice", variant("notice", approved_by_person=False), "person approves")
bad("notice", variant("notice", channel="public post"), "private channel")
bad("notice", variant("notice", advisory=False), "advises")
bad("notice", variant("notice", automatic_retest=True), "automatic_retest")
bad("notice", variant("notice", trigger="whim"), "trigger")
bad("notice", variant("notice", what_happened="token: abcdefghijklmnop leaked"), "secret")
bad("notice", variant("notice", customer_may_consider="We will respond within 4 hours"), "promise")
bad("notice", variant("notice", customer_may_consider="Your program is safe now"), "promise")
bad("notice", variant("notice", next_update="2026-12-30"), "next update")
ok("notice", variant("notice", next_update="2026-12-30", next_update_can_be_kept=True))
bad("notice", variant("notice", contained=...), "contained")
# support: private channel, owner, person-approved reply, routing, retention, no promises or secrets
bad("support", variant("support", channel="public issue"), "private channel")
bad("support", variant("support", reply_approved_by_person=False), "approves the reply")
bad("support", variant("support", classification="security-report"), "SECURITY.md")
ok("support", variant("support", classification="security-report", routed_to="SECURITY.md"))
bad("support", variant("support", classification="suspected-incident"), "incident response")
bad("support", variant("support", classification="correction-request"), "new version")
bad("support", variant("support", retention_days=90), "retention_days")
bad("support", variant("support", reply_summary="We will reply within 2 days"), "promise")
bad("support", variant("support", summary="password: hunter2hunter2"), "secret")
bad("support", variant("support", owner_role=...), "owner_role")
print("engagement record tests passed")
