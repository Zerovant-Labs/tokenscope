# Supplementary milestone register

Advanced roadmap work beyond the original 246 tasks. These milestones have **no effect on the 246 task identities, their dependencies or the counts** in [register reconciliation](register-reconciliation.md); they are tracked here, with their own IDs (`SM-`), so nothing is silently folded into or out of the original register. Status is recorded in two parts, as the owner's directive requires: the *internal synthetic engineering* status and the *external activation* still outstanding. Written 2026-12-19. Nothing here claims a review, a customer, a deployment or an independent verification took place.

Categories: **I** completed for internal synthetic engineering, **P** partly done (what is missing is named), **O** open, **X** external evidence outstanding. Merged work is cited by repository and merge SHA.

## Framework

| ID | Milestone and measurable acceptance | Depends on | Status | Evidence | Not shown |
|---|---|---|---|---|---|
| SM-F01 | **Invocation graph.** Deterministic, bounded (1,024 nodes, depth 64, dropped count reported) graph of nested CPI from one step's log; unresolved callers explicit; signer/writable shown for top-level calls only. | none | I | Framework PR 57 `dc63e85` | Whole-program analysis; CPI privileges are unobserved |
| SM-F02 | **Economic assurance controls (S03 inputs).** Faulty and corrected owned share-ledger programs for issuance, rounding, redemption, withdrawal, transfer fee, multi-asset, insolvency, unauthorized change; each fault caught, each correction clean. | none | I | Framework PR 57 | Accuracy on programs outside the two owned ones; an exactly-dividing faulty rounding is undetected and labelled so. **S03's own status is unchanged** (original register). |
| SM-F03 | **Runtime identity and comparison.** Versioned identity; expected outcomes per runtime, never inherited; comparison returns same, controlled-difference or incomparable. | SM-F01 | P | PR 57, PR 58 `5804a99` | A second real runtime: needs older Mollusk builds, a lock change not made |
| SM-F04 | **Stateful research platform.** Multi-target campaigns deterministic whatever the plan order; saved-environment digest; corpus bundle with digest; stateful minimization; coverage-informed selection with observed coverage and input dimensions as separate types. | SM-F03 | P | PR 58 | No campaign yields observed coverage yet; no evidence it finds defects faster; each target runs separately |
| SM-F05 | **Workers.** Deterministic partitioning, panic recovery that preserves finished evidence, cancellation, duplicate grouping, deterministic corpus sync, compute budgets. | SM-F04 | P | PR 58 | Workers are threads: no survival of abort or runaway loop, no per-scenario timeout, no measured speedup |
| SM-F06 | **E19 replacement research specification.** Deterministic isolated-worker recovery and evidence preservation under bounded synthetic workloads: specification and interfaces. | SM-F05 | P (spec) | `docs/research/e19-isolated-worker-recovery.md` in Framework PR 58 | Implementation. **E19 stays dependent on O22 and is not done.** |

## Scan

| ID | Milestone and measurable acceptance | Depends on | Status | Evidence | Not shown |
|---|---|---|---|---|---|
| SM-S01 | **Pilot report.** Pilot-v1 profile, scope check, unassessed items explicit, retest relation by observed program digest. | none | I | Scan PR 32 `a2e23c0` | Behaviour assurance |
| SM-S02 | **Program lifecycle.** Digest, authority, configuration, loader and redeploy changes between two synthetic histories; standing current/unknown/stale; historical comparison of two pilot reports. | SM-S01 | I | Scan PR 33 `8fdfc6a` | Untracked fields; live chain data |
| SM-S03 | **Report authenticity.** Ed25519 signed-report envelope over canonical JSON, provenance, signers file with periods, rotation and revocation; every report states unauthenticated, authenticated or rejected(reason); tampering is rejected. | SM-S01 | I | Scan PR 33 | A valid signature shows only that a listed key signed; synthetic identities |
| SM-S04 | **Compatibility analysis.** Dynamic account resolution, synthetic wallet authorization, declared custody, policy screen, extension interactions with positive and negative controls; unassessed conditions explicit; no score. | SM-S01 | I | Scan PR 34 `a1be8a1` | Custody is declared, not observed; extension dispositions restate Framework docs |
| SM-S05 | **Monitoring delivery.** Event envelope with delivery id and content digest, HMAC-signed loopback POST, ack with last sequence, bounded retry, gap, duplicate and conflict handling, freshness, human-approved retest ledger (Scan never runs a retest). | SM-S03 | P | Scan PR 34 | A receiver in Web (SM-W03); multi-process crash testing; the chain observation is unauthenticated |

## Web

