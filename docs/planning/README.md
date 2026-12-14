# TokenScope execution plan

Revision **TS-R2-7CB93BB6-P01** covers the four-repository R2 checklist. Its task register freezes 246 IDs against source SHA-256 `7cb93bb6d8a33ba108ea705e03cafbd9d003621e0eae0a9497a22852520021d9`. The owner approves implementation separately for each bounded slice.

| Repository and execution plan | Verified main | IDs | Scheduled cards | Batches |
| --- | --- | ---: | ---: | ---: |
| [tokenscope](repositories/tokenscope.md) | [99339396](https://github.com/Zerovant-Labs/tokenscope/commit/99339396d79cbbe2601b8a92f0a85b234a34a6ac) | 99 | 74 | 34 |
| [tokenscope-framework](repositories/tokenscope-framework.md) | [e3e7ebfe](https://github.com/Zerovant-Labs/tokenscope-framework/commit/e3e7ebfea92b641f6022a867dc7e0bd819cb0a27) | 104 | 60 | 25 |
| [tokenscope-scan](repositories/tokenscope-scan.md) | [52e6d1d4](https://github.com/Zerovant-Labs/tokenscope-scan/commit/52e6d1d44b71eae9c197960a81f383e6d0fdb812) | 9 | 9 | 7 |
| [tokenscope-web](repositories/tokenscope-web.md) | [30b4ca13](https://github.com/Zerovant-Labs/tokenscope-web/commit/30b4ca1334ba659ae47a0c058b00219bfd1c160a) | 34 | 34 | 15 |
| Total | | 246 | 177 | 81 |

The [task register](registry.json) owns assignments, priority, checklist status, exact file claims and acceptance. The [dependency graph](dependencies.tsv) contains all 340 original prerequisites, including 73 cross-repository handoffs. The [contract catalog](contracts.md) defines interface versions and ownership. The [operator runbook](operator.md) and [dispatch schedule](schedule.md) translate the graph into bounded work. The [verification matrix](verification.md) identifies the required evidence and who accepts it. Distributed repository views carry this revision and link back to this master.

The register preserves 47 historical completions, two accepted PR #14 evidence records, nine owner decisions, nine deferred items, one research-dependent hold and one recurring M04 adoption gate outside the 177 scheduled cards. Verification, architecture, documentation and operational acceptance are identified separately from delivery. “Scheduled” means an assigned packet that becomes eligible after its prerequisites, required consent and owner authorization. Only accepted receipts can advance a dependent card.

The [recovery validation report](validation.md) records the recovered checkpoint, lossless Markdown repair, static acceptance and deliberately skipped execution checks.

## Migration and closure baseline

The original migration accounted for all 290 tracked paths and all 12 crates, with 302 Framework, 24 Scan and 47 product default Rust tests, nine overlapping opt-in executions and 65 release checks. Credit the recorded results at their named revisions. [Migration ledger](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md)

PR #14 merged at `99339396d79cbbe2601b8a92f0a85b234a34a6ac`. GitHub's comparison with reviewed head `76e8cb75b6e159040d23b844db426ff097d8ff18` has an empty file diff. The merged policy, Docker verification and credential-free offline host build discharge C01 and the evidence adoption recorded here for C10. The independent source archive verification covers the archive, its 20,085 file checksums and the retained licenses. Product support commitments, durable anonymous publication, full offline fixture qualification and real private authentication retain their own gates. [PR #14](https://github.com/Zerovant-Labs/tokenscope/pull/14) · [Merged closure evidence](https://github.com/Zerovant-Labs/tokenscope/blob/99339396d79cbbe2601b8a92f0a85b234a34a6ac/docs/post-migration-closure.md) · [Main closure run](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114222)

## Decisions still with owners

| ID | Decision and receipt |
| --- | --- |
| R05 | Select and authorize a versioned product release after the release, disclosure and install gates. |
| R06 | Confirm the private disclosure channel, monitoring responsibility and response owner. |
| O07 | Approve the response/disclosure policy after R06. |
| C02 | Approve the evaluation source boundary, license obligations and retention. |
| C03 | Select a durable anonymous location, authorize distribution and verify anonymous retrieval after C01/C02. |
| C05 | Select the private integration environment and provision the scoped GitHub App. |
| C07 | Decide on a visibility change only after C03, C04 and C06 succeed and rollback is available. |
| C08 | Select maintainers, review and branch rules for the four repositories. |
| O23 | Approve the service, privacy and assessment terms through the appropriate professional review. |

Separate decisions apply to any real engagement, private evidence, hosted activation, or deferred research brief. Public packets carry sanitized requirements. Reserved IDs preserve ownership and prerequisites, with restricted detail retained by the owner.
