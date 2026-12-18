#!/usr/bin/env python3
"""Validate engagement records against the approved O23 operating policy. Synthetic data only here.

Seven record kinds, each a JSON file:

  intake    O02  an engagement intake record   (docs/security/engagement-intake.md)
  receipt   O05  a report approval and delivery receipt   (docs/security/report-approval.md)
  review    S09  a human-led source review record   (docs/security/source-review.md)
  support   O25  a private support request record   (docs/operations/customer-support.md)
  notice    S17  a customer incident or advisory notice   (docs/operations/customer-playbooks.md)
  change    S17  a person's judgement of a monitoring change   (docs/operations/customer-playbooks.md)
  withdrawal O05  a report withdrawal or supersession   (docs/security/report-approval.md)
  retest    S16  a remediation and evidence-based retest record   (docs/security/remediation-retest.md)
  mailbox   O25  the private support mailbox configuration   (docs/operations/support-mailbox.md)

    python3 scripts/check-engagement-records.py KIND FILE.json     exit 0 valid, 1 invalid
    python3 scripts/check-engagement-records.py --example KIND     print a synthetic example

The policy it encodes (owner decision, 2026-12-18, pending qualified legal and privacy review):
written authorization and approved targets only; customer-owned programs for initial engagements; local
execution and explicitly permitted read-only RPC; no live transactions; encrypted evidence and tenant
isolation; at most 30 days of retention after closure unless a reviewed override is cited; no secrets;
no certification or guarantee; human approval for reports and retests; and no real customer record
before a professional review is recorded. A validator never approves anything: it refuses records that
break the policy, and a person decides.
"""

import json
import re
import sys

HEX64 = re.compile(r"^[0-9a-f]{64}$")
HEX40 = re.compile(r"^[0-9a-f]{40}$")
REF = re.compile(r"^ENG-[A-Z0-9-]{3,40}$")
DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
DISPOSITIONS = {"approved", "approved with conditions", "returned", "rejected"}
AREAS = {"architecture", "account validation", "arithmetic", "upgrade and administration", "dependencies", "tests"}
MAX_RETENTION_DAYS = 30


def need(rec, key, problems, kind=None):
    value = rec.get(key)
    if value in (None, "", [], {}):
        problems.append(f"missing {key}")
        return None
    if kind and not isinstance(value, kind):
        problems.append(f"{key} must be {kind.__name__}")
        return None
    return value


def activation(rec, problems):
    """No real customer record before a professional review is recorded."""
    if rec.get("real_customer") is True and not rec.get("professional_review_ref"):
        problems.append("real_customer without professional_review_ref: no real customer onboarding before professional review")


def intake(rec):
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    authority = need(rec, "authority", p, dict) or {}
    for key in ("role", "basis"):
        need(authority, key, p)
    if rec.get("written_authorization") is not True:
        p.append("written authorization is required")
    if rec.get("customer_owned") is not True:
        p.append("initial engagements cover customer-owned programs only")
    target = need(rec, "target", p, dict) or {}
    if not (target.get("program_id") or target.get("binary")):
        p.append("target needs a program_id or a supplied binary")
    if not HEX40.match(str(target.get("source_revision", ""))) and not target.get("source_revision_note"):
        p.append("target.source_revision must be a 40-character commit, or give source_revision_note")
    if not HEX64.match(str(target.get("elf_sha256", ""))):
        p.append("target.elf_sha256 must be a SHA-256")
    for item in need(rec, "companions", p, list) or []:
        if "in_scope" not in item:
            p.append("each companion is marked in or out of scope")
    for item in need(rec, "extensions", p, list) or []:
        if "supported" not in item and not item.get("unassessed"):
            p.append("each extension is supported or listed as unassessed")
    for item in need(rec, "properties", p, list) or []:
        if item.get("kind") not in ("check", "manual"):
            p.append("each property maps to a defined check or is listed as manual")
    window = need(rec, "window", p, dict) or {}
    if not (DATE.match(str(window.get("start", ""))) and DATE.match(str(window.get("end", "")))):
        p.append("window.start and window.end need YYYY-MM-DD dates")
    need(rec, "contacts", p, list)
    if rec.get("execution") != "local":
        p.append("execution must be local")
    if rec.get("live_transactions") is not False:
        p.append("live_transactions must be false")
    if rec.get("rpc") not in ("none", "read-only"):
        p.append("rpc must be none or read-only")
    if rec.get("rpc") == "read-only" and not rec.get("rpc_permitted_by"):
        p.append("read-only RPC needs rpc_permitted_by (the scope record that lists it)")
    data = need(rec, "data_handling", p, dict) or {}
    if data.get("encrypted_at_rest") is not True:
        p.append("evidence must be encrypted at rest")
    if data.get("tenant_isolated") is not True:
        p.append("evidence must be tenant isolated")
    days = data.get("retention_days_after_closure")
    if not isinstance(days, int) or days < 0:
        p.append("retention_days_after_closure must be a number of days")
    elif days > MAX_RETENTION_DAYS and not data.get("retention_override_ref"):
        p.append(f"retention over {MAX_RETENTION_DAYS} days needs retention_override_ref from the reviewed terms")
    if rec.get("secrets_supplied") != "none":
        p.append("secrets_supplied must be none; any key or credential stops intake")
    if rec.get("assessor_role") and rec.get("assessor_role") == rec.get("reviewer_role"):
        p.append("the reviewer must not be the assessor")
    need(rec, "assessor_role", p)
    need(rec, "reviewer_role", p)
    activation(rec, p)
    return p


