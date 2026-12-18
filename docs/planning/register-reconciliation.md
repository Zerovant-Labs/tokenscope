# Register reconciliation

Planning revision TS-R2-7CB93BB6-P01, 2026-12-18, after the [final owner decision](../decisions/final-owner-decision-2026-12-18.md). All 246 tasks are checked against their original acceptance criteria in [`registry.json`](registry.json); statuses are in [dispositions](dispositions.md) and the evidence still needed is in [external evidence](external-evidence.md). `scripts/check-dispositions.py` keeps those three consistent. Nothing here marks a missing review, customer, deployment or independent verification as done.

## Formally completed: 204 of 246

Every task whose criterion is met. Added in this reconciliation: **O02** and **O05**, whose criteria (define intake fields and review criteria; define sign-off, recipient, integrity and delivery, with synthetic examples) are met. A real intake or delivery is customer activation behind O23 gate B, which neither criterion requires.

## Engineering accepted, external activation outstanding: 17

Each shows what is accepted and the exact remaining prerequisite.
- **R15**: signing, verification and provenance tooling accepted. Needs a maintainer public key in `integration/release-signers` and an actual release signed offline. No production identity is generated.
- **R20**: policy and tooling accepted. Needs C04 and C06 receipts for the next release. The `v0.2.0` waiver stays for `5a3b421` only.
- **O21**: review and expiry governance accepted. Needs R15's signed release.
- **O18**: protected readiness, metrics, local resource alerts, deduplication, recovery and history accepted. Needs a running Prometheus and Alertmanager and a provisioned private mailbox (see the gaps below for the repository files still to write).
- **O25**: procedure, ownership and synthetic workflow accepted. Needs the dedicated mailbox provisioned under a controlled domain. None exists.
- **S17**: synthetic playbooks, notices and records accepted. Customer-specific use needs gate B.
- **A06**: customer metadata service accepted for internal use. Production use needs gate B.
- **W02**: provider tests, lifecycle, access denial and mock UI accepted. Needs O08, O15 and O16 at production standard.
- **O08**: OIDC boundary, step-up, recovery, MFA, revocation and staff and customer separation accepted with synthetic tokens. Needs a real identity provider (Keycloak) deployed and reviewed.
- **O15**: scoped expiring downloads, revocation, integrity, key versioning and TLS 1.2 and 1.3 in the sandbox accepted. Needs a production certificate and platform and a persistent key service.
- **O16**: 30-day default retention accepted. Needs reviewed contractual terms (gate B).
- **O19**: restore, corrupted-backup rejection and internal recovery targets accepted. Needs an off-host backup and a persistent key service.
- **WEB16, WEB17, WEB18, WEB19, WEB20**: customer workspace accepted for internal synthetic use (Web #37). Need W02 at production standard and gate B.

## Genuine remaining implementation gaps

Approved for implementation in isolated, free, self-hosted environments with synthetic data. State of each after Web #38 (`b4c639b`, service suite 148 of 148, `web.html` and `apps/` unchanged, no browser suite run):
- **O18**: Prometheus rules, an Alertmanager configuration with delivery disabled and a TLS guide are merged (PR 124, `579ff2d`). `promtool` 3.17.0 (Homebrew) passes the rules (8 found) and the Prometheus configuration. The Alertmanager file is only parsed as YAML and checked for having no integration: Alertmanager and `amtool` are not installed.
- **O08**: Keycloak OpenID Connect integration exercised against an in-process fake realm only (discovery, key refresh at most once a minute, assurance mapping). **Real Keycloak not exercised; no login flow.**
- **O15 and O19**: an OpenBao-style key service (KV keys, Transit-wrapped artifact keys that reload after a restart, refusal on outage, rotation rollback) and an encrypted S3-compatible backup sink (SigV4 checked against a published vector; corrupted, truncated and foreign-key backups rejected) exercised against fakes only. **Real OpenBao and real MinIO or S3 not exercised.** Records are still held in memory (see Web #39 below).
- **O15**: TLS 1.2 minimum and 1.3 negotiated, and TLS 1.1 refused, exercised for real in a Node handshake for Web's service. Master's proxy configuration is in PR 124 and is not exercised: no certificate exists.
- RPO one hour is enforced as a backup-interval limit in Web's production profile. RTO four hours and 99.5% availability are recorded targets; neither has been measured.

**Web #39** (`ca6f435`, service suite 153 of 153, `web.html` and `apps/` unchanged, no browser suite run): on a plain restart every record, account and session is lost; the audit trail and encrypted files stay on disk but nothing names them. Continuous persistence of records was **not** done, because it changes every write path and needs crash consistency, and the one-hour RPO is met by hourly backups. Instead, restoring records, accounts, files and the audit trail together is tested, and `recoverFromSink` with `CUSTOMER_API_RECOVER=latest` restores the newest sink backup into an empty directory, replays withdrawals from the surviving ledger, or waits on every account when there is no ledger. It also fixed a real gap: files restored from a backup had no wrapped keys and would have been unreadable at the next restart. Exercised against a fake S3 sink and a fake OpenBao only; damaged, wrong-key, missing and key-service-down backups are rejected. **No real sink, key service or cold start on another host has run.**

Still open as implementation: running the Keycloak, OpenBao and S3-compatible integrations against real self-hosted instances once a container runtime or the binaries are available. Continuous record persistence is a design choice, not a gap, while hourly backups meet the objective.

## Human or professional review required

- **O23** gate B: qualified legal and privacy review.
- **S09**: a human-led source review; none has been performed.
- **O22, V19, V24**: independent platform and production-readiness security review, which needs a platform to review first.
- **R19, V11**: an independent human clean-machine installation for the next release. The `v0.2.0` exceptions are preserved.
- Independent review of identity, encryption and accessibility (no manual screen-reader pass has been done).

## Customer-dependent

- **S03**: needs a customer-defined economic model.
- **S07**: needs an authorized participant, consent and a reviewer.
- **S16**: needs a signed scope, a real report and an evidence-based retest with a customer.
- **V21, O26, O27**: need a consenting pilot, and commercial acceptance, after S07 and gate B.

## Deferred research

A07, E18, E19, Q15, Q16, Q25, X23, X24, S12 and S13. Activation is authorized and dependency order is kept (A07 before Q16, Q25, X23, S12 and S13; X23 before X24 and S12; Q15 before Q16; O22 before E19). The original brief text is not in the repository, so no worker can start. Missing once: the brief for each of the ten.

## Recurring maintenance and deliberate deferral

- **M04**: recurring component adoption. M04-14 (Framework `e38ccc2`, Scan `b7d38d9`) was merged in PR 122 as `7e072d5`.
- **C07**: deliberately deferred; no visibility change.
