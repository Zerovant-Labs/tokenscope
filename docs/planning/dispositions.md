# Task dispositions

Planning revision TS-R2-7CB93BB6-P01, product `d314ee7`. One row for each of the 246 tasks in
[`registry.json`](registry.json). The registry holds each task's criterion and prerequisites; this
file holds its current disposition. Update both counts and rows together.

| Disposition | Count |
| --- | --- |
| Completed | 213 |
| Engineering accepted | 18 |
| Owner-approved exception | 4 |
| Partial | 1 |
| Blocked by another task | 3 |
| Deferred research | 1 |
| Awaiting acceptance | 0 |
| Excepted for 0.2.0 | 3 |
| Ready for implementation | 0 |
| Blocked by owner decision | 1 |
| Blocked (reviewed) | 1 |
| Recurring maintenance | 1 |

- **Completed** includes owner acceptances, within each task's original scope.
- **Engineering accepted**: the engineering deliverables exist and the owner accepted them for internal use. The row names the evidence and the external requirement still outstanding. The original criterion is not met, and it does not count as Completed.
- **Owner-approved exception**: the owner waived a discretionary independent-review requirement for internal acceptance. No review was performed; the row says so.
- **Unmet** lists prerequisites that are not completed.

## tokenscope

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| R01 | Completed | — | — |
| R02 | Completed | — | — |
| R03 | Completed | — | — |
| R04 | Completed | — | accepted for candidate 5a3b421; the b3df807 receipt stays historical |
| R05 | Completed | — | v0.2.0 prerelease published; V11 excepted, R20 waived, C02 and C03 open |
| R06 | Completed | — | enabled; owner confirmed notifications reach them |
| R07 | Completed | — | accepted; handoff refreshed for candidate 5a3b421 |
| R09 | Completed | — | — |
| R14 | Completed | — | — |
| R15 | Engineering accepted | — | implemented portion accepted by the owner; signature, identity and stale-provenance verification now tested; needs an actual signed release with a maintainer key (none exists) and offline signing architecture is retained; reconciled 2026-12-18: the signing, verification, provenance and SBOM pipeline ran end to end with a disposable development key (signature verified, a tampered SBOM refused, 469 components; a development signature, not a production one); remaining external: a maintainer public key in integration/release-signers and a release signed offline with it |
| R16 | Completed | — | owner approved the support policy |
| R17 | Completed | — | — |
| R18 | Completed | — | — |
| R19 | Excepted for 0.2.0 | — | not met; owner exception for candidate 5a3b421 only |
| R20 | Excepted for 0.2.0 | — | waived for candidate 5a3b421; C04 and C06 stay open |
| C01 | Completed | — | — |
| C02 | Completed | — | owner decided scope, license and retention |
| C03 | Completed | — | published on v0.2.0; anonymous retrieval verified; hosted offline build reused |
| C04 | Completed | — | accepted by the owner |
| C05 | Completed | — | private repository and least-privilege GitHub App provisioned and verified |
| C06 | Completed | — | evidence accepted; consolidated private verification passed at daf9640 |
| C07 | Blocked by owner decision | — | deferred; readiness and rollback recorded |
| C08 | Completed | — | rulesets and settings applied on all four repositories |
| C09 | Completed | — | accepted for the macOS-only demonstration |
| C10 | Completed | — | — |
| A01 | Completed | — | — |
| A05 | Completed | — | — |
| M01 | Completed | — | — |
| M02 | Completed | — | — |
| M03 | Completed | — | — |
| M04 | Recurring maintenance | — | — |
| E10 | Completed | — | — |
| E19 | Deferred research | O11, O22 | — |
| S07 | Blocked (reviewed) | — | Needs an authorized participant, consent and a reviewer. None exists. |
| S09 | Owner-approved exception | O23 (activation) | procedure, record validator and a reproducible evidence bundle; a human-led review is required before final acceptance; none performed; customer-authorized source waits for gate B; owner-approved exception 2026-12-18: the agent-led source review and reproducible evidence tooling are accepted for internal acceptance; no human-led review has been performed, and production assurance still needs one |
| S15 | Completed | — | — |
| S16 | Engineering accepted | O05 (activation) | evidence bundle, compare and retest record tooling added; no engagement has been run, so a signed scope, report and evidence-based retest are not demonstrated; reconciled 2026-12-18: accepted for internal acceptance with the synthetic engagement lifecycle; remaining external: a real signed scope, report and evidence-based retest with a customer |
| S17 | Engineering accepted | O23 (activation) | synthetic playbooks, notice, monitoring-change and support records exist and O20 is met; customer-specific use waits for professional review (gate B); reconciled 2026-12-18: synthetic playbooks, notices and records accepted for internal use; remaining external: customer-specific use waits for gate B |
| TUI01 | Completed | — | — |
| TUI02 | Completed | — | — |
| TUI03 | Completed | — | — |
| TUI04 | Completed | — | — |
| TUI05 | Completed | — | — |
| TUI06 | Completed | — | — |
| TUI07 | Completed | — | — |
| TUI08 | Completed | — | — |
| TUI09 | Completed | — | accepted after correction |
| TUI10 | Completed | — | — |
| TUI11 | Completed | — | — |
| TUI12 | Completed | — | — |
| TUI13 | Completed | — | — |
| TUI14 | Completed | — | — |
| TUI15 | Completed | — | — |
| TUI16 | Completed | — | — |
| TUI17 | Completed | — | — |
| TUI18 | Completed | — | — |
| O01 | Completed | — | — |
| O02 | Completed | O23 (activation) | criterion met: agreed intake fields and review criteria are defined with synthetic examples (intake validator, lifecycle checks); owner accepted 2026-12-18. Accepting a real engagement is customer activation and waits for O23 gate B, which this criterion does not require |
| O03 | Completed | — | accepted after correction |
| O04 | Completed | — | accepted after correction |
| O05 | Completed | O23 (activation) | criterion met: reviewer sign-off, authorized recipient, integrity verification and access-controlled delivery are defined, with receipt and withdrawal validators and a synthetic lifecycle; owner accepted 2026-12-18. Delivering a real report is customer activation and waits for O23 gate B, which this criterion does not require |
| O06 | Completed | — | accepted after correction |
| O07 | Completed | — | disclosure policy adopted; monitoring confirmed by the owner |
| O10 | Completed | — | — |
| O11 | Completed | — | accepted by the owner within the documented Linux and container test scope; deployment values, hostile workloads, program execution through the provider, other hosts and per-tenant quotas not verified |
| O12 | Completed | — | accepted by the owner within the documented Linux and container test scope; the worker's network and filesystem are not isolated and hosted execution stays disabled |
| O13 | Completed | — | — |
| O14 | Completed | — | accepted by the owner |
| O18 | Engineering accepted | — | starting thresholds approved 2026-12-18 and implemented in the local monitor; monitoring stays local with no uptime guarantee, external notification or deployment; hosted alerting, channel and uptime target remain; reconciled 2026-12-18: a real Prometheus, Alertmanager and node_exporter ran on loopback against the real provider (ProviderUnreachable fired about 105 s after the provider was killed, with test intervals of 5 s, and resolved after restart; promtool and amtool pass); remaining external: hosted instances and a provisioned private mailbox, none exists |
| O20 | Completed | — | accepted by the owner: roles, runbooks and a redacted outcome of the 2026-12-18 exercise (response owner alone, AI-assisted, 8 of 8 containment checks); no independent participant or backup responder; internal operations only |
| O21 | Engineering accepted | R15 | implemented portion accepted by the owner; periodic review current (2026-12-18 lock-change record); needs R15's signed release; reconciled 2026-12-18: periodic review current and exception expiry enforced; remaining external: R15's production-signed release |
| O22 | Owner-approved exception | O11, O12, V18, V19, tokenscope-web:O09, tokenscope-web:O15, tokenscope-web:O16, tokenscope-web:O17 | tokenscope:V19, tokenscope-web:O09, tokenscope-web:O15, tokenscope-web:O16, tokenscope-web:O17 (ultimately owner: tokenscope:O23); reassessed 2026-12-18: O09 and O17 are accepted; V19, O15 and O16 stay open, and an independent platform review cannot start before there is a platform to review; owner-approved exception 2026-12-18: the independent platform review is waived for internal acceptance; no independent review was performed, and production assurance still needs one on a real platform |
| O23 | Partial | — | owner operating policy approved 2026-12-18 (gate A); qualified legal and privacy review outstanding (gate B) and blocks customer activation only; production criterion unchanged |
| O24 | Completed | — | — |
| O25 | Engineering accepted | O02 (activation) | support procedure, record check and mailbox requirements published; the dedicated mailbox has not been created and no real correspondence is accepted before gate B; reconciled 2026-12-18: procedure, ownership policy and synthetic workflow accepted by the owner; remaining external: the dedicated mailbox under a controlled domain, none exists |
| O26 | Blocked by another task | V21 | tokenscope:V21 (ultimately owner: tokenscope:O23) |
| O27 | Blocked by another task | S16, V21, O25 | tokenscope:S16, tokenscope:V21, tokenscope:O25 (ultimately owner: tokenscope:O07, tokenscope:O23) |
| V01 | Completed | — | — |
| V03 | Completed | — | — |
| V04 | Completed | — | — |
| V05 | Completed | — | — |
| V08 | Completed | — | — |
| V09 | Completed | — | — |
| V11 | Excepted for 0.2.0 | R19 | not met; owner exception for candidate 5a3b421 only |
| V17 | Completed | — | — |
| V18 | Completed | O11, O12 | accepted by the owner within the documented Linux and container test scope; not a deployment or hostile-workload result |
| V19 | Owner-approved exception | tokenscope-web:O15, tokenscope-web:O16 | tokenscope-web:O15, tokenscope-web:O16 (ultimately owner: tokenscope:O23); reassessed 2026-12-18: O09 is satisfied in its synthetic scope, and the Web #36 sandbox (f3a9563) demonstrated TLS 1.2 and 1.3, separated keys and encrypted backup restore internally; the review still needs a production profile with a production certificate, a persistent key service and an off-host backup, none of which exists, and an independent reviewer; owner-approved exception 2026-12-18: the independent production-readiness review is waived for internal acceptance; no independent review was performed, and production assurance still needs one |
| V21 | Blocked by another task | O05, S07, O23 (activation) | tokenscope:S07 (blocked, reviewed); a real consenting pilot is activation and waits for gate B |
| V23 | Completed | O19 (synthetic) | accepted by the owner for internal synthetic use: staff response (O20 exercise, response owner alone), Web recovery drill at f62e4e4, access revocation, and a validated synthetic customer notice (nothing sent); limits: no second participant, no independent review, the missing-ledger restore case was corrected in Web PR 33 (d8c9240, agent-verified) |
| V24 | Owner-approved exception | O22 | tokenscope:O22 (ultimately owner: tokenscope:O23); owner-approved exception 2026-12-18: the independent review after O22 is waived for internal acceptance; no independent review was performed |
| D01 | Completed | — | — |
| D02 | Completed | — | accepted; handoff refreshed for candidate 5a3b421 |
| D04 | Completed | — | accepted after correction |
| D06 | Completed | — | accepted after correction |
| D08 | Completed | — | — |
| D09 | Completed | — | accepted by the owner: runbook index, deployment boundary, access, isolation, retention, incident response and recovery runbooks, local alerting; internal operations only |
| D12 | Completed | — | accepted by the owner |
| D13 | Completed | — | — |
| D14 | Completed | — | — |

