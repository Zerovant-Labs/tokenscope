# 0.2.0 release approval package

Planning revision TS-R2-7CB93BB6-P01. Candidate `5a3b421a046dde861898eac5365467e1f5073d92`. **Not yet approved or published.**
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

Proposed for acceptance with the approval below. Owner: Ayush Verma. Each expires 2027-03-15 and is
reassessed at any lock or toolchain change. Details: [register](dependency-review.md#unresolved-advisory-register).

| Advisory | Disposition |
| --- | --- |
| `RUSTSEC-2026-0620`, `curve25519-dalek` 4.1.3 | Accept: stable builds do not select the affected backend; no compatible fix |
| `RUSTSEC-2026-0387`, `crypto-bigint` 0.5.5 | Accept: the host holds no signing secret on this path; no compatible fix |
| `RUSTSEC-2025-0141` `bincode`, `2024-0388` `derivative`, `2025-0161` `libsecp256k1`, `2024-0436` `paste` | Accept as unmaintained, tracked upstream |

## Residual risks

Proposed for acceptance with the approval: the [documented list](release-candidate.md#residual-risks),
including **one held position for `INV-AUTH-001`** and three for `INV-ATOM-001`, the
[capture limits](release-candidate.md#explicit-limitations), and the exception above. The property
scope is [unchanged](security/rg1-regression-cases.md).

## Blockers and governance decisions

| # | Blocks release | What is needed |
| --- | --- | --- |
| B1 | Yes | The approval record below |
| B2 | Yes | Authority to publish and durably distribute the two archives, built from exactly the pinned revisions (C02, C03). Earlier approvals were for evaluation only |
| B3 | Yes | Private vulnerability reporting is disabled (R06, O07). Enable it and name who is notified, or waive that condition for `0.2.0` |
| B4 | Yes | R20, a listed prerequisite of release (R05), depends on the private CI work C04 and C06. Waive it for `0.2.0` while components stay public, or complete it |

Not blocking: repository rules (C08), secret scanning and push protection, service terms (O23),
signing for later releases.

## Approval record (approver completes)

| Field | Entry |
| --- | --- |
| Decision | approved / returned / rejected |
| Dependency dispositions and residual risks above | accepted / not accepted |
| Unsigned provenance for `0.2.0` | accepted / not accepted |
| B2: publish these archives under tag `v0.2.0` | authorized / not authorized |
| B3 | enabled, notified person: / waived |
| B4 | waived / not waived |
| Approver and date | Ayush Verma, |

## Publication step (run only after approval)

From the folder `publish-0.2.0-5a3b421`, after `shasum -a 256 -c SHA256SUMS`:

```sh
gh release create v0.2.0 --repo Zerovant-Labs/tokenscope --target 5a3b421a046dde861898eac5365467e1f5073d92 \
  --title "TokenScope 0.2.0" --notes-file RELEASE_NOTES.md tokenscope-*
```

It creates the tag `v0.2.0` and leaves `v0.1.0` alone. The changelog inside that tag still reads
"in qualification, not released"; changing it would need a new candidate.

## Rollback

[As documented](release-candidate.md#rollback). After publication, mark the release as withdrawn
and add notes; do not move or reuse the tag.
