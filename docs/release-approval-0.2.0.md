# 0.2.0 release approval package

Planning revision TS-R2-7CB93BB6-P01. Candidate `5a3b421a046dde861898eac5365467e1f5073d92`. **Approved by Ayush Verma on 2026-12-17, B3 cleared and published.** [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0)
Evidence: [release handoff](release-candidate.md#qualification-candidate-020).

| Asset | SHA-256 |
| --- | --- |
| `tokenscope-linux-x86_64.tar.gz` | `6a69d7bd314c386ad92429dd35feb7271fba2641de0489fdbf80cd25fa25e03e` |
| `tokenscope-darwin-arm64.tar.gz` | `d84a6c2c04f8e209d6b3fd22b518c93801eee1270bcb6f93547693a1b2340b54` |

## Owner self-verification

Recorded 2026-12-17 from Ayush Verma (GitHub `integral-830`), who built and merged the candidate
and is its designated approver:

> I have verified the candidate myself. Proceed without requiring an external verifier for the
> initial 0.2.0 release.

**This is self-verification, not independent verification.** The statement gives no platform,
machine, environment, command output or receipt, and none is recorded or implied here.

## Exception: independent verification (R19, V11)

| Field | Record |
| --- | --- |
| Authorized by | Ayush Verma: "I authorize a candidate-specific exception to the independent verification requirement for 5a3b421." |
| Criterion | R19 clean independent installation and V11 independent confirmation |
| Scope | Candidate `5a3b421a046dde861898eac5365467e1f5073d92` and the two archives above, only |
| State of the criterion | **Not met.** Excepted, not satisfied |
| Residual risk | A defect that shows only on a clean machine or to another reader could ship unnoticed. Checksums, SBOM and provenance have no independent confirmation |
| Who carries it | Ayush Verma |
| Expiry | 2027-03-15, or when the candidate changes, whichever is first |
| Follow-up owner | Product maintainer |

Every future release needs its own decision. The [checklist](security/independent-verification.md)
and the requirement are unchanged.

## Dependency dispositions for this release

**Accepted** by the approval below. Owner: Ayush Verma. Each expires 2027-03-15 and is
reassessed at any lock or toolchain change. Details: [register](dependency-review.md#unresolved-advisory-register).

| Advisory | Disposition |
| --- | --- |
| `RUSTSEC-2026-0620`, `curve25519-dalek` 4.1.3 | Accepted: stable builds do not select the affected backend; no compatible fix |
| `RUSTSEC-2026-0387`, `crypto-bigint` 0.5.5 | Accepted: the host holds no signing secret on this path; no compatible fix |
| `RUSTSEC-2025-0141` `bincode`, `2024-0388` `derivative`, `2025-0161` `libsecp256k1`, `2024-0436` `paste` | Accepted as unmaintained, tracked upstream |

## Residual risks

**Accepted** by the approval below: the [documented list](release-candidate.md#residual-risks),
including **one held position for `INV-AUTH-001`** and three for `INV-ATOM-001`, the
[capture limits](release-candidate.md#explicit-limitations), and the exception above. The property
scope is [unchanged](security/rg1-regression-cases.md).

## Blockers and governance decisions

| # | State |
| --- | --- |
| B1 | **Cleared:** approved, subject to B3 |
| B2 | **Cleared for this release:** publish these archives, checksums, SBOMs and provenance files as a prerelease under `v0.2.0`. Not the evaluation source archive or private approval records. C02 and C03 stay open |
| B3 | **Cleared** 2026-12-17: reporting enabled, Ayush Verma designated, who stated "I confirm that vulnerability reporting notifications reach me. B3 is cleared." |
| B4 | **Waived** for this candidate: R20, because the component repositories stay public. C04 and C06 stay open |

Not blocking: repository rules (C08), secret scanning and push protection, service terms (O23),
signing for later releases.

## Approval record

| Field | Entry |
| --- | --- |
| Approver and date | Ayush Verma, 2026-12-17 |
| Statement | "I approve candidate 5a3b421a046dde861898eac5365467e1f5073d92 for the initial TokenScope 0.2.0 release, subject to clearing B3." |
| Dependency dispositions and residual risks | Accepted; exceptions expire 2027-03-15 |
| Unsigned provenance | Accepted for this release only |
| R19/V11 | Exception retained. Independent verification is not passed |
| R20 | Waived for this candidate |
| Publication | Early evaluation prerelease `v0.2.0` on exactly this revision, after B3. `v0.1.0` unchanged |

## Publication receipt

Published 2026-12-17: [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0), marked prerelease, tag on `5a3b421a046dde861898eac5365467e1f5073d92`. Twelve assets: two archives with
their SBOM and provenance files and a checksum for each. Every uploaded digest matched the approved
file. `v0.1.0` is unchanged. No build or workflow ran. The changelog inside the tag still reads
"in qualification, not released".

## Rollback

[As documented](release-candidate.md#rollback). After publication, mark the release as withdrawn
and add notes; do not move or reuse the tag.