def receipt(rec):
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    if not isinstance(rec.get("report_version"), int) or rec["report_version"] < 1:
        p.append("report_version must be a positive integer")
    if not HEX64.match(str(rec.get("manifest_sha256", ""))):
        p.append("manifest_sha256 must be a SHA-256")
    if rec.get("disposition") not in DISPOSITIONS:
        p.append("disposition must be one of: " + ", ".join(sorted(DISPOSITIONS)))
    if rec.get("assessor_role") and rec.get("assessor_role") == rec.get("reviewer_role"):
        p.append("the approving reviewer must not be the assessor")
    need(rec, "reviewer_role", p)
    if rec.get("claims_certification") or rec.get("claims_guarantee"):
        p.append("a report must not claim certification or a guarantee")
    if rec.get("kind") == "retest":
        if rec.get("human_retest_approval") is not True:
            p.append("a retest needs human approval")
        if not HEX64.match(str(rec.get("original_manifest_sha256", ""))):
            p.append("a retest names the original manifest_sha256")
        for key in ("fix_revision", "artifact_sha256"):
            need(rec, key, p)
    if rec.get("delivered") is True:
        if rec.get("disposition") not in ("approved", "approved with conditions"):
            p.append("only an approved report is delivered")
        if rec.get("human_approval") is not True:
            p.append("delivery needs human approval")
        if rec.get("method") not in ("encrypted", "access-controlled"):
            p.append("method must be encrypted or access-controlled: no public link, repository, CI artifact or plain attachment")
        for key in ("recipient_role", "date", "retention_deletion_date"):
            need(rec, key, p)
        if rec.get("second_channel_digest") is not True:
            p.append("the manifest digest and public key go by a second channel")
    activation(rec, p)
    return p


def review(rec):
    p = []
    need(rec, "scope_record_ref", p)
    need(rec, "repository", p)
    if not HEX40.match(str(rec.get("commit", ""))):
        p.append("commit must be a 40-character revision")
    if rec.get("authorization") not in ("owned", "customer-authorized"):
        p.append("only owned or customer-authorized source is reviewed")
    need(rec, "directories", p, list)
    if not HEX64.match(str(rec.get("lockfile_sha256", ""))):
        p.append("lockfile_sha256 must be a SHA-256")
    if rec.get("led_by") != "person":
        p.append("a source review is led by a person")
    need(rec, "reviewer_role", p)
    if rec.get("reviewer_role") and rec.get("reviewer_role") == rec.get("author_role") and not rec.get("independence_limitation"):
        p.append("the reviewer is the author: record independence_limitation")
    for f in need(rec, "findings", p, list) or []:
        if f.get("area") not in AREAS:
            p.append("each finding names an area: " + ", ".join(sorted(AREAS)))
        if not f.get("file") or not isinstance(f.get("line"), int):
            p.append("each finding cites a file and line")
        if not f.get("evidence") or not f.get("disposition"):
            p.append("each finding has evidence and a disposition")
        if f.get("tool_output_only") is True:
            p.append("tool output is input to the reviewer, never the finding itself")
    need(rec, "limits", p, list)
    activation(rec, p)
    return p


