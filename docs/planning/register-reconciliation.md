# Register reconciliation

Planning revision TS-R2-7CB93BB6-P01, 2026-12-18, under the owner's [final authorization](../decisions/final-owner-decision-2026-12-18.md) and standing authority. All 246 tasks are placed in exactly one of seven groups, A to G. Statuses are in [dispositions](dispositions.md), the external requirements are in [external evidence](external-evidence.md), and `scripts/check-dispositions.py` keeps them consistent. Original acceptance criteria are unchanged. Nothing here claims that an external reviewer, customer, legal or professional party did work that never happened.

## Progress, reported separately

- **Formally completed (A): 213 of 246, 86.6%.** The original criterion is met.
- **Completed or engineering accepted (A and B): 231 of 246, 93.9%.**
- **Internal engineering completion (A, B and C): 238 of 246, 96.7%.** C counts only tasks whose independent-review requirement the owner waived for internal acceptance; those reviews did not happen.
- **Commercial and production readiness: not reached.** Every task in B, C and E still has a named external requirement (a production signing identity, a production platform, qualified legal review, a real customer, or an independent review). The formally completed share, 86.6%, is the ceiling for readiness claims, and it is not itself a production-readiness figure. D is empty, so no implementation gap hides behind these numbers.

## A. Formally completed: 213

Every task whose criterion is met, including A07, S13, E18, Q15, X23, X24, S12, Q25 and Q16 as owner-approved replacement objectives (see F), and O02 and O05, whose criteria define intake, sign-off, recipients and delivery with synthetic examples. A real intake or delivery is customer activation behind O23 gate B.

## B. Engineering completed and internally accepted: 18

Each is status "Engineering accepted"; its row names the evidence and the external requirement.
- **R15, O21**: the release pipeline ran end to end with a disposable development key. Signature verified, a tampered SBOM refused, 469 components. Needs a maintainer public key and a production-signed release.
- **O18**: a real Prometheus, Alertmanager and node_exporter ran on loopback against the real provider; `ProviderUnreachable` fired and resolved; `promtool` and `amtool` pass. Needs hosted instances and a provisioned mailbox.
- **O08**: real Keycloak 26.8.3 on loopback passed discovery, PKCE with nonce, step-up, linked accounts, audience, replay, expiry and key rotation (Web #41). Not shown: TLS to Keycloak, a production realm, brute-force limits, a reviewed provider, and revocation of tokens already issued.
- **O15, O19**: real OpenBao and MinIO runs, recovery of records, accounts and files from MinIO with OpenBao keys, and a real TLS 1.2 and 1.3 handshake (Web #38 to #40). **Correction (2026-12-18, Web #43):** the recovery shown in those runs was the library function. The service entry point did not start with a backup sink or the documented recovery setting until Web #43 fixed two defects found by running it as a process, and a running service still has no production route to create the first staff account or link an identity subject. Need a production certificate and platform, a production key service and an off-host backup.
- **O16, O25, S17, A06, W02, WEB16 to WEB20**: accepted for internal and synthetic use. Need gate B, a provisioned mailbox, and W02 at production standard.
- **S16, S03**: accepted with the synthetic lifecycle and the generic economic-model declaration. Need a real customer engagement and a customer-defined economic model.

## C. Owner-approved exceptions: 7

- **S09, O22, V19, V24**: independent or human-led review waived for internal acceptance. No review was performed, and production assurance still needs one.
- **R19, V11, R20**: the `v0.2.0` exceptions for candidate `5a3b421` only. The next release needs independent clean-machine evidence and C04 and C06 receipts, which are external.

## D. Genuine remaining implementation: none

Every approved implementation item has run: the monitoring chain, the real key service, object store and identity provider, and the release pipeline. Continuous record persistence is a design choice, since hourly backups meet the one-hour objective. A later change to any behavior reopens its own task and is not a new milestone.

## E. External customer or professional activation: 5

- **O23**: gate A is final; gate B needs qualified legal and privacy review before real customer activation.
- **S07**: needs an authorized, consenting participant and a reviewer.
- **V21, O26, O27**: need a consenting pilot and commercial acceptance.

## F. Research and future development: 2

On 2026-12-18 the owner accepted Framework's replacement proposals (`docs/research/replacement-proposals.md`) as the revised research scope and recorded them as owner-approved replacement objectives. The original briefs were never recovered, and no original requirement is claimed satisfied. Nine are now Completed (group A) as replacement objectives:
- **A07, S13, E18, Q15** (Framework PR 49 and 50). Q15 and E18 are accepted negative findings: no producer attaches coverage to a trace (coverage stays a harness-level observation), and an importer does not hide a mismatch.
- **X23, X24, S12** (Framework PR 51 and the regression fix PR 53): confidential-transfer configuration decoding, rejection of invalid confidential fee and mint-burn combinations on the pinned runtime, and a `balance_unobservable` flow kind so an unobservable amount is never held. No proof generation, no amount recovery. The confidential account fixture is synthetic.
- **Q25, Q16** (Framework PR 52): a strategy comparison with equal budgets on the owned fixtures, and a bounded offline coverage-informed selection experiment with explicit unavailable-coverage handling. Neither ranks strategies for finding unknown defects, and both are scoped to owned fixtures.

What remains here: **E19** stays dependent on O22, whose review is an owner-approved exception; **C07** is deferred by the owner with no visibility change.

## G. Recurring maintenance: 1

- **M04**: component adoption. M04-14 (Framework `e38ccc2`, Scan `b7d38d9`) is merged; M04-15 (Framework `2db6f7b`, Scan `f191f08`) is merged; M04-16 (Scan `4f390e8`) is in review.

## Supplementary work

Advanced work beyond the 246 tasks (invocation graph, runtime comparison, report signing, monitoring delivery, reviewer workspace, one-command demonstration, alert drill and others) is tracked in the [supplementary milestone register](supplementary-milestones.md) with its own IDs. It changes none of the counts above. **Repository visibility, checked 2026-12-19:** `tokenscope`, `tokenscope-framework`, `tokenscope-scan` and `tokenscope-web` are public and only `tokenscope-integration` is private; C07 (making the components private) remains deferred and not authorized. **Identifiers:** WEB21 (customer workspace states, with V16) and WEB22 (public pages) keep their registered meanings; the later Web work that was also called WEB21 and WEB25 in Web's own notes is cited here by its pull request, not by a new task ID. **M04:** M04-16 is merged; M04-17 (Framework `5804a99`, Scan after it re-pins Framework) is pending.

## Real versus fake, once

Real on loopback with throwaway credentials, one machine: OpenBao 2.7.4, MinIO, Keycloak 26.8.3, Prometheus 3.17, Alertmanager 0.35.1, node_exporter, a TLS 1.2 and 1.3 handshake. Never real: an off-host backup, a production key service, a production certificate, a reviewed identity provider, a mailbox, a production signing identity.