| ID | Milestone and measurable acceptance | Depends on | Status | Evidence | Not shown |
|---|---|---|---|---|---|
| SM-W01 | **Reproducible staging.** One command brings up PostgreSQL, OpenBao and Keycloak with pinned, checksummed sources; repeated bring-up works; a fresh-host restore rehearsal passes. | none | I | Web PR 48 `22640f9`, PR 49 `6f358be` | Production host |
| SM-W02 | **Reviewer on the running stack.** Staff reviewer provisioned through the staff-admin route with a second factor; review, remediation and retest on the real stack; isolation and consent withdrawal checked live; records survive an API restart. | SM-W01, SM-S01 | I | Web PR 50 `a931fd9`; Master `scripts/demo-local.py` | Keycloak is not yet the browser sign-in; no screen-reader pass |
| SM-W03 | **Signature verification and monitoring receiver.** Verify signed reports against owner-registered signers; a receiver implementing the monitor-event contract, persisted per tenant, with duplicate, gap, conflict and bad-signature handling and human-approved retest requests. | SM-S03, SM-S05 | I | Web PR 53 `56f9545`; run on the real stack incl. restart | No real Scan deployment delivered anything; a signers file does not establish who owns a key |
| SM-W04 | **Identity and access.** Staff lifecycle and disablement, trusted-proxy request limits, consent withdrawal removes reviewer access at once, administrators gain no customer evidence, support workflow. | SM-W02 | I | Web PR 51 `220301d` | New routes not re-run on the Keycloak/PostgreSQL stack; no invitation e-mail channel |
| SM-W05 | **Customer workspace.** Engagement report export (`tokenscope-customer.engagement-report.v1`) readable by customer roles only, reading on the audit trail; authenticity shown distinctly. | SM-W04 | I | Web PR 52 `ecfcd6d` | Organization rename, change notifications, print layout |
| SM-W06 | **Persistence and recovery.** S3-compatible encrypted backup sink, measured RPO and RTO, isolated-destination rehearsal, revocation preserved across restore on the real stack, key rotation; PostgreSQL and OpenBao metrics. | SM-W01 | O | in progress | |
| SM-W07 | **Product quality.** Responsive layouts, one design system, keyboard and screen-reader support, loading/empty/error states, large reports, cross-browser. | SM-W05 | O | queued | |

## Master

| ID | Milestone and measurable acceptance | Depends on | Status | Evidence | Not shown |
|---|---|---|---|---|---|
| SM-M01 | **Pilot walkthrough.** Scan's three cases equal Web's stored reports; Web states pass; lifecycle runs over the same records. | SM-S01, SM-W02 | I | Master PR 147, PR 149 | |
| SM-M02 | **End-to-end lifecycle.** One engagement id, evidence digests recomputed from the reports, program digests, finding keys, review/remediation/retest ids across every stage; tampered digest, foreign program, other finding key, missing id, unclosed finding and a repeated report each refused. | SM-M01 | I | Master PR 149 `39ca419`; 6 tests | The fixtures carry no source commit (a label is derived from the program digest) |
| SM-M03 | **One-command demonstration.** `scripts/demo-local.py`: scan, stack, workflow, lifecycle, sanitized package, shutdown of only what it started; existing data kept; repeated twice. | SM-M02 | I | Master PR 149 | Signed reports and monitoring in the demo run only where Web's result records them |
| SM-M04 | **Static website.** Built from recorded data, no external requests, CSP-compatible, configurable domain, security headers from one list, nginx block, deployment guide. | none | I | Master PR 146, PR 148 | Hosting, DNS, certificate, wording review, accessibility beyond structure |
| SM-M05 | **Alert drill.** WebUnreachable fires, is routed by Alertmanager and delivered, then resolved, to a loopback receiver. | none | I | Master PR 150 | A real mailbox or pager; other rules |
| SM-M06 | **Release signer tooling.** Revocation list honoured by verify; rotation/revocation rehearsal; onboarding guide; rollback procedure. | none | I | Master PR 150 | Any production signer |
| SM-M07 | **CI.** Bounded private build cache, disk check, clean-build fallback; cold and warm runs measured. | none | I | Integration PR 6; cold 17m44s with a 677 MB cache, warm 6m48s with restore 19 s (was a 2.2 GB cache that exhausted the runner's disk) | Only two runs measured |
| SM-M08 | **Component adoption M04-17.** Framework `5804a99`, Scan `2909433`. | SM-F01..F06, SM-S01..S05 | I | Master PR 152 `f7bbfc9`; one revision of each in the lock; hosted audit and dependency review recorded | Nothing from these components is surfaced in the CLI, TUI or reports yet |

## External activation (not blocking any item above)

A production signing identity and signer; independent clean-machine verification; a professional licence review of three components; a legal and privacy review of consent and service wording; real customers and engagement agreements; a hosted mailbox and paging; a production host, certificate, domain and deployment; a publication decision; and any change of repository visibility. See [external evidence](external-evidence.md).