TRIGGERS = {"report-integrity", "evidence-exposure", "artifact-tampering", "program-change", "finding-disclosure", "other-reviewed"}
SECRET = re.compile(r"(?i)(bearer\s+[A-Za-z0-9._~+/=-]{12,}|(token|secret|api[_-]?key|password)\s*[:=]\s*\S{8,}|BEGIN [A-Z ]*PRIVATE KEY)")
PROMISE = re.compile(r"(?i)(within \d+\s*(minutes?|hours?|days?)|guarantee|certif|is safe|are safe|fully secure|no vulnerabilit)")


def notice(rec):
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    if rec.get("trigger") not in TRIGGERS:
        p.append("trigger must be one of: " + ", ".join(sorted(TRIGGERS)))
    if rec.get("approved_by_person") is not True:
        p.append("a person approves every customer notice")
    if rec.get("channel") not in ("private-agreed",):
        p.append("channel must be the agreed private channel")
    if rec.get("advisory") is not True:
        p.append("a notice advises; it must not take an action for the customer")
    if rec.get("automatic_retest") is not False:
        p.append("automatic_retest must be false: a retest needs written authorization and human approval")
    need(rec, "sent_by_role", p)
    need(rec, "recipient_role", p)
    for key in ("what_happened", "affected", "contained", "customer_may_consider"):
        need(rec, key, p)
    text = " ".join(str(rec.get(k, "")) for k in ("what_happened", "affected", "contained", "customer_may_consider", "next_update"))
    if SECRET.search(text):
        p.append("the notice appears to contain a secret; remove it")
    if PROMISE.search(text):
        p.append("no response-time, service-level, certification or safety promise")
    if rec.get("next_update") and rec.get("next_update_can_be_kept") is not True:
        p.append("give a next update time only if it can be kept")
    activation(rec, p)
    return p


CLASSES = {"report-question", "correction-request", "access-or-evidence-request", "suspected-incident", "security-report", "complaint"}


def support(rec):
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    if rec.get("classification") not in CLASSES:
        p.append("classification must be one of: " + ", ".join(sorted(CLASSES)))
    if rec.get("channel") != "private-agreed":
        p.append("support is only on the agreed private channel; with none, record that support is unavailable")
    need(rec, "owner_role", p)
    need(rec, "summary", p)
    need(rec, "reply_summary", p)
    if rec.get("reply_approved_by_person") is not True:
        p.append("a person approves the reply")
    if rec.get("classification") == "security-report" and rec.get("routed_to") != "SECURITY.md":
        p.append("a security report is routed to SECURITY.md, not handled as support")
    if rec.get("classification") == "suspected-incident" and rec.get("routed_to") != "incident-response":
        p.append("a suspected incident is routed to incident response")
    if rec.get("classification") == "correction-request" and rec.get("corrected_report_approved_by_person") is not True:
        p.append("a corrected report is a new version a person approves")
    if rec.get("retention_days") is None or not isinstance(rec.get("retention_days"), int) or rec["retention_days"] > 30 and not rec.get("retention_override_ref"):
        p.append("retention_days is at most 30 unless retention_override_ref names a recorded reason")
    text = " ".join(str(rec.get(k, "")) for k in ("summary", "reply_summary"))
    if SECRET.search(text):
        p.append("the record appears to contain a secret; remove it")
    if PROMISE.search(text):
        p.append("no response-time, service-level, certification or safety promise")
    activation(rec, p)
    return p


SIGNALS = {"binary-digest-changed", "upgrade-authority-changed", "config-digest-changed", "report-stale", "not-compared", "event-sequence-gap"}
JUDGEMENTS = {"no-action", "ask-customer", "recommend-retest"}


