# Register reconciliation

Planning revision TS-R2-7CB93BB6-P01, 2026-12-18, under the owner's [final authorization](../decisions/final-owner-decision-2026-12-18.md) and standing authority. All 246 tasks are placed in exactly one of seven groups, A to G. Statuses are in [dispositions](dispositions.md), the external requirements are in [external evidence](external-evidence.md), and `scripts/check-dispositions.py` keeps them consistent. Original acceptance criteria are unchanged. Nothing here claims that an external reviewer, customer, legal or professional party did work that never happened.

## Progress, reported separately

- **Formally completed (A): 204 of 246, 82.9%.** The original criterion is met.
- **Completed or engineering accepted (A and B): 222 of 246, 90.2%.**
- **Internal engineering completion (A, B and C): 229 of 246, 93.1%.** C counts only tasks whose independent-review requirement the owner waived for internal acceptance; those reviews did not happen.
- **Commercial and production readiness: not reached.** Every task in B, C and E still has a named external requirement (a production signing identity, a production platform, qualified legal review, a real customer, or an independent review). The formally completed share, 82.9%, is the ceiling for readiness claims, and it is not itself a production-readiness figure. D is empty, so no implementation gap hides behind these numbers.

## A. Formally completed: 204

Every task whose criterion is met, including O02 and O05, whose criteria define intake, sign-off, recipients and delivery with synthetic examples. A real intake or delivery is customer activation behind O23 gate B.

## B. Engineering completed and internally accepted: 18

Each is status "Engineering accepted"; its row names the evidence and the external requirement.
- **R15, O21**: the release pipeline ran end to end with a disposable development key. Signature verified, a tampered SBOM refused, 469 components. Needs a maintainer public key and a production-signed release.
- **O18**: a real Prometheus, Alertmanager and node_exporter ran on loopback against the real provider; `ProviderUnreachable` fired and resolved; `promtool` and `amtool` pass. Needs hosted instances and a provisioned mailbox.
- **O08**: real Keycloak 26.8.3 on loopback passed discovery, PKCE with nonce, step-up, linked accounts, audience, replay, expiry and key rotation (Web #41). Not shown: TLS to Keycloak, a production realm, brute-force limits, a reviewed provider, and revocation of tokens already issued.
- **O15, O19**: real OpenBao and MinIO runs, recovery of records, accounts and files from MinIO with OpenBao keys, and a real TLS 1.2 and 1.3 handshake (Web #38 to #40). Need a production certificate and platform, a production key service and an off-host backup.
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

## F. Research and future development: 11

- **A07, S13**: replacement proposals adopted by the owner's delegate and implemented by Framework (`evidence-classes.md`, `runtime-keyed-assurance.md`, and `assurance_scope`, a library function that no output format emits; output formats are unchanged by decision). They are not recovered original requirements and are not marked complete. The original briefs do not exist anywhere in the repository history; only placeholders do.
- **Q15**: the adopted proposal's premise was wrong (no producer attaches coverage to a trace). Decision: coverage stays a harness-level observation, documented in Framework's `docs/architecture.md`. Not marked complete. **Q16** waits, because its premise needs coverage wired through the engine.
- **E18**: adopted; its premise (an importer hides a mismatch) did not hold. Framework added a regression matrix and `cross-runtime-import.md`; every case is refused with no values compared, and no importer changed. Not marked complete.
- **E19** waits for O22's review basis. **Q25, X23, X24, S12**: low-confidence replacement proposals. Decision: not started. Work built on guesses at a lost brief risks misleading documents, and no product need names them; they stay deferred until the owner accepts a proposal or a brief is found.
- **C07**: deferred by the owner; no visibility change.

## G. Recurring maintenance: 1

- **M04**: component adoption. M04-14 (Framework `e38ccc2`, Scan `b7d38d9`) is merged.

## Real versus fake, once

Real on loopback with throwaway credentials, one machine: OpenBao 2.7.4, MinIO, Keycloak 26.8.3, Prometheus 3.17, Alertmanager 0.35.1, node_exporter, a TLS 1.2 and 1.3 handshake. Never real: an off-host backup, a production key service, a production certificate, a reviewed identity provider, a mailbox, a production signing identity.
