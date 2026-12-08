# TokenScope roadmap

The [development ledger](development-status.md) records commands, results, and
the baseline for each milestone. The newest release changes have local evidence.
GitHub Actions has yet to run on those changes, and the disclosure route requires
maintainer verification.

## Level 1 — Developer utility

The supported escrow campaigns and registered generic batches run on the pinned
Mollusk SVM. Local checks cover the fee-accounting failure and corrected control,
CLI and TUI output, web batch states, JSON/JUnit/SARIF reporting, replay comparison,
and corpus regressions. See the [artifact formats](../FORMAT.md),
[supported extensions](supported-extensions.md), and [installation steps](toolchain.md).

Release acceptance requires a successful hosted CI run on the candidate commit,
a checksummed archive that passes `doctor` after extraction, and an active private
disclosure channel with a named maintainer responsible for it. The archive and
source installation passed locally. The most recent observed hosted CI failed in
its audit job on an older commit. The audit log was inaccessible. The
[security policy](../SECURITY.md) records the owner-controlled reporting gate.

## Level 2 — Reusable framework

The engine verifies a standalone transfer-hook target and a generic escrow
vulnerable/control pair. Tests exercise action-to-observation correspondence,
invariant applicability, deterministic shrinking, corpus compatibility, replay
evidence, and serial/parallel equivalence. The [architecture](architecture.md)
and [invariant catalog](invariants.md) describe the shared adapters and checks.

The remaining gate is a distinct non-escrow vulnerable/control pair with a
declared economic or security property. Both versions should complete seeded
generation, real execution, property checks, reporting and deterministic replay
through the existing engine. The vulnerable version must produce the expected
finding, and the control must satisfy the same applicable property. TokenScope
requires the property to be declared for the target.

## Original advanced items

| Item | Disposition | Evidence and remaining boundary |
|---|---|---|
| Call graph | Partial | SVM traces record observed program invocations and CPI depth. Whole-program call-graph analysis is deferred. |
| Privileges | Verified for fixtures | Local signer/writable enforcement, CPI privilege checks and atomic rollback are tested. The simulator does not perform live validator signature verification. |
| Binary verification | Partial | Campaigns record identified loaded ELF SHA-256 digests and release archives include checksums. Source-to-deployed binary attestation is deferred. |
| Upgrade authority | Partial | Scan reports decode supported loader upgrade authority metadata. Replay across upgrade histories is deferred. |
| Compute regressions | Partial | Traces retain compute usage and a [local benchmark](benchmarks.md) records runtime and memory. An enforced regression budget awaits repeatable runner baselines. |
| Historical runtime | Deferred | Verification uses one pinned runtime and dependency graph. Historical replay needs pinned feature sets and fixture evidence for each runtime. |
| Distributed fuzzing | Deferred | Local campaigns have bounded workers and deterministic output. Distributed scheduling and corpus synchronization remain outside the current deployment. |

## Level 3 — Compatibility infrastructure

**Documentation only.** Depends on the Level 1 and 2 gates. Candidate acceptance
requires a supported external integration to reproduce both a successful and a
rejected dynamic-account resolution case, and to report applicable checks and
runtime provenance for each. Extend the compatibility matrix as evidence
becomes available.

## Level 4 — Security research platform

**Documentation only.** Depends on verified compatibility contracts. Candidate
acceptance requires a bounded stateful multi-program campaign to reproduce the
same findings and corpus artifacts from its saved seed and environment. Report
observed coverage separately from input-space dimensions, and include a
differential control for the property under test.

## Level 5 — Ecosystem security infrastructure

**Documentation only.** Depends on reproducible research workflows and a
maintained disclosure process. Candidate acceptance requires an isolated worker
with measured resource limits, reproducible audit history, and an independently
verified external integration. Publish performance and adoption measurements
only once they have been collected.