def change(rec):
    """S17 governance step 3: a reviewer other than the assessor judges each monitoring change, for the customer's advice."""
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    if rec.get("signal") not in SIGNALS:
        p.append("signal must be one of: " + ", ".join(sorted(SIGNALS)))
    if rec.get("judgement") not in JUDGEMENTS:
        p.append("judgement must be one of: " + ", ".join(sorted(JUDGEMENTS)))
    need(rec, "reason", p)
    assessor, reviewer = need(rec, "assessor_role", p), need(rec, "reviewer_role", p)
    if assessor and reviewer and assessor == reviewer:
        p.append("the reviewer is not the assessor")
    if rec.get("automatic_retest") is not False:
        p.append("automatic_retest must be false: a retest needs written authorization and human approval")
    if rec.get("signal") == "not-compared" and rec.get("treated_as_unchanged") is not False:
        p.append("an observation that could not be compared is not treated as unchanged (treated_as_unchanged must be false)")
    if rec.get("judgement") == "recommend-retest" and rec.get("retest_started") is not False:
        p.append("recommending a retest does not start one (retest_started must be false)")
    if PROMISE.search(str(rec.get("reason", ""))):
        p.append("no response-time, service-level, certification or safety promise")
    activation(rec, p)
    return p


OUTCOMES = {"fixed", "not-fixed", "not-compared"}


def retest(rec):
    """S16: a retest names the pinned revision and the evidence before and after; unknown is never reported as fixed."""
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    need(rec, "finding_id", p)
    if rec.get("retest_authorized_in_writing") is not True:
        p.append("a retest needs the customer's written authorization")
    if rec.get("approved_by_person") is not True:
        p.append("a person approves the retest")
    for key in ("original_revision", "retest_revision"):
        if not HEX40.match(str(rec.get(key, ""))):
            p.append(f"{key} must be a 40-character commit")
    if rec.get("original_revision") and rec.get("original_revision") == rec.get("retest_revision"):
        p.append("the retest revision is the same as the original: no remediation was tested")
    for key in ("before_evidence_manifest_sha256", "after_evidence_manifest_sha256"):
        if not HEX64.match(str(rec.get(key, ""))):
            p.append(f"{key} must be a SHA-256 of an evidence manifest (see scripts/check-evidence-bundle.py)")
    if rec.get("before_evidence_manifest_sha256") and rec.get("before_evidence_manifest_sha256") == rec.get("after_evidence_manifest_sha256"):
        p.append("before and after evidence are identical: nothing was re-run")
    outcome = rec.get("outcome")
    if outcome not in OUTCOMES:
        p.append("outcome must be one of: " + ", ".join(sorted(OUTCOMES)))
    if outcome == "fixed" and not rec.get("fix_evidence"):
        p.append("a fixed finding needs fix_evidence: what was re-run and what it showed")
    if outcome == "fixed" and rec.get("retest_complete") is not True:
        p.append("a fixed finding needs a complete retest (retest_complete true); a partial retest is not-compared")
    need(rec, "limitations", p)
    assessor, reviewer = need(rec, "assessor_role", p), need(rec, "reviewer_role", p)
    if assessor and reviewer and assessor == reviewer:
        p.append("the reviewer is not the assessor")
    if PROMISE.search(" ".join(str(rec.get(k, "")) for k in ("fix_evidence", "limitations"))):
        p.append("no response-time, service-level, certification or safety promise")
    activation(rec, p)
    return p


def withdrawal(rec):
    """O05: a report is withdrawn or superseded by a reviewer who is not the assessor; recipients are told; nothing more is delivered."""
    p = []
    ref = need(rec, "engagement_reference", p)
    if ref and not REF.match(ref):
        p.append("engagement_reference must be opaque like ENG-XXXX")
    if not isinstance(rec.get("report_version"), int) or rec["report_version"] < 1:
        p.append("report_version must be a positive integer")
    if not HEX64.match(str(rec.get("manifest_sha256", ""))):
        p.append("manifest_sha256 must be the SHA-256 of the withdrawn report's manifest")
    if rec.get("action") not in ("withdrawn", "superseded"):
        p.append("action must be withdrawn or superseded")
    if rec.get("action") == "superseded" and not (isinstance(rec.get("superseded_by_version"), int) and rec["superseded_by_version"] > rec.get("report_version", 0)):
        p.append("a superseded report names a later superseded_by_version")
    need(rec, "reason", p)
    if rec.get("approved_by_person") is not True:
        p.append("a person approves the withdrawal")
    if rec.get("recipients_notified") is not True:
        p.append("recipients are told the report is withdrawn or superseded, through the agreed channel")
    if rec.get("further_delivery") is not False:
        p.append("further_delivery must be false: a withdrawn report is not delivered again")
    assessor, reviewer = rec.get("assessor_role"), need(rec, "reviewer_role", p)
    if assessor and assessor == reviewer:
        p.append("the reviewer is not the assessor")
    if PROMISE.search(str(rec.get("reason", ""))):
        p.append("no response-time, service-level, certification or safety promise")
    activation(rec, p)
    return p