## tokenscope-framework

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| R08 | Completed | — | — |
| R10 | Completed | — | — |
| R11 | Completed | — | — |
| R12 | Completed | — | text corrected in Framework #36 |
| R13 | Completed | — | — |
| A02 | Completed | — | — |
| A03 | Completed | — | — |
| A04 | Completed | — | — |
| A07 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered (only a placeholder exists in the history) and no original requirement is claimed satisfied; Framework PR 49 adds docs/specifications/evidence-classes.md (one evidence-class table, five named wording conflicts, entry criteria for matrix rows) |
| E01 | Completed | — | — |
| E02 | Completed | — | — |
| E03 | Completed | — | — |
| E04 | Completed | — | — |
| E05 | Completed | — | — |
| E06 | Completed | — | — |
| E07 | Completed | — | — |
| E08 | Completed | — | — |
| E09 | Completed | — | — |
| E11 | Completed | — | — |
| E12 | Completed | — | accepted by the owner |
| E13 | Completed | — | — |
| E14 | Completed | — | — |
| E15 | Completed | — | — |
| E17 | Completed | — | — |
| E18 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered (only a placeholder exists in the history) and no original requirement is claimed satisfied; negative finding accepted as a legitimate outcome: the premise that an importer hides a mismatch did not hold; Framework PR 50 adds a regression matrix and docs/specifications/cross-runtime-import.md with no importer change |
| E20 | Completed | — | — |
| Q01 | Completed | — | — |
| Q02 | Completed | — | — |
| Q03 | Completed | — | — |
| Q04 | Completed | — | — |
| Q05 | Completed | — | — |
| Q06 | Completed | — | — |
| Q07 | Completed | — | — |
| Q08 | Completed | — | — |
| Q09 | Completed | — | — |
| Q10 | Completed | — | — |
| Q11 | Completed | — | — |
| Q12 | Completed | — | — |
| Q13 | Completed | — | — |
| Q14 | Completed | — | accepted by the owner |
| Q15 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered (only a placeholder exists in the history) and no original requirement is claimed satisfied; negative finding accepted as a legitimate outcome: no producer attaches coverage to a trace; decision: coverage stays a harness-level observation, documented in Framework docs/architecture.md (PR 50) |
| Q16 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered and no original requirement is claimed satisfied; Framework PR 52: greedy coverage ranking of 15 fixed Memo inputs picked 4 covering 1,670 locations against 1,261 for the first 4 in generation order and 1,674 for all 15; unavailable or truncated coverage keeps generation order and says so; measures location coverage on one program, not defect detection |
| Q17 | Completed | — | — |
| Q18 | Completed | — | — |
| Q19 | Completed | — | — |
| Q20 | Completed | — | — |
| Q21 | Completed | — | — |
| Q22 | Completed | — | — |
| Q23 | Completed | — | — |
| Q24 | Completed | — | accepted; local accuracy measured at Framework #41 (`d94fe37`) and extended at #44 and #45 (`8566c88`): 507 step verdicts (TP 52, FP 0, FN 0, TN 455) and 273 finding pairs (TP 52, FP 0, FN 0, TN 221) on macOS arm64, all 52 state deltas matching; Linux pass or fail observed in hosted CI (runs 50224441060 and 50230965775, which rebuilt and verified all 11 ELFs), counts are macOS only; limits: labels share specification and author with the code, expectations frozen before the engine ran, 12 of 13 invariants have a real positive, ATOM is unmeasurable because the SVM rolls back failed steps, FREEZE, CPI and HOOK rest on one defect idea and support no independence claim, escrow model only |
| Q25 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered and no original requirement is claimed satisfied; Framework PR 52: seeded, guided and stateful strategies compared with equal budgets (72 scenarios each) against labels from the fixture rule; every labeled deviation was detected by all three, with 51, 7 and 18 labeled deviations respectively and 8, 13 and 11 invariants reached; fixtures/evaluation/strategy-comparison.tsv; it does not rank the strategies for finding unknown defects and covers the owned escrows only |
| X01 | Completed | — | — |
| X02 | Completed | — | — |
| X03 | Completed | — | — |
| X04 | Completed | — | — |
| X05 | Completed | — | — |
| X06 | Completed | — | accepted by the owner |
| X07 | Completed | — | — |
| X08 | Completed | — | — |
| X09 | Completed | — | — |
| X10 | Completed | — | — |
| X11 | Completed | — | — |
| X12 | Completed | — | — |
| X13 | Completed | — | — |
| X14 | Completed | — | — |
| X15 | Completed | — | — |
| X16 | Completed | — | — |
| X17 | Completed | — | — |
| X18 | Completed | — | — |
| X19 | Completed | — | — |
| X20 | Completed | — | — |
| X21 | Completed | — | — |
| X22 | Completed | — | — |
| X23 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered and no original requirement is claimed satisfied; Framework PR 51: a ConfidentialTransferMint builder and decoders for the mint and account public configuration; absent is decided from the extension list and undecodable data is an error, never absent. The confidential account fixture is synthetic because configuring an account needs a zero-knowledge proof, which stays out of scope |
| X24 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered and no original requirement is claimed satisfied; Framework PR 51, observed on the pinned runtime: a confidential transfer fee configuration without both the transfer fee and confidential transfer mint extensions, and confidential mint-burn without the confidential transfer mint, are rejected with code 51; valid combinations initialize with placeholder keys and no behavior claim; permissioned burn is still rejected with code 12 |
| X25 | Completed | — | — |
| X26 | Completed | — | — |
| X27 | Completed | — | — |
| S01 | Completed | — | — |
| S02 | Completed | — | — |
| S03 | Engineering accepted | — | no customer-defined economic model; reconciled 2026-12-18: the generic economic-model declaration and synthetic controls (Framework #46) are accepted; remaining external: a customer-defined economic model |
| S04 | Completed | — | — |
| S05 | Completed | — | — |
| S06 | Completed | — | accepted by the owner within its implemented scope: Framework #42 (1360a51), #43 (e87f33e), #44 (6766d72) and #45 (8566c88); approvals accumulate across steps per proposed transition until it executes, the executing actor counts, pending approvals are voided when the target's authority changes, and an under-approved execution is not applicable when the trace holds no approval record and a violation once it reports any; limits: approvals are observed records without a signature or approval ledger, policy and policy-version changes are not observable, issuer-policy conformity compares extension names only; agent review, no independent human review |
| S08 | Completed | — | — |
| S12 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered and no original requirement is claimed satisfied; Framework PR 51 and 53: a balance_unobservable flow kind (PR 53 fixed a regression found in Master's private verification, where the zero-filled absent side of a created or closed account was read as unobservable); the seven amount invariants treat such a flow as not applicable with a recorded reason, so it is never held; also fixed a generic check that read a missing balance flow as zero. The escrow snapshot model does not model confidential vaults |
| S13 | Completed | — | completed as an owner-approved replacement objective (2026-12-18): the original brief was never recovered (only a placeholder exists in the history) and no original requirement is claimed satisfied; Framework PR 49 and 50 add docs/specifications/runtime-keyed-assurance.md and the library function assurance_scope; no output format changes (decision); E12 is accepted |
| S14 | Completed | — | — |
| F01 | Completed | — | — |
| F02 | Completed | — | — |
| V02 | Completed | — | — |
| V06 | Completed | — | — |
| V07 | Completed | — | — |
| V10 | Completed | — | — |
| V12 | Completed | — | — |
| V13 | Completed | — | — |
| V14 | Completed | — | — |
| V15 | Completed | — | accepted by the owner |
| V20 | Completed | — | accepted; local accuracy measured at Framework #41 (`d94fe37`) and extended at #44 and #45 (`8566c88`): 507 step verdicts (TP 52, FP 0, FN 0, TN 455) and 273 finding pairs (TP 52, FP 0, FN 0, TN 221) on macOS arm64, all 52 state deltas matching; Linux pass or fail observed in hosted CI (runs 50224441060 and 50230965775, which rebuilt and verified all 11 ELFs), counts are macOS only; limits: labels share specification and author with the code, expectations frozen before the engine ran, 12 of 13 invariants have a real positive, ATOM is unmeasurable because the SVM rolls back failed steps, FREEZE, CPI and HOOK rest on one defect idea and support no independence claim, escrow model only |
| V22 | Completed | — | — |
| D03 | Completed | — | — |
| D05 | Completed | — | — |
| D10 | Completed | — | — |
| D11 | Completed | — | — |

## tokenscope-scan

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| E16 | Completed | — | — |
| X28 | Completed | — | evidence confirmed after SC02 |
| S10 | Completed | — | accepted by the owner within its synthetic-fixture scope: Scan #22 (c35571f), #24 (0ec9e29) and #25 (ada0347); compares source to binary (match, mismatch or unverifiable), checks the Framework revision against the lockfile, verifies Ed25519 release signatures against a trusted key, and applies a publisher trust lifecycle (key periods and overlap, rotation, key and release revocation with revoked keys outranking everything, supersession, expiry, fail-closed empty trust, versioned trust state); limits: all keys and releases are synthetic, so no real publisher, rebuild, attestation or revocation channel is demonstrated, backdating by a retired but unrevoked key is a documented risk, reviewer not set, no independent review |
| S11 | Completed | — | accepted by the owner within its implemented read-only monitoring scope (Scan #20, devnet evidence in Scan #21, Web's agent review); no independent human review. Independent human review is required before any commercial assurance claim. Hosted monitoring, delivery, scheduling, automatic retest and production readiness are not accepted. The Web follow-up (sequence tracking, "Not compared" wording) is accepted at Web #31 (`406d52e`) and closed Scan #24 and #25 (ada0347) later fixed a slot regression (a lagging node could replace a newer baseline), bounded state (256 subscriptions, 10,000 events, 64 MiB) and added synthetic delivery with per-consumer cursors; these are synthetic and local, the acceptance scope is unchanged, and the old monitor state files cannot be read by the earlier version. |
| SC01 | Completed | — | — |
| SC02 | Completed | — | accepted by the owner; adopted in M04-8 |
| SC03 | Completed | — | evidence confirmed after SC02 |
| SC04 | Completed | — | evidence confirmed after SC02 |
| SC05 | Completed | — | — |

## tokenscope-web

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| A06 | Engineering accepted | O23 (activation) | approved for internal use; merged (#25); production use waits for gate B; reconciled 2026-12-18: the customer metadata service is accepted for internal use; remaining external: production use waits for gate B |
| WEB01 | Completed | — | — |
| WEB02 | Completed | — | accepted by the owner; adopted in M04-10 |
| WEB03 | Completed | — | — |
| WEB04 | Completed | — | — |
| WEB05 | Completed | — | — |
| WEB06 | Completed | — | — |
| WEB07 | Completed | — | — |
| WEB08 | Completed | — | — |
| WEB09 | Completed | — | — |
| WEB10 | Completed | — | — |
| WEB11 | Completed | — | — |
| WEB12 | Completed | — | — |
| WEB13 | Completed | — | — |
| WEB14 | Completed | — | — |
| WEB15 | Completed | — | — |
| WEB16 | Engineering accepted | A06, O08, O09, W02 | accepted for internal synthetic development (Web #28 merged as b6bd233; not adopted); reconciled 2026-12-18 after O09 and O17 acceptance: the synthetic criteria stay accepted; what remains is W02 at production standard, O08 and O15 evidence, and O23 gate B, none of which is a Web engineering task; Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: accepted for internal synthetic use (Web #37); remaining external: W02 at production standard and gate B |
| WEB17 | Engineering accepted | WEB16, tokenscope-scan:S11, tokenscope:O18 | accepted for internal synthetic use at Web #30 (merged as d58ed88; not adopted); follow-up accepted for internal synthetic use at Web #31 (406d52e) and the sequence-handling follow-up is closed: per-engagement sequence tracking with gaps shown, conflicts refused, "Not compared" wording, agent-verified only; local events import only: no hosted monitoring, delivery or automatic retest; O23 remains; reconciled 2026-12-18 after O09 and O17 acceptance: the synthetic criteria stay accepted; what remains is W02 at production standard, O08 and O15 evidence, and O23 gate B, none of which is a Web engineering task; Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: accepted for internal synthetic use (Web #37); remaining external: W02 at production standard and gate B |
| WEB18 | Engineering accepted | WEB16 | accepted for internal synthetic use at Web #29 (merged as 4ec619a; not adopted); O23 and production requirements remain; reconciled 2026-12-18 after O09 and O17 acceptance: the synthetic criteria stay accepted; what remains is W02 at production standard, O08 and O15 evidence, and O23 gate B, none of which is a Web engineering task; Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: accepted for internal synthetic use (Web #37); remaining external: W02 at production standard and gate B |
| WEB19 | Engineering accepted | A06, O08, O09, W02 | accepted for internal synthetic use at Web #29 (merged as 4ec619a; not adopted); O23 and production requirements remain; reconciled 2026-12-18 after O09 and O17 acceptance: the synthetic criteria stay accepted; what remains is W02 at production standard, O08 and O15 evidence, and O23 gate B, none of which is a Web engineering task; Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: accepted for internal synthetic use (Web #37); remaining external: W02 at production standard and gate B |
| WEB20 | Engineering accepted | O17, W02, tokenscope:O18 | accepted for internal synthetic use at Web #29 (merged as 4ec619a; not adopted); O23 and production requirements remain; reconciled 2026-12-18 after O09 and O17 acceptance: the synthetic criteria stay accepted; what remains is W02 at production standard, O08 and O15 evidence, and O23 gate B, none of which is a Web engineering task; Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: accepted for internal synthetic use (Web #37); remaining external: W02 at production standard and gate B |
| WEB21 | Completed | — | — |
| WEB22 | Completed | — | — |
| WEB23 | Completed | — | — |
| W01 | Completed | — | — |
| W02 | Engineering accepted | O08, O09, O15, O16, O17 | accepted for internal synthetic development through Web #35 (dc8e4a9; the customer service is outside the distributed product and Web remains pinned at 9f01a08 because web.html is unchanged); it stays the gate that needs O08, O09, O15, O16 and O17 at production standard, which they are not; O09 complete in its synthetic scope; O08, O15 and O16 are the remaining gates, with O17 accepted; reconciled 2026-12-18: provider tests, lifecycle, access denial and mock UI accepted for internal use; remaining external: O08, O15 and O16 at production standard |
| O08 | Engineering accepted | A06 | accepted for internal synthetic use through Web #35 (dc8e4a9): an OIDC boundary (RS256 and ES256, nonce, linked accounts only, no organization or role claims read, missing assurance denied, staff need MFA), step-up for export, delete, membership, reviewer and subscription actions and for staff, with audited refusals; account recovery, MFA, revocation and staff and customer separation are tested with synthetic tokens; the criterion's reviewed identity provider is not met: there is no real provider, provisioning or key discovery, and no human review; the Web #36 sandbox (f3a9563) again exercised a synthetic OIDC flow, which adds no real provider; reconciled 2026-12-18: real Keycloak 26.8.3 on loopback passed discovery, PKCE with nonce, acr step-up, linked accounts only, audience, replay, expiry and key rotation (Web #41); not shown: TLS to Keycloak, a production realm, brute-force limits, a selected and reviewed provider, and revocation of tokens already issued (the adapter never asks the realm) |
| O09 | Completed | O08 (synthetic), A06 | accepted by the owner for the demonstrated internal synthetic scope at Web `dc8e4a9`: negative tests for cross-tenant access cover the monitoring collections and a restored service, on top of the AI-generated isolation evidence accepted at b5eeca5; an external sandbox verification reported by the owner (787 assertions, 431 counted HTTP requests, 16 phases, no observed failure; archive TokenScope-O09-Web35-dc8e4a9.zip, SHA-256 48fb12ea…8f82) is recorded as **agent verification by a party with prior implementation exposure**, not independent human review and not exhaustive coverage; Master did not receive the archive's contents and did not rerun the suite. Web #36 (f3a9563) reports a route matrix of every non-collection route against eight callers, concurrency and revocation races and a production-profile configuration check; that is reported by Web, **not accepted or rerun here**. Limits: no human isolation review; production use needs one |
| O15 | Engineering accepted | O09 | accepted for internal synthetic use through Web #35 (dc8e4a9): scoped, expiring downloads, revocation, integrity checks and per-file artifact key versioning with audited rotation, with access denial tested; reconciled 2026-12-18 with the Web #36 sandbox (f3a9563; 787 assertions, 431 HTTP requests; agent verification, not independent human review): verified TLS 1.2 and 1.3 protection in transit and separated keys are accepted as demonstrated internal capabilities, so the earlier statement that there is no TLS no longer holds for the sandbox; what stays open is TLS with a production certificate and platform, a persistent key service (keys still live in process memory in Web's contract, so stored files are unreadable after a restart), and human review; O09 is complete in its synthetic scope, so it no longer blocks; reconciled 2026-12-18: real OpenBao and MinIO runs on loopback and a real TLS 1.2 and 1.3 handshake (Web #38, #40); remaining external: a production certificate and platform and a production key service |
| O16 | Engineering accepted | O15, O23 (activation) | synthetic scope accepted at 983cec3 and the 30-day default retention after closure at Web #32 (f62e4e4); contractual retention, backup handling terms and the customer process wait for the reviewed terms (gate B); Web #37 (3f1a5ca) closed the remaining WEB16 to WEB20 engineering gaps (service 133 of 133, customer browser spec 12 of 12 on Chromium, scripted accessibility and keyboard checks only, no manual screen-reader pass); web.html is unchanged (digest 277a51ae…), so the Web pin stays at 9f01a08; reconciled 2026-12-18: synthetic scope and the 30-day default retention accepted; remaining external: reviewed contractual terms (gate B) |
| O17 | Completed | O09 (synthetic), O16 (synthetic) | accepted by the owner within its synthetic scope: actor, action, engagement, time and disposition recorded with identifiers only (Web #34 c1625cd and #35 dc8e4a9: audit key ids with sealed rotation epochs, an anchored ledger, bounded growth behind a sealed checkpoint); Web's service suite was rerun by Master (96 of 96 at c1625cd, 109 of 109 at dc8e4a9); limits: the default keeps the audit key beside the log, so the controls help only when the operator uses separate storage; no TLS or key service; no human review; O09 complete in its synthetic scope; Web #36 reports a production-profile check (audit head repair, key source and anchor on the readiness page) that is not accepted here |
| O19 | Engineering accepted | O16 | accepted for internal synthetic use through Web #35 (dc8e4a9): restore tested (Web #33 fail-closed when the old ledger is missing, an interrupted-restore marker, a restored-service isolation test), with internal recovery targets of one hour and one minute that are not commitments; reconciled 2026-12-18 with the Web #36 sandbox (f3a9563; 787 assertions, 431 HTTP requests; agent verification, not independent human review): encrypted backup restoration and rejection of corrupted backups are accepted as demonstrated internal capabilities; still open: approved artifacts are not recoverable after a restart without a persistent key service, there is no off-host backup, and production objectives are undecided; reconciled 2026-12-18: real recovery of records, accounts and files from MinIO with OpenBao keys on loopback (Web #39, #40); remaining external: an off-host backup and measured production objectives |
| V16 | Completed | — | — |
| D07 | Completed | — | — |
