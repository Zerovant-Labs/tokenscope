# Final consolidated owner decision

Planning revision TS-R2-7CB93BB6-P01, 2026-12-18. The owner's final decision for the current engineering and internal evaluation milestone, recorded so it is not asked for again.

**Engineering acceptance.** Demonstrated implementation work and valid evidence are accepted for R15, R20, O21, O02, O05, O18, O23 (gate A), O25, S03, S09, S16, S17, A06, W02, O08, O09, O15, O16, O17, O19 and WEB16 to WEB20, including Web #35, #36 and #37, the sandbox, isolation, recovery and monitoring evidence and the synthetic engagement lifecycle. Formal completion is recorded only where the original criterion is met; where it is not, engineering acceptance and the exact remaining prerequisite are recorded separately in [register reconciliation](../planning/register-reconciliation.md).

**Components.** Framework `e38ccc28c20ba9753cbc331b6188c43c307a4f5b` and Scan `b7d38d99c1884bf770fb031e1e1b9ff14392cf48` are approved for M04-14 and evaluation export ([receipt](m04-14-evaluation-export-approval.md)). The dependency review of the composed lock is accepted with the exceptions and the 2027-03-15 expiry unchanged. Web stays at `9f01a08` while the bundle is unchanged.

**Approved technical direction** (engineering objectives; no customer SLA or contractual commitment; implemented only in isolated, free, self-hosted development environments with synthetic data; no paid infrastructure or public deployment):
- Identity provider: Keycloak with OpenID Connect.
- Key management: OpenBao or a compatible self-hosted key-management service.
- Transport: TLS 1.2 minimum, TLS 1.3 preferred.
- Backup: encrypted, S3-compatible, off-host storage.
- Monitoring: Prometheus and Alertmanager. Notifications: private organizational email.
- Internal availability objective 99.5% per month; recovery point objective one hour; recovery time objective four hours.
- Default retention: 30 days after engagement closure, subject to reviewed contractual terms.

**Support.** O25's procedure, ownership policy and synthetic workflow are accepted. A dedicated organizational support mailbox under a controlled domain is approved for provisioning. Ayush Verma is the primary response owner; having no backup responder is an accepted temporary risk for internal operations only. Support is best effort with no response-time guarantee. **No mailbox or notification channel exists until it is actually provisioned**, and nothing may claim one does.

**Release governance.** The offline signing architecture, release qualification tooling, dependency governance, SBOM and provenance procedures are approved. C04 and C06 evidence is reused where compatible. The R19, V11 and R20 exceptions apply to `v0.2.0` candidate `5a3b421` only; `v0.2.0` is not rebuilt, republished or modified. No release is published and no production signing identity is generated.

**Reviews.** Agent-generated engineering evidence is accepted within its demonstrated scope. Independent human review stays required for production security, release independence, identity, encryption, accessibility and commercial assurance. O23 gate A is final; gate B waits for qualified legal and privacy review. Missing professional reviews, customer evidence, deployments and independent verification are never recorded as done.

**Research.** Activation of the original briefs for A07, E18, E19, Q15, Q16, Q25, X23, X24 and S12 is authorized, and S13 once its prerequisites are met, with original scope, identity and dependency order preserved. The briefs are not in this repository: the registry holds only each task's ID, priority and prerequisites, and says a research brief needs a separate decision. The missing requirement is the **original brief text** for each. None is invented.

**Governance.** C07 stays deferred. No visibility change, no weakened protection, no new workflow credential and no change to publication boundaries.

## Standing authorization (same day, supersedes the repeated-approval rule)

The owner granted standing authority for routine technical, architectural and operational decisions within the project scope, and accepted the remaining engineering work against the internal product scope. Recorded effects:
- **Verification.** Independent external verification is not required for internal engineering acceptance. Agent-led assessments, existing CI receipts, sandbox results, synthetic exercises and tests are accepted for internal acceptance. Where the owner may waive a discretionary independent review, the task is recorded as an **owner-approved exception** and the row states that no review was performed. Customer consent, signed agreements, professional opinions and independent receipts are never fabricated.
- **Customers and professionals.** Synthetic organizations and controlled internal engagements suffice for internal engineering acceptance. Real customer participation, commercial acceptance, qualified legal review and independent production assurance form the external activation register (group E in the [reconciliation](../planning/register-reconciliation.md)). O23 gate A is final; gate B remains a condition of real customer activation.
- **Infrastructure.** Official Keycloak, JDK, OpenBao, MinIO, Prometheus and Alertmanager distributions may be downloaded, checksum-verified and run in isolated local environments with disposable credentials and synthetic identities. No paid infrastructure, public production deployment, visibility change or real customer activation.
- **Release.** The next release candidate may be prepared with disposable development signing keys; a development signature is never presented as a production one. A production signing identity and publication are separate release actions. `v0.2.0` is preserved.
- **Research.** Where original briefs are genuinely unavailable, replacement proposals are written and labeled as replacements, never as recovered requirements. The briefs are unavailable (only placeholders exist in the history).
- **Efficiency.** One PR per work package, no repeated verification of unchanged inputs, and no administrative PRs without a concrete need.

## Research authorization (same day)

The owner accepted the replacement proposals in Framework's `docs/research/replacement-proposals.md` as the revised research scope, recorded as **owner-approved replacement objectives**; the original briefs are historically missing and no original requirement is claimed recovered. A07, S13, E18 and Q15 (Framework PR 49 and 50) are accepted as completed replacement objectives, and negative findings are legitimate outcomes. X23, X24 and S12 (package 1) and Q25 and Q16 (package 2) are authorized for implementation in dependency order, with no proof generation, no confidential amount recovery and no unsupported assurance claims. E19 stays dependent on O22. No production signing identity, release, deployment or real customer activation is authorized.
