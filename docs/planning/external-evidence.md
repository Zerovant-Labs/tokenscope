# Remaining tasks and the real evidence each needs

Planning revision TS-R2-7CB93BB6-P01, as of 2026-12-18. Every task in [dispositions](dispositions.md) that is not completed and not deferred research
appears below with the **real, external evidence** that would finish it. `scripts/check-dispositions.py` fails if this list and the dispositions disagree.
Agent-run checks, synthetic data and owner approval are not substitutes for the evidence named here. Nine deferred research tasks need a separate
owner decision before a worker can receive a brief and are not listed.

Evidence kinds: **review** (a qualified person other than the author), **legal** (qualified legal or privacy review, O23 gate B), **customer** (a real,
consenting, authorized participant), **identity** (a real key, account or provider the owner creates), **platform** (a real hosted or clean-machine run),
**owner** (a decision only the owner can make).

## tokenscope

- **R15**: identity. A maintainer public key in `integration/release-signers` and an actual signed release made offline. No production signing identity has been generated; the tooling is ready.
- **R19**: platform and review. A clean-machine installation by an independent person on Linux x86-64 and macOS arm64, using the [qualification procedure](../security/clean-machine-qualification.md). Excepted for `5a3b421` only.
- **R20**: owner. C04 and C06 receipts for a later release. Waived for `5a3b421` only.
- **C07**: owner. An explicit decision to proceed; readiness and rollback are recorded.
- **M04**: none. Recurring maintenance; each adoption is its own batch.
- **S07**: customer. An authorized, consenting participant with a source and a human reviewer. None exists.
- **S09**: review. A human-led source review with a stated scope; none has been done. Customer-authorized source also needs legal (gate B).
- **S16**: customer. A real engagement: signed scope, approved report, customer remediation and an evidence-based retest.
- **S17**: legal and customer. Professional review (gate B), then customer-specific governance with a real customer.
- **O02**: legal and customer. Gate B before a real intake is accepted.
- **O05**: legal and customer. Gate B before a real report is delivered.
- **O18**: platform and owner. A hosted monitoring system, a notification channel and an uptime target, all unapproved. The local baseline is approved.
- **O21**: identity. R15's signed release; the periodic review is current.
- **O22**: review. An independent platform review, after V19 and the Web production gaps.
- **O23**: legal. A qualified legal and privacy review of the terms, agreement and notice ([package](../security/o23-review-package.md)). Gate A is approved.
- **O25**: identity. The owner creates the dedicated private support mailbox ([requirements](../operations/support-mailbox.md)); real correspondence also waits for gate B.
- **O26**: customer. Waits for V21.
- **O27**: customer. Waits for S16, V21 and O25.
- **V11**: platform and review. The same independent clean-machine evidence as R19, on the final release revision.
- **V19**: platform and review. An independent production-readiness review of Web's isolation, encryption and retention.
- **V21**: customer. A real consenting pilot, after S07, O05 and gate B.
- **V24**: review. An independent review after O22.

## tokenscope-framework

- **S03**: customer. A customer-defined economic model; none exists.
- **S13**: owner. Reserved item A07 needs an owner review before any brief.

## tokenscope-web

- **A06**: legal. Gate B before production use of the control-plane schema.
- **WEB16**: platform. A production identity provider, TLS and operational evidence before production use; internal synthetic use is accepted.
- **WEB17**: platform. Hosted monitoring delivery and production readiness, kept separate from the accepted read-only scope.
- **WEB18**: platform and review. A screen-reader pass and production evidence.
- **WEB19**: platform. Production evidence for the accepted internal use.
- **WEB20**: platform. Production evidence and the hosted alerting decision (O18).
- **W02**: platform. The readiness gate needs O08, O09, O15, O16 and O17 at production standard.
- **O08**: identity and review. A reviewed identity provider; the synthetic implementation has none.
- **O09**: review. An independent human isolation review; the accepted evidence is AI-generated.
- **O15**: platform. TLS in transit and a persistent artifact key service; keys are in process memory today.
- **O16**: legal. Contractual retention, backup terms and the customer process, after gate B; the 30-day default is in place.
- **O19**: platform. A persistent artifact key service, an off-host backup and production recovery objectives, none decided.
