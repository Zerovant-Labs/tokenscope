# TokenScope roadmap

The [development ledger](development-status.md) records commands, results, and
the baseline for each milestone. The Level 1 and Level 2 local evidence is
historical and predates the component migration. The latest verified product is [`59def88`](https://github.com/Zerovant-Labs/tokenscope/commit/59def88a9552f79d7200adcc08abc4f9b557f238), version
`0.2.0`, in qualification. No release is published. The private disclosure route is still
unconfirmed. The [release handoff](release-candidate.md) separates current, historical and
planned evidence.

## Level 1 — Developer utility

The supported escrow campaigns and registered generic batches run on the pinned
Mollusk SVM. Local checks cover the fee-accounting failure and corrected control,
CLI and TUI output, web batch states, JSON/JUnit/SARIF reporting, replay comparison,
and corpus regressions. See the [artifact formats](../FORMAT.md),
[supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md), and [installation steps](toolchain.md).

Release acceptance requires a successful hosted CI run on the candidate commit,
a checksummed archive that passes `doctor` after extraction, and an active private
disclosure channel with a named maintainer responsible for it. The source and
archive installations passed locally at the historical candidate `a6a52e0`.
At the current verified product `59def88`, hosted CI passed, including the dependency
audit under conditional exceptions, and its job verified a Linux x86-64 archive and
ran `doctor` after extraction. No candidate is nominated or published. Private
vulnerability reporting remains disabled, so the disclosure condition is not
met. See the [release handoff](release-candidate.md) for the evidence and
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
documents the verified local onboarding and spec relocation procedure. The
share-ledger acceptance tests run in product CI, and they passed at `8d5dbb2`.
The optional instruction-location check runs in Framework CI, as described
below.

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
dimensions. Observed PCs are execution evidence. Framework's [CI workflow](https://github.com/Zerovant-Labs/tokenscope-framework/blob/23cb3df2979ba32e4228f3223f372510533dfd6b/.github/workflows/ci.yml)
at the pinned revision adds a separate feature-enabled memo test step. Its
[hosted run](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49261657804) passed. The product CI does not run this step.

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