def mailbox(rec):
    """O25: the configuration the owner must create. A record may say the mailbox is not created; it may never invent one."""
    p = []
    activation(rec, p)
    status = rec.get("status")
    if status not in ("not-created", "created"):
        p.append("status must be not-created or created")
        return p
    if rec.get("under_zerovant_labs_control") is not True:
        p.append("the mailbox must be under Zerovant Labs' control")
    if rec.get("separate_from_vulnerability_reporting") is not True:
        p.append("vulnerability reporting stays separate (SECURITY.md)")
    if rec.get("support_level") != "best-effort-no-sla":
        p.append("support is best-effort with no service level")
    if rec.get("real_customer_correspondence") is not False:
        p.append("no real customer correspondence before O23 gate B (real_customer_correspondence must be false)")
    if status == "not-created":
        if rec.get("address"):
            p.append("an address is recorded for a mailbox marked not-created; do not invent one")
        return p
    address = rec.get("address", "")
    if not re.fullmatch(r"[^@\s]+@[^@\s]+\.[^@\s]+", str(address)):
        p.append("a created mailbox needs its real address")
    if str(address).lower().endswith(("@gmail.com", "@outlook.com", "@yahoo.com", "@hotmail.com", "@icloud.com", "@proton.me")):
        p.append("the mailbox is a dedicated one under the organization's own domain, not a personal account")
    for key, why in (("admin_mfa", "administrators use multi-factor authentication"), ("no_forwarding_to_personal", "no automatic forwarding to a personal account"),
                     ("tls_in_transit", "TLS in transit"), ("sender_authentication", "SPF, DKIM and DMARC pass for the domain"),
                     ("access_limited_to_response_owner", "access limited to the response owner")):
        if rec.get(key) is not True:
            p.append(f"{key}: {why}")
    days = rec.get("retention_days")
    if not isinstance(days, int) or (days > MAX_RETENTION_DAYS and not rec.get("retention_override_ref")):
        p.append("retention_days is at most 30 unless retention_override_ref names a recorded reason")
    auto = str(rec.get("auto_reply_text", ""))
    if not auto:
        p.append("an auto-reply is required, saying support is best-effort and not to send secrets")
    elif PROMISE.search(auto) or "best-effort" not in auto.lower() and "best effort" not in auto.lower():
        p.append("the auto-reply must say best effort and make no response-time or service-level promise")
    elif not re.search(r"(?i)secret|password|private key|token", auto):
        p.append("the auto-reply must tell senders not to include secrets")
    need(rec, "created_by_role", p)
    need(rec, "verified_by_role", p)
    return p


KINDS = {"intake": intake, "receipt": receipt, "review": review, "notice": notice, "support": support,
         "change": change, "retest": retest, "mailbox": mailbox, "withdrawal": withdrawal}

