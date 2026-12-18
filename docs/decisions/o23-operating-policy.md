# O23 · Owner operating policy and sequencing

Planning revision TS-R2-7CB93BB6-P01. **Recorded 2026-12-18: the owner approved this operating policy. O23 is
owner-policy approved, pending qualified legal and privacy review.** It is not legal advice, and it does not satisfy
O23's production acceptance criterion, which is unchanged: *a qualified reviewer's advice is obtained and the owner
records approval of the resulting terms and privacy notice* ([requirements](../security/service-terms-requirements.md)).
Drafts for that review stay private, outside every repository.

## The approved policy

**Assessment scope.** Written authorization and explicitly approved targets only. Customer-owned programs only for
initial engagements. Local execution and explicitly permitted read-only RPC. No live transactions or unauthorized
exploitation.

**Privacy and confidentiality.** Collect only necessary information. Encrypt stored evidence and enforce tenant
isolation. Default retention is 30 days after engagement closure, subject to the final reviewed terms. No customer
secrets, credentials or private keys. No publication or redistribution without explicit written consent.

**Commercial boundaries.** No security certification or guarantees. No uptime or response-time commitments. Human
approval is required for reports and retesting. No real customer onboarding before professional review.

## Two gates, sequenced explicitly

| Gate | Meaning | State | What it controls |
| --- | --- | --- | --- |
| A. Owner policy | The policy above | **Approved 2026-12-18** | Engineering and documentation work with synthetic data and internal environments. It no longer waits on O23 |
| B. Professional review | Qualified legal and privacy review and the owner's approval of the resulting terms | **Open** | **Customer activation**: a real customer, engagement, agreement or data; a hosted customer service; any production acceptance of a task whose criterion depends on O23 |

Professional review therefore blocks activation and nothing before it. A record that names a real customer is
refused by [`scripts/check-engagement-records.py`](../../scripts/check-engagement-records.py) unless it cites a
recorded review.

## Tasks that name O23

| Task | Implementation (gate A) | Activation or production acceptance (gate B) |
| --- | --- | --- |
| S09 source review | Procedure and record validator exist; a person leads the review | Review of customer-authorized source waits |
| O02 intake | Fields, policy checks and validator exist | Accepting a real engagement waits |
| O05 report approval | Approval, integrity, delivery and validator exist | Delivering a real report waits |
| A06 customer metadata service (Web) | Merged for internal synthetic use | Production use waits |
| O16 retention and deletion (Web) | Default is now 30 days after closure; Web adopts it as its default, synthetic | Contractual retention waits for the reviewed terms |
| S17 customer governance playbooks | Also needs O20's exercise, which is not held | Customer-specific use waits |
| V21 pilot | Needs a real, consenting pilot and S07 (blocked, reviewed) | Entirely activation; stays blocked |

Everything that inherits O23 through these (WEB16 to WEB20, W02, O22, V19, V23, V24, O26, O27) keeps its own
other prerequisites. Gate A removes none of them and weakens no production criterion.
