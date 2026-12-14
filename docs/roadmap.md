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
[supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md), and [installation steps](toolchain.md).

Release acceptance requires a successful hosted CI run on the candidate commit,
a checksummed archive that passes `doctor` after extraction, and an active private
disclosure channel with a named maintainer responsible for it. The source and
archive installations passed locally. The hosted baseline retained a Linux
package and failed its dependency audit. Private vulnerability reporting is
disabled. See the [release handoff](release-candidate.md) for the evidence and
pending gates.

## Level 2 — Reusable framework

The engine verifies a standalone transfer-hook target and a generic escrow
vulnerable/control pair. Tests exercise action-to-observation correspondence,
invariant applicability, deterministic shrinking, corpus compatibility, replay
evidence, and serial/parallel equivalence. The [architecture](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/architecture.md)
and [invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md) describe the shared adapters and checks.

The synthetic share-ledger pair passes the local non-escrow acceptance checks
against real SBF. Its [acceptance tests](../crates/tokenscope-cli/src/commands/share_ledger_acceptance.rs)
use the CLI's bounded prefix generator and the shared engine, report, replay,
minimization, and corpus APIs. The [generic target guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md)
documents the verified local onboarding and spec relocation procedure. Hosted
verification of the optional instruction-location check and final integration
are pending.

### Non-escrow fixture contract

Use a test-only share ledger with two target-owned accounts that hold synthetic
`u64` counters. The `issued_shares` counter records units issued by the fixture.
The `reported_shares` counter records its reported aggregate. Both start at zero.
The fixture only modifies these counters. Each target spec exposes a plain and an
adjusted recording call with the same account layout and a small positive fixture
input. Use the existing `program_owned` setup and `u64_fields` watchers to read
both counters as `shares` flows from executed SBF account bytes.

Declare `INV-SHARE-REPORT-001` once for both registered targets through the engine
invariant registry. For a successful recording call with both observed flows,
the change in `reported_shares` must equal the change in `issued_shares`.
Require an explicit verdict for this rule on every expected recording step.
Check the issued delta against the scenario input so equal but unchanged counters
cannot satisfy the fixture test. The standalone batch `checks` field serves the
batch executor. The acceptance campaign registers the Rust invariant in the test
engine and retains that registration for replay and corpus checks, following the
[transfer-hook acceptance example](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/crates/tokenscope-core/tests/acceptance.rs).

| Case | Expected execution and property result |
| --- | --- |
| Faulty fixture, adjusted call | Successful SBF step issues the input amount and reports one extra unit. The applicable rule produces `INV-SHARE-REPORT-001`. |
| Corrected fixture, same adjusted call | Successful SBF step reports exactly the issued amount. The applicable rule is held. |
| Faulty fixture, plain call | Successful SBF step reports exactly the issued amount. The same applicable rule is held. |
| Invalid action slot | `SetupError` with no invariant findings. |

Use a fixed seed and the existing bounded prefix exploration of registered
scenarios. Include a removable plain call before the adjusted call so minimization
can demonstrate a shorter scenario with the same finding. Verify the minimized case
in a temporary corpus with the same target and property registration. Require
the schema v1 report and replay to preserve the finding ID, observed deltas,
and fixture ELF provenance. Compare repeated runs and serial/parallel campaign
artifacts for the same seed and ordered inputs. The local fixture build and
lifecycle results are recorded in the [development ledger](development-status.md#checkpoint-31--l2-a-shared-lifecycle).

### Optional SBF instruction locations

The executor's `sbf-coverage` feature can retain a bounded set of observed
program counters keyed by program ID and ELF hash. The [memo regression](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/crates/tokenscope-executor/tests/ext_memo_transfer.rs)
checks determinism, Memo v1/v2 attribution, rejected execution, truncation,
and an untraced control. The retention cap applies to the collected locations
after Mollusk allocates its transient register traces.

Guided campaigns explore scenario inputs using declared prefixes or input-space
dimensions. Observed PCs are execution evidence. The [CI workflow](../.github/workflows/ci.yml)
adds a separate feature-enabled memo test step after the default suite. Its
command passed locally and awaits a hosted run on a candidate revision.

## Original advanced items

| Item | Disposition | Evidence and remaining boundary |
|---|---|---|
| Call graph | Partial | SVM traces record observed program invocations and CPI depth. Whole-program call-graph analysis is deferred. |
| Privileges | Verified for fixtures | Local signer/writable enforcement, CPI privilege checks and atomic rollback are tested. The simulator does not perform live validator signature verification. |
| Binary verification | Partial | Campaigns record identified loaded ELF SHA-256 digests and release archives include checksums. Source-to-deployed binary attestation is deferred. |
| Upgrade authority | Partial | Scan reports decode supported loader upgrade authority metadata. Replay across upgrade histories is deferred. |
| Compute regressions | Partial | Traces retain compute usage and a [local benchmark](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/benchmarks.md) records runtime and memory. An enforced regression budget awaits repeatable runner baselines. |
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