EXAMPLES = {
    "intake": {
        "engagement_reference": "ENG-SYN-0001", "authority": {"role": "deployer", "basis": "deployed the synthetic escrow built for this example"},
        "written_authorization": True, "customer_owned": True, "real_customer": False,
        "target": {"binary": "demo-escrow-corrected", "source_revision": "0" * 40,
                   "elf_sha256": "ab852f66af893c8b201d1f6b20298d782e46fb84fe7a6e72068743131df1e71d"},
        "companions": [{"name": "token-2022", "in_scope": False}],
        "extensions": [{"name": "transfer-fee", "supported": True}],
        "properties": [{"id": "INV-CONS-001", "kind": "check"}],
        "window": {"start": "2026-12-20", "end": "2026-12-27"}, "contacts": ["response owner", "synthetic recipient"],
        "execution": "local", "live_transactions": False, "rpc": "none",
        "data_handling": {"location": "local machine", "encrypted_at_rest": True, "tenant_isolated": True,
                          "retention_days_after_closure": 30},
        "secrets_supplied": "none", "assessor_role": "assessor", "reviewer_role": "reviewer"},
    "receipt": {
        "engagement_reference": "ENG-SYN-0001", "report_version": 1, "manifest_sha256": "1" * 64,
        "disposition": "returned", "assessor_role": "assessor", "reviewer_role": "reviewer", "delivered": False,
        "claims_certification": False, "claims_guarantee": False, "real_customer": False},
    "review": {
        "scope_record_ref": "SCOPE-SYN-0001", "repository": "synthetic/escrow", "commit": "0" * 40,
        "authorization": "owned", "directories": ["programs/demo-escrow"], "lockfile_sha256": "2" * 64, "led_by": "person",
        "reviewer_role": "reviewer", "author_role": "author",
        "findings": [{"area": "account validation", "file": "src/lib.rs", "line": 10,
                      "evidence": "synthetic: owner check absent on the vault account", "disposition": "recorded"}],
        "limits": ["synthetic example; no review was performed"], "real_customer": False},
    "change": {
        "engagement_reference": "ENG-SYN-0004", "signal": "binary-digest-changed", "judgement": "recommend-retest",
        "reason": "The program binary digest differs from the reviewed one, so the earlier report no longer describes the deployed program.",
        "assessor_role": "assessor", "reviewer_role": "reviewer", "automatic_retest": False, "retest_started": False,
        "real_customer": False},
    "retest": {
        "engagement_reference": "ENG-SYN-0005", "finding_id": "F-SYN-001", "retest_authorized_in_writing": True,
        "approved_by_person": True, "original_revision": "1" * 40, "retest_revision": "2" * 40,
        "before_evidence_manifest_sha256": "a" * 64, "after_evidence_manifest_sha256": "b" * 64,
        "outcome": "fixed", "retest_complete": True,
        "fix_evidence": "The saved scenario was replayed against the new revision; the invariant held at every step (synthetic).",
        "limitations": "One scenario was replayed; other paths were not retested.",
        "assessor_role": "assessor", "reviewer_role": "reviewer", "real_customer": False},
    "withdrawal": {
        "engagement_reference": "ENG-SYN-0006", "report_version": 1, "manifest_sha256": "1" * 64, "action": "withdrawn",
        "reason": "The report described a program revision the customer later said was not the one in scope (synthetic).",
        "approved_by_person": True, "recipients_notified": True, "further_delivery": False,
        "assessor_role": "assessor", "reviewer_role": "reviewer", "real_customer": False},
    "mailbox": {
        "status": "not-created", "under_zerovant_labs_control": True, "separate_from_vulnerability_reporting": True,
        "support_level": "best-effort-no-sla", "real_customer_correspondence": False},
    "support": {
        "engagement_reference": "ENG-SYN-0003", "classification": "report-question", "channel": "private-agreed",
        "owner_role": "response owner", "summary": "The customer asks which program revision the report covers (synthetic).",
        "reply_summary": "Named the revision recorded in the report and said what the report does not cover.",
        "reply_approved_by_person": True, "retention_days": 30, "real_customer": False},
    "notice": {
        "engagement_reference": "ENG-SYN-0001", "trigger": "program-change", "approved_by_person": True,
        "channel": "private-agreed", "advisory": True, "automatic_retest": False,
        "sent_by_role": "response owner", "recipient_role": "customer security lead",
        "what_happened": "The monitor recorded a new program binary digest for the watched program (synthetic).",
        "affected": "The report for the earlier revision is now stale.",
        "contained": "Nothing is affected on our side; no material was exposed.",
        "customer_may_consider": "Confirming the upgrade was intended and authorizing a retest of the new revision.",
        "real_customer": False},
}


def main(argv):
    if len(argv) == 3 and argv[1] == "--example" and argv[2] in KINDS:
        print(json.dumps(EXAMPLES[argv[2]], indent=2))
        return 0
    if len(argv) != 3 or argv[1] not in KINDS:
        print(__doc__.split("\n\n")[0] + "\nusage: check-engagement-records.py {intake|receipt|review|notice|support|change|retest|withdrawal|mailbox} FILE.json", file=sys.stderr)
        return 2
    try:
        rec = json.load(open(argv[2]))
    except (OSError, ValueError) as error:
        print(f"{argv[1]} record: unreadable ({error})")
        return 1
    problems = KINDS[argv[1]](rec) if isinstance(rec, dict) else ["the record must be a JSON object"]
    print(f"{argv[1]} record: {'invalid' if problems else 'valid'}")
    for problem in problems:
        print("  -", problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
