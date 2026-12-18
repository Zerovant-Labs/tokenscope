# Development status ledger

Status vocabulary: `UNKNOWN`, `RESEARCHED_UNVERIFIED`, `PRESENT_UNVERIFIED`, `VERIFIED`, `PARTIAL`, `MISSING`, `BLOCKED`, `SUPERSEDED`, `DEFERRED`.
Nothing is reported as verified without evidence recorded here.

## Current Level 1–2 status

- **Current.** Candidate [`5a3b421`](https://github.com/Zerovant-Labs/tokenscope/commit/5a3b421a046dde861898eac5365467e1f5073d92), version `0.2.0`, with Framework `c263de2`, Scan `67fa1ef` and Web
  `bbd298a`. Published as the early evaluation prerelease `v0.2.0`.
  Not independently verified or signed. [Release handoff](release-candidate.md) · [Decisions](release-decisions.md)
- **Level 1, historical.** Candidate `a6a52e0` passed local workspace, release,
  and macOS arm64 distribution checks before the migration. The hosted
  follow-up matched the Dalek failure and removed four host audit warnings
  with compatible lockfile updates. After migration, `8d5dbb2` was the first
  product baseline to pass hosted CI, demo and audit with pinned components.
- **Level 2, historical.** The final local candidate passed the synthetic
  share-ledger lifecycle, escrow controls, and the optional instruction-location
  regression, and the generic onboarding guide covers the verified workflows.
  The share-ledger acceptance tests passed in product CI at `8d5dbb2`.
  [Level 2 evidence](roadmap.md#level-2--reusable-framework)

## Checkpoint 49 — D02 current release evidence

| Field | Value |
|---|---|
| Baseline SHA | `8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533` |
| Working tree at start | Clean isolated worktree with the R07 commit. The primary checkout holds untracked `token-AGENTS.md` and `TokenScope_Repository_Work_Checklist.md`, left in place. |
| Active scope and ownership | master-release owns `docs/release-candidate.md` and this ledger. |
| Acceptance criterion | Record current hosted success and qualify the dependency audit. |
| Limits | Documentation only. No build, test, push, tag, release or setting change. The retained archive was downloaded into an isolated empty directory and checked, never executed. Aggregate token usage was unavailable. |
| Status | `VERIFIED` for the recorded hosted facts and the archive checksums. The audit passes with conditions. |

- Recorded job-level results for CI, the live demo and the SARIF workflow at `8d5dbb2`, including 47 workspace tests, 65 of 65 release checks, and `doctor` after extraction in the job.
- Downloaded the retained Linux x86-64 artifact independently. The sidecar and all six content checksums matched, and the tarball digest equals the one the migration ledger records for the cutover. The binary was not run on the macOS arm64 host.
- Qualified the dependency audit. It passes under the scoped Dalek exception and the existing `crypto-bigint` exception, with four allowed warnings. It covers only the product `Cargo.lock`, and it has no schedule. No audit step in either CI workflow at the pins covers the detached fuzz and Anchor demo locks.
- Kept every historical checkpoint unchanged. Framework and Scan work in progress was not read for adoption or changed.

## Checkpoint 48 — R07 current release handoff

| Field | Value |
|---|---|
| Baseline SHA | `8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533` |
| Working tree at start | Clean isolated worktree. The primary checkout holds untracked `token-AGENTS.md` and `TokenScope_Repository_Work_Checklist.md`, left in place. |
| Active scope and ownership | master-release owns `docs/release-candidate.md`, `docs/roadmap.md`, this ledger, `README.md` and `SECURITY.md`. |
| Acceptance criterion | Refresh the release handoff against the recorded baseline. Distinguish local verification, hosted success and actual publication. |
| Limits | Documentation only. No build, test, push, tag, release or setting change. Aggregate token usage was unavailable. |
| Status | `VERIFIED` by static review. Hosted facts come from GitHub at the dates recorded in the handoff. |

- Reorganized the release handoff into current candidate evidence, historical verification, planned capabilities and publication. Kept the original candidate paragraph, draft notes, macOS arm64 procedure and the 2026-12-09 hosted table, each labelled historical or superseded. Kept the headings that other documents link to.
- Recorded the pinned inputs from `integration/components.toml`. Recorded the hosted runs on `main` at `8d5dbb2` and that the Docker and evaluation evidence at `9933939` applies by identical inputs, with only `docs/` files changed between the two.
- Recorded that GitHub lists no release, that a `v0.1.0` tag from 2026-11-21 predates every revision in the handoff, and that private vulnerability reporting was still disabled on 2026-12-15. Selecting the version, tag and revision stays a maintainer decision.
- Updated the roadmap, README and security policy to the same record. Preserved the Level 3–5 documentation-only gates and every historical checkpoint.
- Did not run the local build or tests, and did not adopt any Framework or Scan change. Both continue independent development.

## Checkpoint 47 — L1-A approved stable host audit exception

| Field | Value |
|---|---|
| Baseline SHA | `54eb854cb4067a74cc04ce14dea493262b2b49d0` |
| Working tree at start | Prior audit-triage edits in `docs/dependency-review.md` and this ledger. Untracked `token-AGENTS.md`. |
| Active scope and ownership | The maintainer approved the temporary stable-only Dalek exception. Lead owns the host audit step in `.github/workflows/ci.yml`, the dependency review, and this checkpoint. |
| Acceptance criterion | Apply `RUSTSEC-2026-0620` only when the host audit covers the pinned stable compiler and Dalek 4.1.3. Verify the default and out-of-scope paths, fixture audits, and visibility of allowed warnings. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Preserve the default policy, runtime, and lockfiles. No push or publication. |
| Status | `VERIFIED` locally for the approved exception. Hosted verification awaits the updated workflow. |

- Applied the maintainer-approved temporary exception only in the stable host audit step. The guard requires the declared and active Rust 1.99.0 toolchain, a single crates.io Dalek 4.1.3 entry, and no detected compiler overrides. The fallback invokes the default audit. [Scoped workflow](../.github/workflows/ci.yml) · [Rationale and removal condition](dependency-review.md#dependency-audit)
- Wrote a guard check that first failed against the previous workflow. The updated shell step passed 21 cases for exact matches, version and source changes, compiler overrides, nightly, and exit-code propagation. Fresh review identified two Cargo wrapper environment variables, which are now covered. Verified YAML, shell syntax, and the three unchanged fixture commands.
- Executed the exact host and fixture steps locally with `cargo-audit` 0.23.0 and cached RustSec revision `94bf588`. The scoped host audit exited 0 and emitted all four maintenance warnings. The default host audit and strict detached fuzz and Anchor audits retained the Dalek finding and exited 1. The three fixture audits passed. With the historical pre-update host lock, the scoped audit still exited 1 on all three unrelated JSON advisories.
- Verified the other CI jobs, audit configuration, compiler pin, and lockfiles match the baseline. Checked 17 relative links and historical headings before closing the checkpoint. `git diff --check` passed. Aggregate token usage was unavailable.
- **Next slice.** Push the verified CI change with authorization and check its hosted result.

## Checkpoint 46 — L1-A remaining audit warnings

| Field | Value |
|---|---|
| Baseline SHA | `54eb854cb4067a74cc04ce14dea493262b2b49d0` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead checks the four remaining host audit warnings, owns any compatible lockfile updates, and records dependency ownership and dispositions in the dependency review and this checkpoint. |
| Acceptance criterion | Confirm the hosted failure and current warning set. Apply and verify any compatible remediation. Identify the dependency owners and remaining blockers for the other findings. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Preserve audit coverage and the pinned runtime unless a compatible fix is verified. No push or publication. |
| Status | `BLOCKED` — four allowed warnings have no compatible remediation in the pinned graph. Dalek remains the CI failure. |

- GitHub `main` resolves to `94581cd`. The [hosted lint and test jobs](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48292450017) passed. The audit job failed on one Dalek advisory. The local lockfile refresh in checkpoint 44 removed four of the eight hosted warnings. At `54eb854`, all lockfiles and audit settings still match the audited refresh.
- Locked inverse `cargo tree` and all three inspected lockfiles identify the four remaining warnings as transitive. `solana-syscalls` owns `libsecp256k1`, Arkworks owns `derivative` and `paste`, and Mollusk and several Solana crates own `bincode`. Verified that all four RustSec entries are unmaintained-package notices with no patched release. [Dependency ownership](dependency-review.md#remaining-transitive-warnings)
- `cargo update --dry-run --offline -p solana-poseidon@4.0.0 --precise 5.0.1` exited 101 because pinned syscalls require Poseidon `^4.0.0`. `cargo update --dry-run --offline -p solana-syscalls@4.3.2 --precise 4.5.0` exited 101 because the pinned BPF loader requires syscalls `=4.3.2`. Checked published dependency metadata to distinguish runtime migrations from patch upgrades. Only documentation changed.
- Verified 14 relative links, historical anchors, and `git diff --check` for the warning review.
- **Next slice.** Resolve the maintainer disposition for the Dalek failure before candidate verification.

## Checkpoint 45 — L1-A Dalek release disposition

| Field | Value |
|---|---|
| Baseline SHA | `c8f940af0d4f63e8fd378db50ec83253ee3f82f7` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns the Dalek resolution evidence in `docs/dependency-review.md`, the build guidance in `fuzz/README.md`, and this checkpoint. Check published dependencies, the pinned graph, and supported build applicability. |
| Acceptance criterion | Identify and verify a compatible patched resolution or document the specific remaining maintainer decision. Evaluate stable distribution and optional nightly builds separately. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. No forced runtime migration, audit exception without a maintainer decision, push, or publication. |
| Status | `BLOCKED` — no compatible patched resolution in the checked graph. Stable-build applicability is verified. A maintainer decision is pending. |

- `cargo update --dry-run --offline -p curve25519-dalek@4.1.3 --precise 5.1.0` exited 101 because `solana-address` 2.9.0 requires `^4.1.3`. Locked inverse trees confirmed `solana-curve25519` 4.0.1 remains in host and engine-enabled fuzz. The Anchor tree has separate 4.x consumers.
- Registry metadata shows `solana-address` 2.9.1 removes that edge. `solana-curve25519` 4.0.1 still pins the 4.x major under `solana-syscalls` 4.5.0. `mollusk-svm` 0.18.1 can select that syscall crate, so the upgrade alone leaves Dalek unresolved. [Dependency resolution and applicability](dependency-review.md#dependency-audit)
- Confirmed the `cfg(nightly)` guard in the installed Dalek 4.1.3 backend and the stable compiler installed by hosted CI. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) documents stable and serial-backend workarounds. Updated the optional [engine fuzz guidance](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/fuzz/README.md#running). `cargo test --locked --offline -p tokenscope-executor --test ext_transfer_hook` passed all 10 tests on stable macOS arm64. The test checks normal runtime and PDA behavior. Backend applicability on x86-64 comes from the source guard and advisory.
- Checked the [hosted CI run](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48292450017) at `94581cd`. The stable lint and test jobs passed. The audit job failed on Dalek. Reused the audit recorded for the updated locks in checkpoint 44. Audit configuration, build pins, and lockfiles are unchanged in this slice.
- Verified 15 relative links, preserved historical heading anchors, and passed `git diff --check`. Aggregate token usage was unavailable.
- **Next slice.** Apply the maintainer-approved Dalek disposition and verify the resulting release candidate.

## Checkpoint 44 — L1-A hosted audit follow-up

| Field | Value |
|---|---|
| Baseline SHA | `94581cd4cf53adbbe01d384b439bd82e298eb39c` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead reruns the host audit and checks compatible updates in the host and detached locks. Lead owns affected lockfiles, the dependency review, and this checkpoint. |
| Acceptance criterion | Compare the hosted and local findings. Verify any compatible lockfile updates with focused checks and report any remaining advisory and warning dispositions. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Preserve the pinned runtime and audit policy. No push or publication. |
| Status | `PARTIAL` — compatible patch updates verified locally. Dalek remains the blocking advisory. |

- Confirmed the [hosted audit failure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48292450017/job/148263159382) at `94581cd`. Ran `cargo audit` with the current index and RustSec database revision [`94bf588`](https://github.com/RustSec/advisory-db/commit/94bf588e60c2b4779286058de56a44d65725d6ec). The initial local result matched the hosted job with exit 1, one vulnerability, and eight warnings.
- Updated `rustix` to 1.1.6 in the host lock and the three Serde crates to 1.0.230 in the host, fuzz, and Anchor locks. The refreshed registry audit surfaced additional yanked `pin-project-lite` and `sha2` versions in the Anchor lock. Updated them to 0.2.19 and 0.11.3 respectively. Kept the existing dependency selections for other packages, including the Windows edges. [Dependency dispositions](dependency-review.md#hosted-audit-follow-up)
- `cargo test --locked -p tokenscope-model -p tokenscope-report -p tokenscope-tui --lib` passed 43 model and report tests and built the TUI library. Locked `cargo tree` verified the updated detached graphs. The three updated locks still exit 1 on Dalek. The host and fuzz warn on four unmaintained packages, and the Anchor demo also warns on `ansi_term`. The host `rustix` warning and the updated locks' yanked-version warnings are gone.
- The pinned host and fuzz Solana dependencies require Dalek `^4.1.3`. Detached Anchor dependencies also require 4.x. RustSec's patched range starts at 5.1.0. The audit policy is unchanged. [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)
- **Next slice.** Record the maintainer's Dalek disposition and verify the resulting release candidate.

## Checkpoint 43 — GATE final integration verification

| Field | Value |
|---|---|
| Candidate SHA | `a6a52e0bd48b0c24610994a31932bde9c3dbd05b` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead runs one coordinated verification of the local candidate and owns this checkpoint and the release handoff. Reuse existing scripts, pinned tools, lockfiles, and fixture controls. |
| Acceptance criterion | Record the fixture build, formatting, lint, workspace tests, optional SBF regression, release and install checks, audit results, and hosted workflow evidence for this SHA. Report external release gates separately. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Test owned fixtures locally. No push, remote settings changes, deployment, or publication. |
| Status | `PARTIAL` — local functional and distribution checks verified. Audit, hosted, and disclosure gates remain open. |

- On macOS arm64, `sh scripts/build-programs.sh` built six fixture ELFs offline with `cargo-build-sbf` 4.5.0 and the specified platform-tools v1.58. `cargo fmt --all --check` and `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` passed on Rust 1.99.0. The separate Clippy check on `tokenscope-tui` and `tokenscope-cli` with `--features tokenscope-tui/fault-injection` and warnings denied passed.
- `cargo test --locked --offline --workspace` passed 373 tests with zero failures and zero ignored. The first sandboxed run stopped at a denied TCP bind to `127.0.0.1:0`. The approved rerun with local loopback access passed the same test and the rest of the workspace. This includes the original escrow fee control, the faulty and corrected share-ledger fixtures, their campaign and replay lifecycle, and corpus spec relocation. `cargo test --locked --offline -p tokenscope-executor --features sbf-coverage --test ext_memo_transfer` passed nine tests.
- `cargo build --locked --offline --release -p tokenscope-cli` succeeded and `sh scripts/release-check.sh target/release/tokenscope` passed 65 of 65 checks. The locked offline source install and extracted archive both passed `doctor`. The archive sidecar and six content checksums matched. The archive SHA-256 is `09d3719557e79755b8dd4874f21630b03648c3bddf8691297fd196efe99cb502`. [Release handoff](release-candidate.md#local-macos-arm64-distribution)
- Ran `cargo-audit` 0.23.0 with `audit --db <snapshot> --no-fetch --json --file <lockfile>` on all seven locks using [RustSec revision `94bf588`](https://github.com/RustSec/advisory-db/commit/94bf588e60c2b4779286058de56a44d65725d6ec). The host, fuzz, and Anchor locks each exited 1 on `RUSTSEC-2026-0620`, with five, four, and five warnings respectively. The other four locks exited 0 with no advisories or warnings. The source install again reported yanked `serde`, `serde_core`, and `serde_derive` 1.0.229. Lockfiles and audit policy match the candidate.
- GitHub lists no push or pull-request runs for the candidate SHA. Hosted `main` remains `1f85c6a`, private reporting is disabled, and the public release list is empty. A monitored contact is unconfirmed. Candidate Linux packaging, the hosted PTY and fuzz smoke steps, and other hosted workflows remain unverified. [Hosted gates](release-candidate.md#hosted-status-and-remaining-release-gates)
- The hosted follow-up confirmed that GitHub cannot find the candidate commit in the canonical repository. The commit lookup returned HTTP 422, both workflow queries returned zero runs, and hosted `main` still resolved to `1f85c6a`. Hosted verification requires the candidate commit to be pushed with explicit authorization. [Candidate commit lookup](https://api.github.com/repos/Zerovant-Labs/tokenscope/commits/a6a52e0bd48b0c24610994a31932bde9c3dbd05b)
- Verified the handoff against the candidate SHA, archive hash, and audit counts. Ten relative links, existing anchors, release shell syntax, and `git diff --check` passed. Aggregate token usage was unavailable.
- **Next slice.** Verify hosted workflows for the approved candidate and record the release gate dispositions.

## Checkpoint 42 — DOC persisted formats and contributor verification

| Field | Value |
|---|---|
| Baseline SHA | `32dbf56a218ac9199f9c119face429e449303b30` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `FORMAT.md`, `CONTRIBUTING.md`, and this checkpoint. Reuse schema v1 compatibility, replay, and verification evidence. |
| Acceptance criterion | Align the format reference with current serialized fields, replay and report semantics. Align contributor instructions with the pinned fixture build and CI checks. Preserve headings, file paths, and behavior. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Documentation only. No builds, workspace tests, campaigns, or remote changes. |
| Status | `VERIFIED` for the format and contributor references. Final integration remains pending. |

- Reconciled `FORMAT.md` with the model and CLI. Documented raw observation defaults, replay comparison, report applicability, JUnit artifact paths, and campaign and corpus exit codes. Added a current Level 1–2 summary above the historical checkpoints.
- Used `target/debug/tokenscope` to check help for six command forms and to load both checked-in cases with `corpus list`. Rendered JSON and JUnit from a temporary empty schema v1 campaign document. Verified exit 2 for conflicting `--config` and `--jobs`, a missing scenario in the comparison campaign, and an unsupported campaign version. Reused recorded replay, reporting, and execution evidence for the remaining behaviors.
- Matched all five contributor commands to the checked-in CI workflow, including the opt-in SBF instruction-location regression. Both shell blocks passed `sh -n`, the run configuration example parsed as JSON, and `git diff --check` passed. Preserved 17 reference anchors and verified 16 relative links. No builds, workspace tests, or SBF executions ran in this slice. Aggregate token usage was unavailable.
- **Next slice.** GATE run the final integration verification for the local candidate and record the hosted verification and release disposition.

## Checkpoint 41 — DOC invariant and extension references

| Field | Value |
|---|---|
| Baseline SHA | `a47e1be61bc71955fd2466db02748d2fce765bae` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `docs/invariants.md`, `docs/supported-extensions.md`, and this checkpoint. Reuse the registered target, applicability, and extension verification evidence. |
| Acceptance criterion | Match the default and optional invariant sets, applicability, and supported execution modes to code. Preserve existing reference anchors and scope the extension matrix to tested behavior and explicit limitations. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Documentation only. No builds, workspace tests, new campaigns, or remote changes. |
| Status | `VERIFIED` for the two technical references. |

- [Invariant reference](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/docs/invariants.md) now covers per-step applicability, generic observation predicates, separate registration of `INV-PRIV-001`, and the difference between campaign, batch, and AutoScan checks. Compared the six core and 13 extended IDs with `catalog()` and `extended_catalog()` and the output of `target/debug/tokenscope inspect --target demo-escrow-corrected` with and without `--extended`. Confirmed `--extended` in `--help` for all seven documented entry points.
- [Extension matrix](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/docs/supported-extensions.md) references executable tests for 12 categories and records the scope of the pinned Token-2022 ELF. Verified the two package versions against `Cargo.lock` and the ELF fingerprint against the recorded `doctor` evidence. Fresh review checked that the MemoTransfer composition regression supports direct transfer success and rejected forwarded CPI with a top-level memo. The same-height memo CPI case stays outside that claim.
- Preserved 32 existing heading anchors and verified 34 relative links. `git diff --check` passed. Used the existing CLI binary for catalog and help inspection. No builds or new tests ran. Aggregate token usage was unavailable.
- **Next slice.** DOC reconcile persisted formats and contributor verification instructions.

## Checkpoint 40 — DOC repository metadata and security references

| Field | Value |
|---|---|
| Baseline SHA | `0f44edcb8f7a7f4cf715929d2255ce2313091551` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `Cargo.toml`, `SECURITY.md`, `docs/threat-model.md`, `docs/dependency-review.md`, and this checkpoint. Preserve historical attribution and the current disclosure and audit policy. |
| Acceptance criterion | Confirm the canonical GitHub identity and private reporting status, verify the metadata-only manifest change, and align the public security references with checked-in runtime scope and recorded audit evidence. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Documentation and repository metadata only. No workspace build or tests, remote settings changes, publication, or disclosure. |
| Status | `VERIFIED` for the metadata and documentation. Private reporting and confirmation of a monitored contact remain release gates. |

- Confirmed the canonical public repository as `Zerovant-Labs/tokenscope`. Changed only `[workspace.package].repository` in `Cargo.toml`. `cargo metadata --locked --offline --no-deps --format-version 1` parsed 12 members. The member manifests retain their current metadata inheritance, and the local remotes retain their configuration. The current SARIF URI already uses the canonical repository. [Cargo workspace metadata](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-package-table)
- GitHub returned `enabled: false` for private vulnerability reporting on 2026-12-09. `SECURITY.md` records the existing contact-request route and the requirement to confirm a monitored private contact. [GitHub API status](https://api.github.com/repos/Zerovant-Labs/tokenscope/private-vulnerability-reporting) · [Release handoff](release-candidate.md#hosted-status-and-remaining-release-gates)
- Checked the [threat model](threat-model.md) against the local execution paths and web batch handler. Reconciled the [dependency review](dependency-review.md) with the recorded local and hosted audits, the open Dalek advisory, and the Serde source-install warnings. All seven lockfiles match their audit baselines. Cargo audit policy is unchanged.
- Preserved the historical headings in the three security documents. Verified 23 relative links and `git diff --check`. Fresh review confirmed the scope and identified a test-evidence label that was corrected. The slice used recorded verification and ran no builds, tests, or new audits. Aggregate token usage was unavailable.
- **Next slice.** DOC synchronize the invariant and supported-extension references.

## Checkpoint 39 — DOC benchmark evidence and Unreleased notes

| Field | Value |
|---|---|
| Baseline SHA | `9c5f741b564d1443a4f297a4cad2a4089471d1c5` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `docs/benchmarks.md`, the Unreleased section of `CHANGELOG.md`, and this checkpoint. Reuse the historical single-worker and T12 measurements and the checked-in implementation record. |
| Acceptance criterion | Separate the experiments with exact profiles, hardware, samples, throughput and RSS where recorded. Keep historical release entries and document delivered behavior and verification limits under Unreleased. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Documentation only. No new benchmark runs, workspace builds or tests, remote changes, or publication. |
| Status | `VERIFIED` for the benchmark and Unreleased documentation reconciliation. |

- [Benchmarks](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/docs/benchmarks.md) now separates the historical Linux VM harness runs from the T12 macOS arm64 CLI comparison. The T12 section records the dev profile, one excluded trial and three timed samples per worker count, per-child timing and RSS methodology, and local workload limits. It links the logging correction, CI workflow, and release handoff.
- Preserved all 42 measurement data rows and 18 historical benchmark anchors. Rechecked the T12 medians and throughput against the recorded samples. `sh -n` passed for both benchmark command blocks, and every used campaign flag matched `tokenscope run --help`. No benchmark was rerun for this documentation slice.
- Updated the [Unreleased changelog](../CHANGELOG.md#unreleased) with registered generic campaigns, observed and applicable evidence, opt-in workers and PCs, local fixture scope, and the dependency update. The `0.1.0` history and upstream example attribution were preserved. Verified 15 relative links and `git diff --check`. Fresh review found no blockers.
- Aggregate token usage was unavailable.
- **Next slice.** DOC reconcile canonical repository metadata and current security references.

## Checkpoint 38 — DOC toolchain and architecture guides

| Field | Value |
|---|---|
| Baseline SHA | `2555d0af6ab0d138a8f24dd094753bab72e81005` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `docs/toolchain.md`, `docs/architecture.md`, and this checkpoint. Reuse the pinned tooling, built fixtures and previously verified archive. |
| Acceptance criterion | Document the supported prerequisites, source and archive checks, crate boundaries, execution modes and runtime limits. Preserve guide paths and anchors. Verify the runnable commands and relative links. |
| Limits | 50K target tokens, 30 tool calls with 5 reserved for handoff. Documentation only. No workspace builds or tests, live RPC, remote changes, or publication. |
| Status | `VERIFIED` for the guide synchronization and macOS arm64 install and distribution check. |

- [Toolchain guide](toolchain.md) separates the pinned Rust and SBF prerequisites, fixture build, source install, and archive verification. It uses the upstream platform-tools asset list and the digest pinned by the Linux CI workflow. The documented package retains the four shipped SBF fixtures and treats the two share-ledger flavors as repository tests.
- [Architecture guide](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/docs/architecture.md) now covers all 12 host crates, campaign, generic batch/session and AutoScan entry points, registry applicability, fixture and observation boundaries, and the pinned runtime's trust limits. Preserved all nine original guide anchors and verified 28 relative links.
- Ran the guide's `cargo install --path crates/tokenscope-cli --locked --root <temp-prefix> --target-dir target` with `CARGO_NET_OFFLINE=true` and the existing fixture directory from checkpoint 34. The optimized installation and `doctor` passed. Cargo again reported yanked `serde`, `serde_core`, and `serde_derive` 1.0.229.
- Ran the documented `python3 scripts/package-release.py` invocation, extracted the macOS arm64 archive after sidecar verification, checked all six content hashes, and ran `doctor` again successfully. `sh -n` passed for the guide blocks and `scripts/build-programs.sh`, and `git diff --check` passed. The fixture outputs were reused. The Linux branch retains the checksum procedure used by the earlier hosted job.
- Workspace tests, downloads of pinned tools, and hosted candidate CI were outside this slice. Aggregate token usage was unavailable.
- **Next slice.** DOC reconcile benchmark evidence and the Unreleased changelog with delivered behavior and test scope.

## Checkpoint 37 — DOC documentation index and overview

| Field | Value |
|---|---|
| Baseline SHA | `383e5fc1fc24771c898615e94f9cbb955f0d3d77` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `README.md`, the new `docs/README.md` index, the hosted status correction in `docs/roadmap.md`, and this checkpoint. Keep canonical guide paths and preserve README section anchors through the overview restructure. |
| Acceptance criterion | Verify an accurate project overview, local quickstart, current scope and historical evidence. Link the canonical documents by audience and task. Check relative links, retained anchors, and the quickstart commands against the existing CLI. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff. Documentation only. No workspace builds or tests, remote changes, or release publication. |
| Status | `VERIFIED` for the documentation index, overview, and local quickstart. |

- Added the [documentation index](README.md) with canonical guides, verification entry points, and historical interface captures. Shortened the root [overview](../README.md) from 385 to 107 lines. It covers the three execution modes, the six core and 13 extended invariants, the separate privilege check, and result applicability. Removed unsupported timing, safety-score, and general target-coverage claims from the overview.
- Reconfirmed hosted `main` at `1f85c6a` using the GitHub repository API. The README records its verified 367 tests and 65 release checks, Linux artifact, and failed audit as historical evidence. The [roadmap](roadmap.md) points to the confirmed disclosure and candidate status. The hosted scanner landing page returned HTTP 200 to a GET request.
- Verified 23 previous README anchors and 75 relative links across the overview, index, and roadmap. Legacy heading links use [GitHub custom anchors](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#custom-anchors). Existing canonical paths and media files were preserved. Fresh review identified a source-install link mismatch. The corrected links point to the verified candidate instructions.
- Ran the README shell block from the root with the verified source-installed CLI and four staged SBF programs from checkpoint 34. `tokenscope doctor` returned `environment OK`. `tokenscope run --target demo-escrow-corrected --count 0 --out <temp-dir>` exited 0 with 14 executed, 12 pass outcomes, two execution failures, and zero invariant violations or setup errors. CLI help and `git diff --check` passed.
- Workspace checks and publication were outside this documentation slice. Aggregate token usage was unavailable.
- **Next slice.** DOC toolchain and architecture guide synchronization, including the supported build and runtime boundaries.

## Checkpoint 36 — L2-B optional SBF instruction locations

| Field | Value |
|---|---|
| Baseline SHA | `39812c7df39bcf3f485ef43f4f0b535c201e1178` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns the targeted step in `.github/workflows/ci.yml`, coverage status in `docs/roadmap.md`, and this checkpoint. Reuse the existing optional feature and executor regression. |
| Acceptance criterion | Pass the targeted regression with `sbf-coverage`, verify the default path still passes, validate the workflow, and document observed PCs and the transient trace-memory boundary. Record hosted status separately. |
| Limits | 50K target tokens, 30 tool calls with 5 reserved for handoff, no workspace builds or tests, live RPC, push, or hosted settings changes. |
| Status | `VERIFIED` locally. The targeted workflow step is wired, and hosted execution remains pending. |

- Added a feature-enabled `ext_memo_transfer` step to the existing CI test job after the default suite. It uses the job's built hook fixture and pinned toolchain. Workflow YAML parsed successfully, and comparison with the baseline confirmed that this step was the only workflow change. [GitHub Actions workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- With `CARGO_NET_OFFLINE=true`, `cargo test --locked -p tokenscope-executor --test ext_memo_transfer` passed 8 tests. The exact new CI command, `cargo test --locked -p tokenscope-executor --features sbf-coverage --test ext_memo_transfer`, passed 9 tests. The opt-in test verified deterministic PCs, Memo v1/v2 ELF attribution, rejected execution, retention truncation, and a tracing-disabled control. The temporary `SBF_TRACE_DIR` stayed empty.
- `cargo clippy --locked --offline -p tokenscope-executor --features sbf-coverage --test ext_memo_transfer -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` passed. Roadmap links resolved and fresh review found no blockers.
- [The roadmap](roadmap.md#optional-sbf-instruction-locations) records the retained-PC boundary and Mollusk's transient register-trace allocation separately from guided input-space exploration. The new step awaits an authorized candidate push and hosted run. Workspace tests were outside this slice. Aggregate token usage was unavailable.
- **Next slice.** DOC documentation index and overview navigation using the existing canonical guides.

## Checkpoint 35 — L2-B local onboarding and replay portability

| Field | Value |
|---|---|
| Baseline SHA | `986ec2f1f2d688e521e059e0271b3dd66b6c9e02` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `examples/generic-sbf/share-ledger-corrected.json`, `crates/tokenscope-cli/tests/cli.rs`, `docs/guides/generic-targets.md`, the related format link, and this checkpoint. Reuse the built test-only corrected share-ledger ELF and existing CLI entry points. |
| Acceptance criterion | Verify an explicit declarative check and report evidence on a local target, schema v1 campaign and report loading, saved-campaign replay with the matching spec, and corpus replay after spec relocation with an explicit override. Document the tested commands and the distinction between batch checks and registered campaign invariants. |
| Limits | 50K target tokens, 30 tool calls with 5 reserved for handoff, no workspace builds or tests, hosted changes, or live RPC. The optional SBF coverage check uses a separate slice. |
| Status | `VERIFIED` for local onboarding, artifact compatibility, and replay portability. Optional SBF coverage verification remains open. |

- Added the [corrected share-ledger spec](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/examples/generic-sbf/share-ledger-corrected.json) and [onboarding guide](https://github.com/Zerovant-Labs/tokenscope/blob/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835/docs/guides/generic-targets.md). The declared `SHARE-REPORT-001` batch property compared the issued and reported deltas on the adjusted call. The two successful SBF steps both issued and reported 7 shares. A modified local assertion produced an informational note and preserved the existing standalone batch exit 1.
- A seeded campaign ran the baseline and one prefix using the CLI registry. Both reports recorded `has_applicable_verdicts: false`. Schema v1 campaign and report reloaded successfully, and regenerating the report matched the saved bytes. The programmatic acceptance registry continues to supply the custom share invariant for its separate lifecycle test.
- `replay --against` returned setup exit 3 without a registered spec and matched the saved provenance, outcome, and invariant IDs with an explicit relocated spec. Corpus replay returned usage exit 2 for the missing stored spec. With the relocated override it succeeded with zero mismatches and preserved the persisted case and its ID.
- `cargo test --locked --offline -p tokenscope-cli --test cli <name> -- --exact` passed individually for `generic_share_ledger_replays_with_relocated_spec_and_corpus` and `sbf_run_reports_configured_checks_and_preserves_note_exit`. `cargo clippy --locked --offline -p tokenscope-cli --test cli -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` passed. Ran all three guide command blocks from the workspace root and verified all four relative guide links.
- Reused the existing corrected ELF, CLI registry, report and corpus behavior. Workspace tests and hosted checks were outside this slice. Aggregate token usage was unavailable.
- **Next slice.** L2-B targeted optional SBF instruction-location regression and hosted workflow wiring.

## Checkpoint 34 — L1-C disclosure and release prerequisites

| Field | Value |
|---|---|
| Baseline SHA | `616c034b619f7ce6a70c9e7ffccf37fe92871704` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns read-only hosted evidence and disclosure verification, `docs/release-candidate.md`, and this checkpoint. Reuse the existing release packaging and verification workflow. |
| Acceptance criterion | Record what GitHub confirms about private reporting and published distribution. Prepare draft release notes and a local versioned distribution when existing tooling permits it. Verify checksums and run `doctor` on the extracted archive. Identify maintainer-owned and final-candidate gates separately. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff, no workspace build or tests, publication, push, or settings changes. |
| Status | `PARTIAL` with local macOS arm64 source and archive checks verified. Hosted candidate verification, dependency disposition, and maintainer decisions remain open. |

- The public [GitHub reporting status](https://api.github.com/repos/Zerovant-Labs/tokenscope/private-vulnerability-reporting) returned `{"enabled": false}`. The [Releases API](https://api.github.com/repos/Zerovant-Labs/tokenscope/releases) returned no releases. Hosted `main` is still `1f85c6a`. Its CI retained a Linux x86-64 artifact and failed on the earlier audit. The workflow API returned no push runs for the local candidate SHA `616c034`.
- Prepared [draft release notes and the candidate handoff](release-candidate.md). The maintainer needs to enable private reporting, confirm a monitored contact, and select the release version and tag. The confirmed contact remains pending for `SECURITY.md`.
- `cargo install --path crates/tokenscope-cli --locked --offline --root target/release-candidates/0.1.0-616c034/source-install --target-dir target` installed `tokenscope 0.1.0` using Rust 1.99.0. The lock remained fixed. Cargo reported yanked `serde`, `serde_core`, and `serde_derive` at `1.0.229`. The recorded Dalek advisory disposition remains open.
- Staged the two existing pinned fixture ELFs and built the corrected escrow and forwarder with `cargo-build-sbf` 4.5.0, platform-tools v1.58, and `--locked`. `doctor` passed for the source-installed binary with the staged programs.
- `python3 scripts/package-release.py` packaged the optimized source-installed binary with the four established fixtures at `target/release-candidates/0.1.0-616c034/dist/tokenscope-darwin-arm64.tar.gz`. `shasum -a 256 -c` passed for the archive sidecar and six extracted files. `doctor` passed in the unpacked archive. Archive SHA-256 is `09d3719557e79755b8dd4874f21630b03648c3bddf8691297fd196efe99cb502`.
- Candidate files are git-ignored. Verification covered macOS arm64 distribution and the documented links and commands. Workspace tests, hosted candidate CI, setting changes and publication were outside this slice. Aggregate token usage was unavailable.
- **Next slice.** L2-B local verification of generic onboarding, explicit spec replay, and corpus portability.

## Checkpoint 33 — L1-B CLI and web result summaries

| Field | Value |
|---|---|
| Baseline SHA | `c6a00bca02f31233b2171093e6508d5597a06a4e` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `crates/tokenscope-cli/src/web.html`, `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-cli/tests/cli.rs`, `crates/tokenscope-scan/src/lib.rs` and this checkpoint. Reuse T13b note-only and scoring evidence, and fix only remaining presentation gaps. |
| Acceptance criterion | CLI and web summaries accurately represent applicable, unchecked and incomplete results plus informational notes. Preserve existing exit codes and scan scope. Exercise changed paths with targeted tests and local browser fixtures as applicable. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff, up to four code/test files, no workspace builds or tests. |
| Status | `VERIFIED` for the reviewed CLI and web summaries. |

- Reproduced two misleading browser states with local API fixtures. The AutoScan detail card said `PASSED` when no fee comparison was scored. The batch detail card claimed checked assertions held for empty, unmatched and reverted cases. Also reproduced the missing applicability reason in the CLI scan text with a failing focused test.
- AutoScan now uses the existing score applicability and severity evidence in its web cards and text output. Baseline instruction reachability is identified separately. Note-only results remain informational and non-actionable for `scan`. The batch UI and CLI distinguish configured checks from available evidence and preserve the standalone `sbf-run` exit contract, including its existing exit 1 for reported declarative notes.
- `cargo test --locked --offline -p tokenscope-scan --lib -q` passed 22 tests, including the new unscored text regression and the existing note-only eligibility test. `cargo test --locked --offline -p tokenscope-cli --test cli <name> -- --exact` passed individually for `sbf_run_reports_configured_checks_and_preserves_note_exit` and `scan_and_serve_cli_surface_and_input_validation`. The new batch CLI test used the existing corrected share-ledger ELF.
- The browser passed 11 assertions at 1280 px and 390 px with intercepted local API fixtures. Cases covered scored, unscored, skipped and note-only scans, empty and configured batches, reverts, loading, HTTP 400 recovery, and viewport fit. No JavaScript errors occurred. The only console error was the deliberately mocked HTTP 400 response. No live RPC was used.
- `cargo clippy --locked --offline -p tokenscope-scan -p tokenscope-cli --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` passed. No workspace tests or hosted CI ran. Aggregate token usage was unavailable.
- **Next slice.** L1-C verify the maintainer-owned disclosure and release prerequisites with the existing release evidence.

## Checkpoint 32 — L1-B campaign report applicability

| Field | Value |
|---|---|
| Baseline SHA | `fe4d8a7bb003332ca6a7aa3f0f36ea376be242de` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns the campaign applicability model, evidence recording at the engine boundary, report projections, and this checkpoint. The first slice covers campaign results. AutoScan and web projections use later slices as needed. |
| Acceptance criterion | A successful run with no applicable verdicts is distinct from a run with held checks and from a saved run with missing applicability evidence. Preserve schema v1 loading, legacy outcome and exit codes, and existing failure classes. |
| Limits | 50K target tokens, 30 tool calls with 5 reserved for handoff, up to four code/test files, no workspace builds or tests. |
| Status | `VERIFIED` for campaign reporting. Remaining interface and release checks are outside this slice. |

- Reproduced three different evidence states appearing as identical `pass` rows. The engine now records whether any verdict was applicable using `has_applicable_verdicts`. New trace and report fields are optional in schema v1. Saved traces that omit applicability display it as unavailable. Reports also count observed expected rejections separately.
- Text and Markdown explain each run's check status. JSON carries optional applicability and expected rejection evidence. JUnit adds detail to passing cases and preserves its existing classification counts. Legacy campaign outcomes, totals, identifiers, exit mappings, and SARIF semantics are preserved. [Format reference](../FORMAT.md#report-reportjson-schema_version-1)
- The new `campaign_report_distinguishes_unchecked_success_from_held_and_missing_evidence` acceptance test failed before the fix and passed after it. The existing real-SBF `generic_non_escrow_sbf_target_enforces_applicability_and_custom_invariants` test now asserts one expected rejection and an applicable verdict. It passed with the pinned local hook ELF.
- `cargo test --locked --offline -p tokenscope-model -p tokenscope-report -q` passed 49 tests. `cargo test --locked --offline -p tokenscope-cli --lib commands::share_ledger_acceptance -q` passed both share-ledger regressions. Both named core acceptance tests passed individually with `cargo test --locked --offline -p tokenscope-core --test acceptance <name> -- --exact`. `cargo clippy --locked --offline -p tokenscope-model -p tokenscope-core -p tokenscope-report --all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` passed.
- Fresh review found no blockers. The existing T13b AutoScan applicability and note-only behavior were reused. Workspace tests and hosted CI were outside this slice. Aggregate token usage was unavailable.
- **Next slice.** L1-B review of CLI and web result summaries for applicability and note-only behavior.

## Checkpoint 31 — L2-A shared lifecycle

| Field | Value |
|---|---|
| Baseline SHA | `dc6bc0dee7ecc7fd40a2ab7db472b978642a0995` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | Lead owns `crates/tokenscope-core/tests/acceptance.rs`, the test-only module registration in `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-cli/src/commands/share_ledger_acceptance.rs`, this checkpoint and the Level 2 status in `docs/roadmap.md`. Move the share-ledger checks to the CLI test module to exercise the existing private prefix generator. Reuse both built fixture ELFs. |
| Acceptance criterion | Confirm seeded generation and exact serial/parallel equivalence, schema v1 report and replay evidence, genuinely shorter finding-preserving minimization, corpus reopen and replay, and continued property and setup-error behavior. |
| Limits | 50K token target, 30 tool calls with 5 reserved for handoff, no workspace builds or tests. |
| Status | L2-A `VERIFIED` locally. Level 2 still requires onboarding, reproducibility and final integration checks. |

- Moved the isolated share-ledger tests into the CLI's test-only module so they exercise the exact existing prefix generator. Both registered fixtures used seed 29 and three scenarios each, with one, two and three calls. The faulty campaign recorded two passes and one `INV-SHARE-REPORT-001` finding. The corrected campaign recorded three passes. The isolated faulty plain control and invalid slot checks still pass.
- The test checked each successful step's explicit verdict, both SBF-observed share deltas, and the loaded ELF hash against the fixture file. Repeated serial runs and two-worker parallel runs produced byte-identical campaign JSON. Serial and parallel report JSON also matched for both fixtures.
- Reloaded schema v1 campaign, report and finding artifacts, preserving the finding ID, counter evidence, and ELF provenance. The replayed run matched the saved run. Minimization reduced three calls to the adjusted call. Reopening the persisted corpus and replaying it on a freshly registered engine preserved the expected violation.
- `cargo test --locked --offline -p tokenscope-cli --lib commands::share_ledger_acceptance` passed both share-ledger tests. The first full CLI library run hit a missing local escrow ELF and a denied loopback bind. Built the single existing escrow fixture required by the mocked-RPC regression with the pinned SBF tools and reran `cargo test --locked --offline -p tokenscope-cli --lib -q` with loopback access. All 7 tests passed. `cargo clippy --locked --offline -p tokenscope-cli --lib --tests -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` passed.
- Fresh review found no blockers. The two share-ledger ELFs were reused. Workspace verification, hosted CI, and aggregate token usage were outside the recorded evidence for this slice.
- **Next slice.** L1-B report result projections for runs with no applicable invariant checks.

## Checkpoint 30 — L2-A isolated fixture build

| Field | Value |
|---|---|
| Baseline SHA | `876ed9bf1494af0c6d3dc5b2819d3bd1a2cfa94a` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active scope and ownership | L2-A fixture build and focused local execution. Lead owns the test-only `programs/demo-share-ledger/Cargo.toml`, `Cargo.lock` and `src/lib.rs`, the existing SBF build script if needed, `crates/tokenscope-core/tests/acceptance.rs`, and this checkpoint. |
| Acceptance criterion | Build the faulty and corrected synthetic share-ledger ELFs with the pinned SBF toolchain. Verify issued and reported counter observations, an applicable verdict for each successful control, the expected faulty finding, and an invalid action setup error. |
| Limits | 50K target tokens, 30 tool calls with 5 reserved for handoff, no workspace builds or tests. Report, replay, minimization, corpus, and determinism integration are a later slice. |
| Status | `VERIFIED` for the isolated fixture build and property checks. Level 2 remains open pending shared lifecycle verification. |

- Added a detached, test-only Pinocchio fixture with synthetic counters. The default build is corrected. The `faulty` feature adds one reported unit on the adjusted call. The existing SBF build script builds both variants with the fixture lockfile, and the release archive allowlist excludes both. [Pinocchio 0.11.2 account API](https://docs.rs/pinocchio/0.11.2/pinocchio/struct.AccountView.html)
- The focused acceptance test failed before the ELFs existed with a `load-program` setup error. The two subsequent locked builds used `cargo-build-sbf` 4.5.0, platform tools v1.58, and `--no-rustup-override --skip-tools-install --tools-version v1.58 --sbf-out-dir <dir> -- --locked`. The faulty build additionally used `--features faulty`.
- Both outputs were stripped 64-bit eBPF ELFs. Local SHA-256 was `94cb4d1d0367f8501b695f350792af05c09a14b87919a7eb34f5e97a3480f77c` for faulty and `13d01bbaf625c734e2a3b3e04d2934c3d4918b3ce15c5a063fe13cf752d8f75a` for corrected.
- `cargo test --locked --offline -p tokenscope-core --test acceptance share_ledger_sbf_fixture_distinguishes_faulty_and_corrected_records -- --exact` passed. The adjusted faulty step issued 7 and reported 8, yielding `INV-SHARE-REPORT-001`. The corrected adjusted and faulty plain controls issued and reported 7 with explicit held verdicts. An invalid action slot returned `SetupError` with no trace or findings.
- `cargo clippy --locked --offline -p tokenscope-core --test acceptance -- -D warnings` and `cargo clippy --locked --offline --manifest-path programs/demo-share-ledger/Cargo.toml --all-targets --all-features -- -D warnings` passed. Workspace and detached fixture format checks, `sh -n scripts/build-programs.sh`, and `git diff --check` passed. The new lockfile audit exited 0 with no findings using `cargo-audit` 0.23.0 and the RustSec DB revision from checkpoint 29. The hosted audit still lists the older locks explicitly.
- Fresh review found no blockers. Only the two new SBF artifacts and the targeted host checks ran. Aggregate token usage was unavailable.
- **Next slice.** Integrate the share-ledger pair with seeded generation, report and replay evidence, minimization and corpus, and serial/parallel determinism checks.

## Checkpoint 29 — L1-A and L2-A initial parallel batch

| Field | Value |
|---|---|
| Baseline SHA | `1f85c6a7f08eaeb3d7512eab26dff85e41ed2ab7` |
| Working tree at start | Untracked `token-AGENTS.md` |
| Active slices | L1-A dependency audit and compatible JSON update, L2-A fixture property and control definition |
| L1-A ownership and scope | Dependency worker owns `docs/dependency-review.md`. Confirm advisory status and dependency ownership from pinned graphs, document the compatible JSON update and any cryptographic blocker. Lead owns manifests and lockfiles, and runs focused locked verification and the audit. |
| L2-A ownership and scope | Fixture worker owns `docs/roadmap.md`. Define the local non-escrow acceptance property, failing test case and controls using the existing generic SBF evidence. Record the test matrix for the later fixture build and integration slices. |
| Batch limits | 100K target tokens, 45 tool calls with 5 reserved for handoff, 20 source files inspected, two first-level workers, no workspace builds or tests. |
| Status | L1-A `PARTIAL` with JSON update verified and Dalek disposition open. L2-A fixture contract `VERIFIED` by source review, with SBF build and lifecycle still open. |

- **L1-A.** `cargo update -p serde_json --precise 1.0.157` updated `Cargo.lock`. The same command with `--manifest-path fuzz/Cargo.toml` and `--manifest-path demo/escrow-anchor/Cargo.toml` updated the corresponding detached locks. Diff review confirmed only the JSON version and checksum changed in each lock.
- `cargo test --locked -p tokenscope-model -p tokenscope-report` passed 49 tests (35 model unit, 6 malformed-input, 8 report). `cargo tree --locked --offline --manifest-path fuzz/Cargo.toml -i serde_json --depth 1` and `cargo tree --locked --manifest-path demo/escrow-anchor/Cargo.toml -i serde_json --depth 1` resolved 1.0.157 in both detached graphs. `cargo fmt --all -- --check` passed.
- `cargo-audit` 0.23.0 ran `audit --db <local-db> --no-fetch --json --file <lockfile>` for all six locks at RustSec DB revision `35cac1c5054654c38bccc4e77818412dd03f1f3d`. The three JSON advisories were absent. The three lightweight SBF locks exited 0. The host, fuzz and Anchor demo locks exited 1 on Dalek `RUSTSEC-2026-0620`. The compatible upgrade is blocked by the pinned Solana graph. The maintainer's applicability decision and retained warnings are documented in [dependency review](dependency-review.md).
- **L2-A.** [The roadmap](roadmap.md#non-escrow-fixture-contract) defines a synthetic share-reporting invariant and its faulty, corrected, plain and setup-error cases. Reviewed compatibility with the existing generic SBF setup and watchers, invariant registration and engine lifecycle. Checked all nine roadmap relative links and all five level headings. `git diff --check` passed. Runtime evidence remains pending the fixture build and lifecycle slices.
- No workspace build or hosted run was performed for this batch. Agent instruction files were excluded from the batch commit. Aggregate token usage was unavailable.
- **Next slice.** L2-A isolated fixture build and focused real-SBF checks for the declared property and controls.

## Checkpoint 1 — R00 (recovery inventory only)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Remote | `origin` = `Zerovant-Labs/tokenscope` (not fetched; not pushed) |
| Checkout | repository root (`.`), writable |
| Working tree at start | only `AGENTS.md` untracked; no tracked changes |
| Active task | `R00` — recovery inventory only |
| Acceptance criterion | Inventory the preferred local recovery backup, else the read-only original transcript locations, for the listed candidate sessions (unrelated session excluded); record schema and line offsets without reasoning content; write a local-only git-ignored index; record a sanitized summary here. |
| Allowed files | `docs/development-status.md`; local-only index under the git-ignored `scratch/` directory (`.git/info/exclude` is not writable in the sandbox, `scratch/` is already ignored by `.gitignore`) |
| Limits | 15 tool invocations (3 reserved), 24 KiB transcript bytes shown, no source/doc reads, no builds/tests, no network, no subagents, no retries |
| Final status | `PARTIAL` |

### R00 result (sanitized)

- Primary recovery source: `PRESENT_UNVERIFIED` and readable. Canonical short transcript is JSONL, 202 records, 0 malformed; full transcript has the same record count; numbered chunk files duplicate both (byte totals match), so they are not independent evidence.
- Record types seen: user inputs (7), assistant/planner responses (67), tool results (113), system/subagent deliveries (15). Three subagent final reports are embedded in the primary transcript (some truncated in the short form; full text only in the full transcript).
- Six other candidate sessions: direct reads `BLOCKED` by the sandbox filesystem boundary; classification `UNKNOWN`. Two of them have their final reports embedded in the primary transcript. No bypass attempted.
- Recovery backup directory on the Desktop and the conversation database fallbacks: `BLOCKED` (permission denied in sandbox); not worked around.
- The local-only index (offsets, sizes, fingerprints, schema, next slice) is stored in the git-ignored `scratch/` area and is not tracked.
- Evidence (commands, all read-only, sandboxed): one metadata/schema inventory script (counts, sizes, SHA-256 prefixes, key names, line numbers) and one line-offset listing; both printed under 5 KiB and no reasoning fields. `git check-ignore` confirmed `scratch/` is ignored. Attempt to append to `.git/info/exclude` failed with permission denied and was not retried.

## Checkpoint 2 — R00 (bounded metadata and candidate classification)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Working tree at start | `AGENTS.md` and `docs/development-status.md` untracked; no tracked changes |
| Active task | `R00` only (no R01) |
| Acceptance criterion | Deterministic file/chunk inventory and record-kind/candidate classification from accessible read-only logs, without dumping transcripts or reading reasoning; update the git-ignored local index and this sanitized ledger. |
| Allowed files | `docs/development-status.md`; local-only index under the git-ignored `scratch/` directory |
| Limits | 15 tool invocations (3 reserved), 24 KiB transcript bytes shown (6 KiB per read), no source reads, no builds/tests, no network, no subagents, no retries |
| Final status | `PARTIAL` |

### R00 result, second pass (sanitized)

- Primary recovery source `PRESENT_UNVERIFIED`, readable. Short transcript is JSONL (223 records at this pass, 0 malformed); the full transcript has identical records; numbered chunk files are fixed 100 KiB slices that sum exactly to the monolithic files, so they are not independent evidence. The source is the live session, so fingerprints must be refreshed before R01.
- Record kinds identified: assistant text (8 records), tool results, system/subagent deliveries (16, of which 8 longer reports; most are truncated in the short form and complete only in the full transcript), user inputs. Tool-call schema is `name` plus `args`.
- Candidate sessions: 2 `CONFIRMED_RELEVANT` via embedded final reports in the primary transcript, 3 `EMPTY_OR_ERRORED` (immediate quota error, superseded by relaunch), 1 `UNKNOWN` (no report observed, later killed). Direct reads of all six candidate logs, the Desktop recovery backup and the conversation database fallbacks are `BLOCKED` by the sandbox; no bypass attempted. Report contents are untrusted AI output until verified in R02.
- The detailed local-only index (offsets, sizes, fingerprints, schema) is in the git-ignored `scratch/` area; it is not tracked.
- Evidence (read-only, sandboxed): `git` baseline commands; one inventory script using the system `find` plus bounded JSONL parsing (output under 5 KiB, no reasoning fields).

## Checkpoint 3 — R01 (bounded extraction from the primary session)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Working tree at start | `AGENTS.md` and `docs/development-status.md` untracked; no tracked changes |
| Active task | `R01` only (no R02) |
| Acceptance criterion | Extract deduplicated, non-reasoning technical findings from the primary session's completed reports and supporting observations, each with evidence location and backlog mapping, into the git-ignored local findings file; update the local index offsets; record a sanitized summary here. |
| Allowed files | `docs/development-status.md`; git-ignored `scratch/.tokenscope-research/findings.md` and `index.md` |
| Limits | 15 tool invocations (3 reserved), 24 KiB transcript bytes shown (6 KiB per read), no repository reads, no builds/tests, no network, no subagents, no retries |
| Final status | `VERIFIED` (primary session bounded extraction complete) |

### R01 result (sanitized)

- Extracted 24 deduplicated technical leads (`RESEARCHED_UNVERIFIED`) from the primary session's completed embedded audit reports and selected supporting tool observations, persisted locally in git-ignored `scratch/.tokenscope-research/findings.md` across 6 compact topics (each well under 1,000 words) with processed offsets recorded in `scratch/.tokenscope-research/index.md`.
- No reasoning/scratchpad fields were extracted; no repository source files were reread; no historical commands were executed.
- Evidence (read-only, sandboxed): 4 bounded local Python extraction queries displaying ~11 KiB total (each `< 5.6 KiB`, within the 6 KiB/read and 24 KiB cumulative ceilings) plus git baseline/hygiene checks.
- All extracted claims remain `RESEARCHED_UNVERIFIED` leads until checked against current code or targeted tests during `R02`.

## Checkpoint 4 — R02 (bounded reconciliation against HEAD)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Working tree at start | `AGENTS.md` and `docs/development-status.md` untracked; no tracked changes |
| Active task | `R02` only (reconciliation; no code edits, no subsequent tasks) |
| Acceptance criterion | Reconcile recovered findings against at most 10 relevant repository files and a focused single-crate Round 3 test check at HEAD; classify findings and backlog items with exact `path:line` evidence, dependencies, and bounded implementation tasks. |
| Allowed files | `docs/development-status.md`; git-ignored `scratch/.tokenscope-research/index.md` |
| Limits | 30 tool invocations (5 reserved), `<= 10` source/test files inspected, `<= 8` discovery calls, 0 impl/test changes, 0 full workspace builds/tests, 0 transcript reads, 0 subagents |
| Final status | `VERIFIED` (reconciliation complete within 10-file / 8-discovery-call limits) |

### R02 verification evidence (HEAD `1f7e98d`)

- **Files inspected (10 of 10 max, 8 of 8 discovery calls):**
  1. `crates/tokenscope-executor/tests/transfer_fee.rs` (`L195-L636`)
  2. `crates/tokenscope-executor/tests/ext_multisig.rs` (`L1-L359`)
  3. `crates/tokenscope-executor/tests/ext_memo_transfer.rs` (`L1-L254`)
  4. `crates/tokenscope-executor/tests/ext_cpi_forwarder.rs` (`L1-L276`)
  5. `crates/tokenscope-executor/tests/ext_pointers.rs` (`L1-L427`)
  6. `crates/tokenscope-adapter/src/generic_sbf.rs` (`L535-L570`, `L620-L660`, `L1340-L1392`)
  7. `crates/tokenscope-scan/src/autoscan.rs` (`L112-L128`, `L450-L466`, `L555-L575`, `L668-L688`, `L2100-L2136`, `L2518-L2539`)
  8. `crates/tokenscope-cli/src/commands.rs` (`L115-L150`, `L685-L735`, `L945-L965`)
  9. `crates/tokenscope-report/src/lib.rs` (`L34-L96`, `L370-L386`)
  10. `crates/tokenscope-adapter/src/escrow.rs` (`L235-L250`, `L457-L484`)
- **Focused single-crate test command (sandboxed, offline, not full workspace):**
  - `cargo test -p tokenscope-executor --offline --test transfer_fee --test ext_multisig --test ext_memo_transfer --test ext_cpi_forwarder --test ext_pointers`
  - Observed result: **46 passed, 0 failed** (`ext_cpi_forwarder`: 8/8, `ext_memo_transfer`: 6/6, `ext_multisig`: 6/6, `ext_pointers`: 10/10, `transfer_fee`: 16/16; exit 0).

### Reconciled findings & requirement matrix

| ID | Status / R02 class | Exact source evidence (at `1f7e98d`) | Dependencies & disposition |
|---|---|---|---|
| T01 | `VERIFIED` (`verified`) | `crates/tokenscope-executor/tests/transfer_fee.rs:207-636` (16/16 pass: `TransferCheckedWithFee` `Custom(32)`, permissionless harvest incl. frozen, authorized/unauthorized withdraw, conservation, 2-epoch `SetTransferFee` via `warp_to_epoch`); `ext_multisig.rs:33-359` (6/6 pass: `2-of-3` threshold, duplicate/unknown signers, reinit `0x6`, raw `m=0`/`n=12` rejection, raw `m=3,n=2` lock) | None. Complete; do not rebuild. (Optional note: unauthorized `SetTransferFee` signer is not separately asserted.) |
| T02 | `VERIFIED` (`verified`) | `crates/tokenscope-executor/tests/ext_memo_transfer.rs:33-254` (6/6 pass: absent memo `0x24`, `[memo, transfer]` via `execute_transaction_logged`, empty memo `""`, ordering `[transfer, memo]` fails, 3-ix atomic rollback, disable restores plain transfer) | None. Complete; do not rebuild. |
| T03 | `VERIFIED` (`verified`) | `crates/tokenscope-executor/tests/ext_cpi_forwarder.rs:56-276` (8/8 pass via real `demo_forwarder.so`: blocks owner CPI transfer `42`, burn `43`, approve `45`, close to third party `44`, set-authority `46`, CPI-disable `41`; allows delegate CPI transfer and disabled-guard CPI transfer) | None. Complete; do not rebuild. |
| T04 | `PARTIAL` (`partially implemented`) | `crates/tokenscope-executor/tests/ext_pointers.rs:30-427` (10/10 pass: `MetadataPointer`, `GroupPointer`, `GroupMemberPointer` init/update/clear, `OwnerMismatch`, `NoAuthorityExists`, coexistence) | R3-E pointers `VERIFIED`; R3-F extension docs & delivery/patch verification not yet opened (`unverified`). |
| T05 | `PARTIAL` (`partially implemented`) | `crates/tokenscope-adapter/src/generic_sbf.rs:1344-1390` (`GenericSbfAdapter::run` ignores `scenario.actions`, pairs via `.zip`, fabricates `Snapshot::default()`); `crates/tokenscope-cli/src/commands.rs:115-126` (`resolve_targets` hardcodes `demo-escrow` / `TARGETS`) | Blocks `T07`, `T08` generic path, Level 2. Second real-SVM target still `pending` (`MockVaultAdapter` unverified outside 10-file cap). |
| T06 | `PARTIAL` (`partially implemented`) | `crates/tokenscope-adapter/src/escrow.rs:459-467` (multi-ix loop calls `execute_logged` per ix instead of atomic `execute_transaction_logged`); `escrow.rs:235-249` (thaws depositor source on `default_frozen`) | Independent inexpensive fix; `reference.rs` divergence lead (`RF-14`) remains `unverified` until `T06a` opens `reference.rs`. |
| T07 | `PARTIAL` (`partially implemented`) | `crates/tokenscope-cli/src/commands.rs:689,726` (`corpus replay` / `corpus add` hardcode `Engine::new()` without `--extended`); `commands.rs:129-149` (`RunConfig` lacks `corpus` field and stale doc comment omits `stateful`) | Depends on `T05` for generic target lifecycle; `corpus.rs` ID check remains `unverified`. |
| T08 | `RESEARCHED_UNVERIFIED` (`unverified`) | Not opened within 10-file cap (leads in local findings store: 8 fuzz targets, uncached offline `fuzz`/Anchor crates, escrow-only generators) | Depends on `T05`, `T07` for generic generation. |
| T09 | `RESEARCHED_UNVERIFIED` (`unverified` / `pending`) | Not opened within 10-file cap (lead: pinned `mollusk-svm 0.16.2` + `solana-program-runtime 4.3.2` + `solana-sbpf 0.23.0` expose `invocation-inspect-callback` / `register_trace` / `DynamicAnalysis`) | Independent feasibility experiment slice (`T09a`) before any coverage implementation. |
| T10 | `RESEARCHED_UNVERIFIED` (`unverified` / `pending`) | Not opened within 10-file cap (lead: fixture hook uses fixed single-account `ExtraAccountMetaList`; confidential/full metadata/group explicitly unsupported) | Independent of `T05`. |
| T11 | `PARTIAL` (`partially implemented`) | `crates/tokenscope-report/src/lib.rs:34-96` (`Report` lacks ELF/runtime/toolchain provenance hashes, execution limits, `from_json` schema check, JUnit XML, and output redaction); `lib.rs:376` hardcodes stale `integral-830/tokenscope` SARIF URI (`outdated`) | Independent for JUnit/redaction/provenance; aligns with `T05`/`T07` for generic reports. |
| T12 | `RESEARCHED_UNVERIFIED` (`unverified` / `pending`) | Not opened within 10-file cap (lead: single-threaded campaigns; benchmark suite lacks parallel throughput and peak-memory metrics) | Independent after `T05`/`T06` settle execution contracts. |
| T13 | `PARTIAL` (`partially implemented`) | **Confirmed defects at HEAD:** (1) `crates/tokenscope-adapter/src/generic_sbf.rs:540,562-564,624-626,651-653` (unchecked `Pubkey::find_program_address` seeds + unbounded `AccountSetupSpec.space` `buf.resize` OOM); (2) `crates/tokenscope-scan/src/autoscan.rs:116-121` (unsynchronized global `panic::set_hook` in `quietly`); (3) `autoscan.rs:461,562-564,675` (`score = Some(100)` even with `mints.is_empty()` or zero valid fee checks); (4) `autoscan.rs:2104-2110,2520-2537` (nested-array `ArgValues::encode` blowup + unchecked `fixed_size` multiply/add); (5) `crates/tokenscope-cli/src/commands.rs:951-958` (`scan` exits `1` on `note`-only `T22-FEE-REJECTED`). Web/TUI files outside 10-file cap remain `unverified`. | High-priority Level 1 stability & safety work; independent of `T05`. |
| T14 | `PARTIAL` (`outdated` / `unverified`) | `crates/tokenscope-report/src/lib.rs:376` confirmed stale `https://github.com/integral-830/tokenscope` URI (`outdated` vs `Zerovant-Labs/tokenscope`). Remaining CI/docs/security files outside 10-file cap remain `unverified`. | Run after implementation slices stabilize; security contact remains human-owned (`BLOCKED` on maintainer). |
| T15 | `RESEARCHED_UNVERIFIED` (`pending`) | Not opened within 10-file cap (`docs/roadmap.md` absent; advanced suggestions require disposition) | Deferred until authorized original-scope and Level 1/2 tasks are reconciled. |

### Bounded implementation slices (dependency order, `<= 4` code/test files each)

1. **`T13a` (Level 1 safety & DoS hardening — independent, inexpensive):** Cap `AccountSetupSpec.space`/counts and validate PDA seeds before `Pubkey::find_program_address` in `generic_sbf.rs`; bound `ArgValues::encode` output bytes, use checked math in `fixed_size`, and remove unsynchronized global `panic::set_hook` in `autoscan.rs`; add targeted malformed/boundary unit tests.
2. **`T13b` (Level 1 honest scoring & exit codes — independent):** Return `score = None` in `autoscan.rs` (and `web.html` batch view after inspecting it) when zero valid checks ran; make `tokenscope scan` exit `0` when only `note` findings (`T22-FEE-REJECTED`) exist; add positive/negative tests.
3. **`T06a` (Multi-ix atomicity & reference-model alignment — independent):** Use `execute_transaction_logged` for multi-ix actions in `escrow.rs`; verify and align `reference.rs` (`default_frozen` depositor setup, `source_cpi_guard`) with differential tests.
4. **`T04a` (R3-F docs/delivery verification — independent):** Reconcile `docs/supported-extensions.md` and release/delivery verification scripts against current `HEAD`.
5. **`T05a` (Generic target contract & registration — blocks `T05b`, `T07a`):** Eliminate `GenericSbfAdapter::run` `.zip` truncation and `Snapshot::default()` fabrication; introduce explicit target registration, observation, and applicability contract in `tokenscope-adapter`/`tokenscope-invariants`/`tokenscope-core`.
6. **`T05b` (Real SBF distinct second target — depends on `T05a`):** Replace mock-only `MockVaultAdapter` with a real compiled SBF share-based vault (vulnerable/corrected pair) exercising shared orchestration.
7. **`T07a` (Generic replay, minimization & corpus lifecycle — depends on `T05a`):** Generalize replay/shrink/corpus beyond escrow, validate `rc_` IDs in `Corpus::get`, persist/support `--extended` in corpus replay/add.
8. **`T08a`, `T09a`, `T10a`, `T11a`, `T12a`, `T13c`, `T14a`, `T15a`:** Authorize individually in order after `T05a`–`T07a` (keeping `T09a` as a pinned-runtime feasibility experiment first, and `docs/roadmap.md` Levels 3–5 strictly documentation-only after Level 1/2 gates).

## Checkpoint 5 — T01 (R3-A transfer fees & R3-B multisig gaps)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Working tree at start | `AGENTS.md` and `docs/development-status.md` untracked; no tracked changes |
| Active task | `T01` only (`R3-A` transfer fees & `R3-B` multisig verification and gap closure) |
| Acceptance criterion | Close genuinely missing `R3-A` (unauthorized `SetTransferFee`, `> 10,000` bp rejection, `SetAuthority` rotation/renunciation for `TransferFeeConfig` and `WithheldWithdraw`) and `R3-B` (raw `n = 0` provided-signers boundary, multisig governance of `TransferFeeConfig` and `WithheldWithdraw`) regression coverage in `tokenscope-executor`, sync `docs/supported-extensions.md`, and pass targeted tests, Clippy, and `rustfmt`. |
| Allowed files | `crates/tokenscope-executor/tests/transfer_fee.rs`, `crates/tokenscope-executor/tests/ext_multisig.rs`, `docs/supported-extensions.md`, `docs/development-status.md` |
| Limits | 50K target tokens, 30 tool invocations (5 reserved), `<= 10` source/doc files inspected, `<= 4` impl/test files changed, `<= 2` retries per failure, 0 subagents, 0 full workspace builds |
| Final status | `VERIFIED` |

### T01 changes & verification evidence

- **Changed files (2 test files + 1 extension doc + ledger):**
  - `crates/tokenscope-executor/tests/transfer_fee.rs`: added `set_transfer_fee_enforces_authority_and_max_basis_points` (unauthorized `SetTransferFee` -> `OwnerMismatch` `Custom(4)`; `basis_points = 10_001` -> `TransferFeeExceedsMaximum` `Custom(30)`; epochs 0 and 2 unchanged) and `transfer_fee_and_withdraw_withheld_authorities_rotate_and_renounce` (`SetAuthority` unauthorized rejection, rotation revoking old authority and enabling new authority for `TransferFeeConfig` and `WithheldWithdraw`, renunciation to `None` -> `NoAuthorityExists` `Custom(29)` while permissionless `HarvestWithheldTokensToMint` still succeeds).
  - `crates/tokenscope-executor/tests/ext_multisig.rs`: added `raw_zero_signers_n_equals_zero_is_rejected_by_runtime` (raw `InitializeMultisig2` with `n = 0`, `m = 0` and `m = 1` -> `InvalidNumberOfProvidedSigners` `Custom(7)` and account stays uninitialized) and `multisig_authority_governs_transfer_fee_config_and_withheld_withdrawal` (`2-of-3` multisig governing `TransferFeeConfig` and `WithheldWithdraw`: 1-of-3 and duplicate `[s1, s1]` rejected, 2-of-3 distinct signers succeed on `set_transfer_fee` verified after `warp_to_epoch(2)` and `withdraw_withheld_tokens_from_mint`).
  - `docs/supported-extensions.md`: synced `TransferFeeConfig` and `Multisig authorities` sections with verified error codes and behaviors.
- **Verification command (sandboxed, offline, targeted crate only):**
  - `cargo fmt --all --check && cargo clippy -p tokenscope-executor --tests --offline -- -D warnings && cargo test -p tokenscope-executor --offline --test transfer_fee --test ext_multisig`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; `ext_multisig`: **8 passed, 0 failed**; `transfer_fee`: **18 passed, 0 failed** (**26 passed, 0 failed** total).
- **Remaining limitations (honest scope):**
  - Tests execute against the pinned bundled Token-2022 SBF ELF (`mollusk-svm-programs-token-2022 =0.16.2`) and `spl-token-2022-interface =3.1.2`.
  - Mollusk verifies instruction-level signer flags (`AccountMeta.is_signer`) rather than full validator Ed25519 signature verification or transaction fee/network consensus.

## Checkpoint 6 — T02 (R3-C required transfer memos & multi-instruction transactions)

| Field | Value |
|---|---|
| Baseline SHA | `1f7e98d8a9f228049396d46fbf23fae2826676af` |
| Branch | `main` |
| Working tree at start | `ext_multisig.rs`, `transfer_fee.rs`, `docs/supported-extensions.md` modified from `T01` (preserved untouched); `AGENTS.md` and `docs/development-status.md` untracked |
| Active task | `T02` only (`R3-C` required transfer memos & multi-instruction transaction execution) |
| Acceptance criterion | Verify Mollusk multi-instruction transaction execution and SPL Memo v1/v2 integration; close missing `R3-C` regression coverage (`NoMemo` `Custom(36)` assertions, `Harness::load_memo_programs`/`execute_transaction`, Memo v1/v2 signer & UTF-8 checks, non-adjacent memo ordering, byte-exact `raw_snapshot` & `reallocate` lamport/data rollback); align `docs/architecture.md` transaction semantics; pass targeted tests, Clippy, and `rustfmt`; commit coherent `T02` changes only. |
| Allowed files | `crates/tokenscope-executor/tests/ext_memo_transfer.rs`, `docs/architecture.md`, `docs/development-status.md` |
| Limits | 50K target tokens, 30 tool invocations (5 reserved), `<= 10` source/doc files inspected, `<= 4` impl/test files changed, `<= 2` retries per failure, 0 subagents, 0 full workspace builds |
| Final status | `VERIFIED` |

### T02 changes & verification evidence

- **Changed files (1 test file + 1 architecture doc + ledger; prior uncommitted `T01` files and `AGENTS.md` preserved untouched):**
  - `crates/tokenscope-executor/tests/ext_memo_transfer.rs`: corrected header doc (`TokenError::NoMemo`, custom error `36` / `0x24`); added explicit `Custom(36)` assertions for absent memo and misordered `[transfer, memo]`; added non-adjacent memo ordering `[memo, plain_transfer, memo_required_transfer]` (`Custom(36)` + byte-exact `raw_snapshot` rollback) and paired `[memo_1, t1, memo_2, t2]` via `Harness::execute_transaction`; strengthened 3-instruction failure rollback with full `raw_snapshot` equality; added `load_memo_programs_supports_v1_v2_signed_memos_and_rejects_invalid_memo_ix` (`Harness::load_memo_programs`, atomic `[reallocate, enable]`, SPL Memo v1 and signed v2 acceptance, unsigned-account and invalid-UTF-8 v2 rejection with intact state); added `failed_transaction_rolls_back_reallocate_lamports_and_unauthorized_memo_toggle` (`[reallocate, unauthorized_enable]` fails with `OwnerMismatch` `Custom(4)` and rolls back rent lamports, 165-byte data length, and extension state byte-for-byte, plus unauthorized `Disable` rejection).
  - `docs/architecture.md`: aligned transaction execution and atomicity bullets with actual `Harness` implementation (`execute`/`execute_logged` via `process_instruction` and atomic `execute_transaction`/`execute_transaction_logged` via `process_transaction_instructions` with `Instructions` sysvar).
- **Verification command (sandboxed, offline, targeted crate only):**
  - `cargo fmt -p tokenscope-executor && cargo fmt --all --check && cargo clippy -p tokenscope-executor --tests --offline -- -D warnings && cargo test -p tokenscope-executor --offline --test ext_memo_transfer`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; `ext_memo_transfer`: **8 passed, 0 failed**.
- **Remaining limitations (honest scope):**
  - Tests execute against bundled `mollusk-svm-programs-token-2022 =0.16.2` and `mollusk-svm-programs-memo =0.16.2` (SPL Memo v2 and v1) with Mollusk instruction-level signer metadata rather than validator Ed25519 signature verification or transaction fees.
  - `EscrowAdapter::run` multi-instruction action loop (`escrow.rs:459-467`) remains separately tracked under `T06` (`T06a`).

## Checkpoint 7 — T03 (R3-D CPI forwarder & CPI Guard)

| Field | Value |
|---|---|
| Baseline SHA | `043e69e74d6a6f419ca34db0872b1a6a8beadb1d` |
| Branch | `main` |
| Working tree at start | `ext_multisig.rs`, `transfer_fee.rs`, `docs/supported-extensions.md` modified from `T01` (preserved untouched); `AGENTS.md` untracked |
| Active task | `T03` only (`R3-D` CPI forwarder & CPI Guard verification and gap closure) |
| Acceptance criterion | Verify `programs/demo-forwarder` fixture, signer/writable privilege pass-through, CPI transfer/burn/delegate/approve/close/authority/settings restrictions, and atomic multi-instruction rollback via real Mollusk SVM CPI execution; close missing regression coverage and sync `docs/supported-extensions.md`. |
| Ownership | Subagent A (read-only: CPI transfer/burn/delegate & escrow CPI Guard verification); Subagent B (read-only: CPI approve/close/authority/settings & docs verification); Lead (sole writer: `ext_cpi_forwarder.rs`, `ext_cpi_guard.rs`, `docs/supported-extensions.md`, `docs/development-status.md`; forwarder fixture/privileges/rollback verification & test execution) |
| Aggregate limits | 50K target tokens combined, `<= 2` first-level subagents (no recursive delegation), `<= 30` aggregate tool invocations, `<= 10` relevant source files inspected, `<= 4` impl/test files modified, `<= 2` retries per failure, 0 full workspace builds |
| Final status | `VERIFIED` |

### T03 multi-agent verification & changes

- **Subagent A (read-only, CPI transfer/burn/delegate):** Verified owner CPI transfer (`42`), owner CPI burn (`43`), delegate CPI transfer, disabled-guard owner CPI transfer in `ext_cpi_forwarder.rs`, and escrow CPI Guard tests in `crates/tokenscope-adapter/tests/extensions.rs:112-152`; flagged missing `mint_supply` check on blocked CPI burn, delegate CPI burn, and delegate CPI over-allowance rejection.
- **Subagent B (read-only, CPI approve/close/authority/settings):** Verified CPI `Approve` (`45`), third-party `CloseAccount` (`44`), `SetAuthority(AccountOwner)` (`46`), and `disable_cpi_guard` (`41`); flagged missing CPI `ApproveChecked` (`45`), CPI `CloseAccount` returning lamports to owner (allowed), CPI `SetAuthority(CloseAccount, Some(_))` (`46`) vs `None` removal (allowed), top-level `CpiGuardOwnerChangeBlocked` (`47`), CPI `enable_cpi_guard` (`41`), and `docs/supported-extensions.md` updates.
- **Lead verification & edits (sole writer):** Verified `programs/demo-forwarder/src/lib.rs` (`L1-44`) and `crates/tokenscope-executor/src/forwarder.rs` (`L1-34`) cleanly pass exact `is_writable`/`is_signer` privileges via Pinocchio `invoke_with_slice` without `invoke_signed` (no fixture rewrite needed).
  - `crates/tokenscope-executor/tests/ext_cpi_forwarder.rs`: added `mint_supply` check on blocked CPI burn plus 5 real-CPI tests covering delegate CPI `burn_checked` & over-allowance `InsufficientFunds` (`1`), CPI `ApproveChecked` (`45`) & CPI `enable_cpi_guard` (`41`) on disabled and freshly reallocated accounts, CPI `SetAuthority(CloseAccount, Some(_))` (`46`) vs `None` removal & CPI `CloseAccount` to third party (`44`) vs owner (allowed, lamports returned), `demo-forwarder` 0-account (`NotEnoughAccountKeys`) / `>32`-account (`InvalidArgument`) bounds & signer/writable privilege demotion failures, and multi-instruction atomic CPI rollback (`[delegate_cpi_transfer, blocked_owner_cpi_transfer]` -> `Custom(42)` with byte-exact `raw_snapshot` preservation).
  - `crates/tokenscope-executor/tests/ext_cpi_guard.rs`: added `account_owner_change_is_blocked_at_top_level_while_cpi_guard_is_enabled` (`CpiGuardOwnerChangeBlocked`, `47`, restored after disable).
  - `docs/supported-extensions.md`: synced `## CPI Guard` with verified top-level and CPI behaviors.
- **Verification command (sandboxed, offline, targeted crate only):**
  - `cargo fmt -p tokenscope-executor && cargo fmt --all --check && cargo clippy -p tokenscope-executor --tests --offline -- -D warnings && cargo test -p tokenscope-executor --offline --test ext_cpi_forwarder --test ext_cpi_guard`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; `ext_cpi_forwarder`: **13 passed, 0 failed**; `ext_cpi_guard`: **4 passed, 0 failed** (**17 passed, 0 failed** total).
- **Remaining limitations (honest scope):**
  - Executed against bundled `mollusk-svm-programs-token-2022 =0.16.2` and compiled `target/sbf-programs/demo_forwarder.so` using Mollusk instruction-level signer/writable privileges rather than full validator signature verification.
  - Reviewable diff left uncommitted per `AGENTS.md` §8 (no commit authorized in `T03`); prior uncommitted `T01` edits and untracked `AGENTS.md` preserved untouched.

## Checkpoint 8 — T04 (R3-E pointer extensions & R3-F Round 3 integration, docs, and delivery verification)

| Field | Value |
|---|---|
| Baseline SHA | `043e69e74d6a6f419ca34db0872b1a6a8beadb1d` |
| Branch | `main` |
| Working tree at start | Verified uncommitted Round 3 edits from `T01` (`transfer_fee.rs`, `ext_multisig.rs`) and `T03` (`ext_cpi_forwarder.rs`, `ext_cpi_guard.rs`, `docs/supported-extensions.md`, `docs/development-status.md`); `AGENTS.md` untracked (never commit) |
| Active task | `T04` only (`R3-E` pointer extensions & `R3-F` Round 3 integration, docs, and delivery verification) |
| Acceptance criterion | Complete remaining pointer extension boundary/authority/multisig tests in `ext_pointers.rs`, add Round 3 cross-extension composition test in `ext_compat.rs`, align `README.md` and `docs/supported-extensions.md`, record legacy patch-export disposition (`b3bfdfe`) and delivery verification (`59/59` `release-check.sh`, 4 `.so` hashes, `doctor`), pass unified Round 3 executor tests + `rustfmt` + `clippy`, and commit verified Round 3 tracked changes. |
| Ownership | Subagent A (sole writer: `crates/tokenscope-executor/tests/ext_pointers.rs`); Subagent B (sole writer: `crates/tokenscope-executor/tests/ext_compat.rs`, `README.md`); Lead (sole writer: `docs/supported-extensions.md`, `docs/development-status.md`; integration, formatting, Clippy, unified Round 3 test & delivery verification, commit) |
| Aggregate limits | Shared 75K token target, `<= 2` concurrent first-level subagents (no recursive delegation), `<= 30` aggregate tool invocations, `<= 4` new impl/test files modified, `<= 2` retries per failure, 0 full workspace builds |
| Final status | `VERIFIED` |

### T04 multi-agent changes, runtime finding & delivery verification

- **Subagent A (`crates/tokenscope-executor/tests/ext_pointers.rs`):** Added 3 pointer boundary & authority tests (`pointer_absent_mint_and_null_init_boundaries`, `pointer_reinitialize_after_mint_init_is_rejected`, `pointer_authorities_rotate_renounce_and_support_multisig`), verifying absent-extension `None` decoding & update rejection, `(None, None)` init rejection vs `(Some(authority), None)` init + subsequent update, post-`InitializeMint2` re-init rejection with unchanged `raw_snapshot`, and `SetAuthority` (`MetadataPointer`, `GroupPointer`, `GroupMemberPointer`) rotation to a `2-of-3` multisig and renunciation to `None` (`NoAuthorityExists`, `29`). Verified `13 passed; 0 failed`.
- **Subagent B (`crates/tokenscope-executor/tests/ext_compat.rs`, `README.md`):** Added `round3_extensions_compose_pointers_fees_memo_and_cpi_guard` combining all three pointer extensions, `TransferFeeConfig` (200 bp), `Pausable`, `MemoTransfer`, and `CpiGuard` delegate CPI forwarding (`demo-forwarder`), and aligned `README.md` Round 3/delivery notes (`demo-forwarder` build artifact, `CpiGuard` summary, instruction- and transaction-level execution note).
- **Observed Token-2022 runtime finding (`MemoTransfer` + CPI stack height):** During composition testing, `[top_level_memo_ix, forwarded_cpi_transfer_ix]` returned `TokenError::NoMemo` (`Custom(36)`) because Token-2022 checks sibling instructions at the *same* call-stack height (`sol_get_processed_sibling_instruction`); a top-level memo (height 1) does not satisfy a CPI transfer (height 2). Asserted directly in `ext_compat.rs` alongside passing top-level memo transfer (`980` received, `20` withheld), delegate CPI transfer into a non-memo account (`980` received, `20` withheld), and fee harvest (`40` withheld on mint, supply conserved at `10_000`), and documented in `docs/supported-extensions.md`.
- **Lead integration & documentation (`docs/supported-extensions.md`):** Updated `## Required transfer memos`, `## Pointer extensions`, and `## Extension compatibility` to match observed runtime behavior.
- **Patch/reconstruction disposition (`R3-F`):** Historical `scripts/export-patches.sh` and `scripts/verify-reconstruction.sh` were intentionally removed in commit `b3bfdfe` (`docs(readme): remove patch delivery section and script row`) when delivery moved to standard Git/GitHub PR workflows (`CONTRIBUTING.md:40-46`); zero dangling links remain (`SUPERSEDED` / non-applicable).
- **Delivery & unified Round 3 verification evidence (sandboxed, offline):**
  - Built SBF `.so` artifacts present in `target/sbf-programs/` (`4/4`): `demo_escrow_corrected.so` (`ab852f66...1df1e71d`), `demo_escrow_vulnerable.so` (`fe49e430...41a2129d`), `demo_forwarder.so` (`a6311399...7ed1e602`), `demo_hook.so` (`63464801...7f4d3143`).
  - `./scripts/release-check.sh target/debug/tokenscope`: exit `0`, **`59/59 checks passed`**.
  - `cargo fmt -p tokenscope-executor && cargo fmt --all --check && cargo clippy -p tokenscope-executor --tests --offline -- -D warnings && cargo test -p tokenscope-executor --offline --test transfer_fee --test ext_multisig --test ext_memo_transfer --test ext_cpi_forwarder --test ext_cpi_guard --test ext_pointers --test ext_compat && ./target/debug/tokenscope doctor`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; **`74 passed; 0 failed`** (`transfer_fee`: 18, `ext_multisig`: 8, `ext_memo_transfer`: 8, `ext_cpi_forwarder`: 13, `ext_cpi_guard`: 4, `ext_pointers`: 13, `ext_compat`: 10); `doctor: environment OK` (bundled Token-2022 ELF `b2a7ce1ea6dfbcbc5ccb0e7f48f7c61dced1a86582d1c7d2e059ac54ed612da4`).
- **Remaining limitations (honest scope):**
  - Full TokenMetadata and TokenGroup TLV payloads remain explicitly unsupported (pointers only).
  - `scripts/release-check.sh` was verified against existing `target/debug/tokenscope` (no full workspace release rebuild performed without explicit authorization).

## Checkpoint 9 — T05 (Generic Execution Architecture)

| Field | Value |
|---|---|
| Baseline SHA | `469f0d16317db41c2b748b95301d3c781437a059` |
| Branch | `main` |
| Working tree at start | only `AGENTS.md` untracked; no tracked changes |
| Active task | `T05` only (Generic Execution Architecture — action/observation contracts, invariant applicability, generic adapter decoupling, campaign engine target registration) |
| Acceptance criterion | Generalize `Action` and `ExecutionTrace`/`StepRecord` observation contracts preserving `schema_version` 1 and existing escrow hashes; enforce invariant applicability and real generic observations in `tokenscope-invariants`; eliminate `.zip` silent truncation and `Snapshot::default()` fabrication in `GenericSbfAdapter::run`; integrate generic target registration & resolution into `tokenscope_core::Engine`; verify with targeted tests across affected crates and commit verified changes. |
| Slices & ownership | Slice 1 (Lead): `tokenscope-model/src/{scenario,reference,trace,lib}.rs`; Slice 2 Subagent A: `tokenscope-invariants/src/{lib,tests}.rs`; Slice 2 Subagent B: `tokenscope-adapter/src/{lib,escrow,generic_sbf}.rs`, `tokenscope-adapter/tests/generic_sbf.rs`; Slice 3 (Lead): `tokenscope-core/src/lib.rs`, `tokenscope-core/tests/acceptance.rs`, `FORMAT.md`, `docs/architecture.md`, `docs/development-status.md` |
| Resource limits | Shared 100K token target, `<= 2` concurrent first-level subagents (no recursive delegation), `<= 2` retries per failure, 0 full workspace builds |
| Final status | `VERIFIED` (Generic Execution Architecture complete across `tokenscope-model`, `tokenscope-invariants`, `tokenscope-adapter`, and `tokenscope-core`) |

### T05 slice summary & verification evidence

- **Slice 1 (Lead — `tokenscope-model`):**
  - `crates/tokenscope-model/src/scenario.rs`: added `Copy` variant `Action::Generic { slot, amount, expects_rejection }` and constructors (`generic`, `generic_with_amount`, `generic_rejected`) without altering `struct Scenario` fields or `Action::KIND_NAMES`, preserving `schema_version` 1 and exact `sc_3573a0f4384e7945` / `fd_eb4facd442285199` hashes.
  - `crates/tokenscope-model/src/reference.rs`: handled `Action::Generic` cleanly with `ReferenceError::PreconditionFailed`.
  - `crates/tokenscope-model/src/trace.rs` & `lib.rs`: added `ObservationModel::{Escrow, Generic}`, `ObservedValueFlow`, `ObservedStateDelta`, `ObservedPrivilegeChange`, `StepObservation`, `ExecutionTrace::new_generic`, and optional `StepRecord.observation` / `ExecutionTrace.observation_model` (omitted when `Escrow` / `None`).
- **Slice 2 Subagent A (`crates/tokenscope-invariants/src/{lib,tests}.rs`):**
  - Made `InvariantRegistry` `Clone` (`Vec<Arc<dyn Invariant>>`), extended `Invariant` with default `is_applicable` and `evaluate_in_trace`, added `applicable_catalog` and `has_applicable_verdicts`.
  - Enforced strict applicability on `ObservationModel::Generic` (escrow-only invariants return `NotApplicable` instead of reading `Snapshot::default()`; `ATOM_001`, `AUTH_001`, `ACCT_001`, `SOLV_001`, `ZERO_001`, `DILUT_001` evaluate real `RawSnapshot` / `StepObservation` data when applicable and `NotApplicable` otherwise).
  - Updated `evidence(trace, step)` to emit resolved account addresses and observed values from `StepObservation.value_flows` on generic traces while preserving escrow `Finding.deltas` byte-for-byte.
- **Slice 2 Subagent B (`crates/tokenscope-adapter/src/{lib,escrow,generic_sbf}.rs`, `tests/generic_sbf.rs`):**
  - Required `TargetAdapter: Send + Sync`, rejected `Action::Generic` on `EscrowAdapter`, re-exported `Observed*` types from `tokenscope-model`, added `GenericSbfAdapter::with_scenario_mint` and `batch`.
  - Replaced `.zip` truncation and `Snapshot::default()` fabrication in `GenericSbfAdapter::run` with strict target-ID, action-count, action-kind, and generic-slot validation, 16/18-hex-char `u64` LE amount parameterization, deterministic label-sorted `accounts`, and `ExecutionTrace::new_generic` populated with real `RawSnapshot` and `StepObservation`.
- **Slice 3 (Lead — `crates/tokenscope-core/src/lib.rs`, `tests/acceptance.rs`, `FORMAT.md`, `docs/architecture.md`):**
  - Integrated generic target & invariant registration into `Engine` (`register_target`, `with_target`, `register_sbf_target`, `register_invariant`, `known_targets`, `resolve_adapter`), routing `run_scenario`, `run_campaign`, `replay_finding`, and `minimize` through `resolve_adapter`.
  - Verified end-to-end generic execution on a non-escrow SBF target (`demo_hook.so` with custom `HookFlagInvariant` and strict escrow-invariant exclusion) and generic vulnerable/corrected SBF targets (2% fee vs 0% plain control campaign, deterministic replay, and multi-step `Action::Generic` minimization from 3 steps to 1), plus preserved escrow IDs (`sc_3573a0f4384e7945`, `fd_eb4facd442285199`).
  - Synced `FORMAT.md` and `docs/architecture.md`.
- **Verification command (sandboxed, offline, affected crates only):**
  - `cargo fmt --all && cargo fmt --all --check && cargo clippy -p tokenscope-model -p tokenscope-invariants -p tokenscope-adapter -p tokenscope-core --tests --offline -- -D warnings && cargo test -p tokenscope-model --offline && cargo test -p tokenscope-invariants --offline && cargo test -p tokenscope-adapter --offline --lib --test generic_sbf --test escrow --test extensions --test reference_differential && cargo test -p tokenscope-core --offline --test acceptance --test replay_shrink --test regression_corpus`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; **`134 passed; 0 failed`** (`tokenscope-model`: 35/35, `tokenscope-invariants`: 37/37, `tokenscope-adapter`: 40/40, `tokenscope-core`: 22/22).
- **Remaining scope notes (honest boundaries):**
  - CLI `tokenscope run`/`corpus` wiring for external `--spec` targets and generalized corpus storage remain tracked under `T07`.
  - A standalone compiled share-based vault vulnerable/corrected pair for Level 2 onboarding remains optional follow-up `T05b` (non-escrow `demo_hook.so` + generic SBF vulnerable/corrected targets are already exercised end-to-end through `Engine`).

## Checkpoint 10 — T06 (Transaction Semantics and Reference Model)

| Field | Value |
|---|---|
| Baseline SHA | `8cd061626836581a2c6ac532b8a725d5f21d1e92` |
| Branch | `main` |
| Working tree at start | only `AGENTS.md` untracked; no tracked changes |
| Active task | `T06` only (Transaction Semantics and Reference Model — transaction-level & CPI observations, atomic multi-instruction execution/rollback, CPI privilege checks, and independent reference-model alignment & differential coverage) |
| Acceptance criterion | Extend `StepObservation` / `SbfCallObservation` with `instruction_count`, CPI `invocations`, `privilege_violations`, and Token-2022 mint/account state & authority observations; switch `EscrowAdapter::run` multi-instruction actions to atomic `execute_transaction_logged`; add `INV-PRIV-001`; reconcile all `TokenReferenceModel` divergences and add independent fee-epoch, withheld-fee, authority, freeze, and pause coverage verified differentially against real Mollusk SVM execution; pass targeted checks and commit verified changes. |
| Slices & ownership | Slice 1 (Lead): `tokenscope-model/src/{trace,lib}.rs`; Slice 2 Subagent A: `tokenscope-model/src/reference.rs`, `tokenscope-adapter/tests/reference_differential.rs`; Slice 2 Subagent B: `tokenscope-adapter/src/{escrow,generic_sbf}.rs`, `tokenscope-adapter/tests/generic_sbf.rs`; Slice 3 (Lead): `tokenscope-invariants/src/{lib,tests}.rs`, `FORMAT.md`, `docs/development-status.md` |
| Resource limits | Shared 100K token target, `<= 2` concurrent first-level subagents (no recursive delegation), `<= 2` retries per failure, 0 full workspace builds |
| Final status | `VERIFIED` |

### T06 slice summary & verification evidence

- **Slice 1 (Lead — `crates/tokenscope-model/src/{trace,lib}.rs`):**
  - Added `ObservedProgramInvocation` (`program_id`, `program_label`, `depth`, `succeeded`) and extended `StepObservation` with optional `instruction_count` (defaults to `1`, omitted when `1`), `invocations`, and `privilege_violations` (preserving `schema_version` 1 and single-instruction trace serialization).
- **Slice 2 Subagent A (`crates/tokenscope-model/src/reference.rs`, `crates/tokenscope-adapter/tests/reference_differential.rs`):**
  - Reconciled all `TokenReferenceModel` divergences against real `EscrowAdapter` + Token-2022 SVM execution (`depositor_frozen: false` on `from_scenario`, `source_cpi_guard` blocking `Deposit` via `CpiGuardBlocked`, `TransferHook` rejection on escrow/plain transfers, `Pause`/`Resume` & `DisableCpiGuard` missing-extension errors, `DelegateTransfer` debiting into `delegate_destination` without mutating `vault_amount`/`vault_withheld` or checking `vault_frozen`, `PermanentDelegateDrain` checking extension/pause/freeze/`InsufficientFunds` without clamping or mutating `vault_withheld`).
  - Added independent Token-2022 reference operations (`warp_to_epoch`, `set_transfer_fee` with 2-epoch lag and `>10_000` bp rejection, permissionless `harvest_withheld_to_mint`, authorized `withdraw_withheld_from_mint`, `set_authority` across `ReferenceAuthorityKind` including `CpiGuardBlocked` on `SourceOwner`, `freeze_account_by`, `pause_by`, and `total_accounted_supply` conservation) plus 4 unit tests and 4 real-SVM differential test suites (`7/7` passing in `reference_differential.rs`).
- **Slice 2 Subagent B (`crates/tokenscope-adapter/src/{escrow,generic_sbf}.rs`, `tests/generic_sbf.rs`):**
  - Replaced `EscrowAdapter::run`'s per-instruction loop with atomic `execute_logged` (`len == 1`) / `execute_transaction_logged` (`len > 1`).
  - Added `parse_program_invocations` (depth-stack log parser resolving top-level and CPI program labels), readonly-account mutation and failed-tx atomicity `privilege_violations` checks, Token-2022 account (`frozen`, `cpi_guard`, `close_authority_change`) and mint (`mint_paused`, `withheld` flow, 8 mint/extension `mint_authority_change` slots) observations, and `GenericSbfAdapter::with_transaction_steps` for multi-instruction atomic transactions (`14/14` passing in `generic_sbf.rs`).
- **Slice 3 (Lead — `crates/tokenscope-invariants/src/{lib,tests}.rs`, `FORMAT.md`):**
  - Tightened generic `ATOM_001` to flag non-empty `privilege_violations`, exported reusable `PRIV_001` (`INV-PRIV-001`, `privilege_invariant()`, `InvariantLevel::GlobalSvm`) preserving core 6 / extended 13 catalog counts, and documented the optional `StepObservation` fields in `FORMAT.md`.
- **Verification command (sandboxed, offline, affected crates only):**
  - `cargo fmt --all && cargo fmt --all --check && cargo clippy -p tokenscope-model -p tokenscope-invariants -p tokenscope-adapter -p tokenscope-scenarios -p tokenscope-core --tests --offline -- -D warnings && cargo test -p tokenscope-model --offline && cargo test -p tokenscope-invariants --offline && cargo test -p tokenscope-adapter --offline --lib --test generic_sbf --test escrow --test extensions --test reference_differential && cargo test -p tokenscope-scenarios --offline && cargo test -p tokenscope-core --offline --test acceptance --test regression_corpus`
  - Observed result: exit `0`; `rustfmt` clean; `clippy -D warnings` clean; **`155 passed; 0 failed`** (`tokenscope-model`: 39/39, `tokenscope-invariants`: 38/38, `tokenscope-adapter`: 47/47 incl. 14/14 `generic_sbf` and 7/7 `reference_differential`, `tokenscope-scenarios`: 17/17, `tokenscope-core`: 14/14).
- **Remaining limitations (honest scope):**
  - `ObservedProgramInvocation` parses standard Agave/Mollusk invoke/success/failed runtime logs; CPI privilege verification relies on Mollusk's instruction-level signer/writable enforcement rather than Ed25519 signature verification.

## Checkpoint 11 — T07 (Generic Replay, Shrinking and Regression Corpus)

| Field | Value |
|---|---|
| Baseline SHA | `1fbc5dacfc0ad79f66f8056bcb591ed05ce9d647` (pushed to `origin/main` `1f7e98d..1fbc5da`) |
| Branch | `main` |
| Working tree at start | only `AGENTS.md` untracked; no tracked changes |
| Active task | `T07` only (Generic Replay, Shrinking and Regression Corpus — generic SBF target replay/minimize/corpus lifecycle, failure identity preservation, dependency-aware deterministic minimization, corpus ID validation, and `--extended` / `--spec` CLI wiring) |
| Acceptance criterion | Extend `CorpusCase` (`is_valid_id`, optional backward-compatible `extended` and `target_spec`), add dependency-aware contiguous-pair/chunk deletion and reverse/coupled amount shrinking in `tokenscope-shrinker`, enforce failure identity and extended-preserving target resolution in `tokenscope-core`, block path traversal in `Corpus::get`, wire `--spec` and `--extended` across CLI `inspect`/`run`/`replay`/`minimize`/`corpus`, preserve `schema_version` 1 and legacy escrow regressions, pass targeted checks, commit, and push verified changes. |
| Slices & ownership | Slice 1 (Lead): `crates/tokenscope-model/src/corpus.rs`; Slice 2 Subagent A: `crates/tokenscope-shrinker/src/lib.rs`, `crates/tokenscope-core/src/{lib,corpus}.rs`, `crates/tokenscope-core/tests/replay_shrink.rs`; Slice 2 Subagent B: `crates/tokenscope-cli/src/{lib,commands}.rs`, `crates/tokenscope-cli/tests/`; Slice 3 (Lead): `FORMAT.md`, `docs/development-status.md`, integration verification |
| Resource limits | Shared 100K token target, `<= 2` concurrent first-level subagents (no recursive delegation), `<= 2` retries per failure, 0 full workspace builds |
| Initial status | `PARTIAL` |

### T07 continuation checkpoint

| Field | Value |
|---|---|
| Baseline SHA | `1fbc5dacfc0ad79f66f8056bcb591ed05ce9d647` |
| Branch | `main` |
| Working tree at start | Existing T07 edits in `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-model/src/corpus.rs`, and this ledger; untracked `AGENTS.md` preserved |
| Active task | `T07` only — continue the bounded T07a implementation already in progress |
| Acceptance criterion | Complete the smallest remaining T07a gaps represented by the existing change: ensure stored corpus identity/target and extended mode survive replay/minimization/add, reject unsafe corpus IDs, add focused regression coverage, and verify the affected crates without a workspace-wide build. |
| Allowed files | `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-model/src/corpus.rs`, `crates/tokenscope-core/src/corpus.rs`, `crates/tokenscope-core/src/lib.rs`, `crates/tokenscope-shrinker/src/lib.rs`, relevant existing T07 tests, `docs/development-status.md` |
| Limits | 50K tokens, 30 tool invocations (5 reserved), <=10 relevant files, <=4 implementation/test files changed, <=2 retries per failure, 0 subagents, 0 full workspace builds, no commit/push without explicit authorization |
| Initial status | `PARTIAL` |

### T07 completion checkpoint

Baseline `1fbc5dacfc0ad79f66f8056bcb591ed05ce9d647` on `main`. Status `PARTIAL`. Continue the existing ten tracked T07 changes and preserve untracked `AGENTS.md`. Acceptance requires focused verification of corpus identity, target and extended-mode preservation, deterministic minimization, and legacy compatibility, followed by a local T07 commit. The existing T07 continuation file and resource limits apply.

The coupled-amount regression reproduced `LostFailure` before the fix. The
first focused validation pass was green, but the generic CLI smoke run exposed
the default generated count blocking generic campaigns. Generic targets now
use the spec scenario, and generation options apply only to built-in targets.

Final status: `VERIFIED`.

- `cargo fmt --all --check` and `git diff --check` passed.
- `cargo clippy -p tokenscope-model -p tokenscope-shrinker -p tokenscope-core -p tokenscope-cli --tests --offline -- -D warnings` passed. CLI Clippy was rerun after the generic campaign fix.
- `cargo test -p tokenscope-model -p tokenscope-shrinker --offline` passed 54 tests.
- `cargo test -p tokenscope-core --offline --test acceptance --test replay_shrink --test regression_corpus` passed 22 tests.
- `cargo test -p tokenscope-cli --offline --test cli` passed 22 tests after the final fix.
- A temporary corrected SBF fixture verified `inspect`, `run`, `replay`, and `corpus add --extended`. Corpus replay passed from a different working directory using the stored spec, then passed with an explicit replacement spec after the original path moved. A traversal-shaped case ID returned exit 2.
- Corpus IDs remain scenario-derived. An explicit spec can relocate the local target configuration. Automatic generic scenario generation is outside this slice.
- Schema serialization was checked against [Serde field attributes](https://serde.rs/field-attrs.html). Path normalization follows [Rust's canonicalize API](https://doc.rust-lang.org/stable/std/fs/fn.canonicalize.html).

## Checkpoint 12 — T08a corpus-seeded generation reconciliation

| Field | Value |
|---|---|
| Baseline SHA | `8cb457e75635d34aed016023780b91c22e1fc835` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T08a` only |
| Acceptance criterion | Verify the current corpus-seeded generation tests and identify one concrete missing regression case with evidence from current code. |
| Allowed files | `docs/development-status.md` for edits; relevant generation and CLI source and tests for read-only inspection |
| Limits | 50K tokens, 30 tool calls, up to 10 relevant files, no subagents or workspace-wide builds |
| Status | `VERIFIED` (reconciliation complete) |

- `cargo test -p tokenscope-scenarios --offline --test guided` passed 10 tests. These cover deterministic valid selection, dimension gains beyond in-memory suite seeds, and mutation validity.
- `cargo test -p tokenscope-cli --offline --test cli strategies_extended_and_guided_run_deterministically_and_are_validated` passed 1 test. It exercises guided generation with the committed escrow corpus and checks the summary and exit status.
- Mixed-target regression reproduced at the baseline. Using the corrected generic SBF example, `corpus add --spec` saved a case with one generic action (slot 0, decimals 6, initial balance 100000). Running `tokenscope run --target demo-escrow-corrected --no-suite --seed 3 --count 24 --strategy guided --corpus <dir> --out <dir>` with an empty corpus exited 0 (`cp_c0fdf99a454e7283`). With just that generic case it exited 3 (`cp_149767fec3599e3d`), with 1 of 24 runs failing setup at `escrow-action` because the generic action is invalid on `EscrowAdapter`.
- `run_campaigns` in `crates/tokenscope-cli/src/commands.rs` appends every corpus scenario to the escrow seed list. `generate_guided` in `crates/tokenscope-scenarios/src/guided.rs` reassigns the target on seed mutants without checking action compatibility. The current CLI regression uses escrow-only fixtures.
- Proposed `T08b`: exclude incompatible generic corpus seeds from the built-in escrow guided path and add one mixed-target CLI regression. For seed 3/count 24, the unrelated case should leave the empty-corpus campaign ID unchanged and the run should exit 0.

## Checkpoint 13 — T08b guided escrow corpus compatibility

| Field | Value |
|---|---|
| Baseline SHA | `8cb457e75635d34aed016023780b91c22e1fc835` |
| Branch | `main` |
| Working tree at start | T08a ledger edits and untracked `AGENTS.md` |
| Active task | `T08b` only |
| Acceptance criterion | At seed 3 and count 24, adding an incompatible generic case to the corpus leaves the corrected escrow guided campaign ID unchanged and exits 0. |
| Allowed files | `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-cli/tests/cli.rs`, `docs/development-status.md` |
| Limits | 50K tokens, 30 tool calls, up to 10 relevant files, no subagents or workspace-wide builds |
| Status | `VERIFIED` |

- RED: `cargo test -p tokenscope-cli --offline --test cli guided_escrow_campaign_ignores_generic_corpus_cases` failed as expected (exit 101). The campaign produced one setup error and exited 3.
- Patch: guided escrow generation now seeds from built-in escrow corpus targets with compatible actions. The CLI regression compares exit status and campaign ID before and after adding a generic corpus case.

- GREEN: `cargo test -p tokenscope-cli --offline --test cli` passed all 23 tests. The new regression confirms both campaigns exit 0 and have the same ID.
- `cargo fmt --all --check`, `cargo clippy -p tokenscope-cli --tests --offline -- -D warnings`, and `git diff --check` passed. Iterator filtering and extension semantics were checked in the documentation bundled with Rust 1.99.0.
- Proposed `T08c`: reconcile one dependency-aware mutation gap by checking whether deletion or reordering can remove a required predecessor from a stateful escrow seed.

## Checkpoint 14 — T08c guided mutation dependency reconciliation

| Field | Value |
|---|---|
| Baseline SHA | `8cb457e75635d34aed016023780b91c22e1fc835` |
| Branch | `main` |
| Working tree at start | T08a/T08b ledger edits, T08b CLI source/test edits, and untracked `AGENTS.md` |
| Active task | `T08c` only |
| Acceptance criterion | Check whether guided deletion or reordering can remove a required predecessor from a stateful escrow seed and record one deterministic result. |
| Allowed files | `docs/development-status.md` for edits; relevant scenario and reference-model files for inspection; temporary probe outside the checkout |
| Limits | 50K tokens, 30 tool calls, up to 10 relevant files, no subagents or workspace-wide builds |
| Status | `VERIFIED` (reconciliation complete) |

- `mutate` in `crates/tokenscope-scenarios/src/guided.rs` removes or swaps actions and accepts the result if `Scenario::validate` passes. Scenario validation checks shape. It does not check whether a prior action supplied the allowance needed by `DelegateTransfer`.
- A temporary Rust probe used `generate_stateful(1, 128, "demo-escrow-corrected")[8]` (`stateful-8`, scenario seed `5266705631892356520`). The first two actions, `ApproveDelegate { amount: 122170 }` and `DelegateTransfer { amount: 61085 }`, both succeeded in `TokenReferenceModel`. With `mutate` RNG seed 15 the approval was deleted, and with seed 45 it moved after the transfer. Both mutants passed `Scenario::validate` and their first model step returned `InsufficientAllowance { required: 61085, allowance: 0 }`.
- Probe build: `cargo build -p tokenscope-scenarios --offline --message-format=json` and `rustc --edition=2024` linked the workspace model and generator artifacts. The initial exact-two-action search found no case in its bounded sample. Checking the first two actions of longer seeds reproduced both mutations.
- `cargo test -p tokenscope-scenarios --offline --test guided mutation_is_deterministic_and_always_valid` and `cargo test -p tokenscope-scenarios --offline --lib stateful_generation_is_valid_and_deterministic` each passed one test. These tests cover shape and determinism. The probe exercised the reference model.
- Proposed `T08d`: add one regression and preserve an already successful approval-to-transfer dependency in deletion and reorder mutations. Keep intentionally rejected transfer sequences eligible for negative-case generation.

## Checkpoint 15 — T08 completion

| Field | Value |
|---|---|
| Baseline SHA | `8cb457e75635d34aed016023780b91c22e1fc835` |
| Branch | `main` |
| Working tree at start | T08 CLI source/test and ledger edits; untracked `AGENTS.md` |
| Active task | `T08` only, including remaining bounded slices |
| Acceptance criterion | Preserve witnessed mutation dependencies, verify existing model/differential and corpus coverage, and resolve or explicitly identify outstanding bounded exploration and fuzz verification gaps. |
| Allowed files | T08 scenario, CLI, core integration and fuzz harness files as needed, and this ledger |
| Limits | Two user-authorized read-only reviews. Keep changes limited to T08 and use targeted verification without full workspace builds. |
| Status | `VERIFIED` |

- RED: `cargo test -p tokenscope-scenarios --offline --test guided structural_mutation_preserves_successful_delegate_transfer_dependencies` reproduced loss of the successful transfer at seed 15 (exit 101). `cargo test -p tokenscope-cli --offline --test cli generic_guided_campaign_explores_declared_prefixes_deterministically` found only the baseline scenario (exit 101).
- Implemented: structural mutations preserve execution of surviving, previously successful delegate transfers through the reference model. Explicit guided generic runs keep the registered baseline and select bounded prefixes of compatible local seeds using the supplied seed and count.

- `cargo test -p tokenscope-scenarios --offline` passed 18 tests. `cargo test -p tokenscope-cli --offline --test cli` passed 24 tests after review corrections, including deterministic generic prefixes, a compatible corpus case selected at budget one, and rejection of a stale case without changing campaign identity.
- `cargo test -p tokenscope-adapter --offline --test reference_differential` passed 7 real-SVM differential tests. `cargo test -p tokenscope-fuzz-harness --offline --features engine --test targets` passed 4 tests covering all eight target bodies and fixture inputs.
- Detached fuzz verification first found a stale lockfile and, after resolution, an incompatible mixed Mollusk/Solana dependency graph. Regenerated `fuzz/Cargo.lock` from the workspace lock and resolved detached dependencies. `cargo metadata --manifest-path fuzz/Cargo.toml --offline --locked --format-version 1 --features engine --filter-platform aarch64-apple-darwin` passed.
- `cargo build --manifest-path fuzz/Cargo.toml --locked --offline --target aarch64-apple-darwin --features engine --bins` with the repository's SanitizerCoverage flags passed. Each of eight wrappers ran with `-runs=100 -seed=7 -max_len=65536 -print_final_stats=1`, using temporary output corpora. All finished with exit 0, including `reference_model_scenario` and `replay_scenario`. LLVM documents the [libFuzzer run limit](https://llvm.org/docs/LibFuzzer.html#options). No ASan or SBF instruction coverage was measured.
- `cargo fmt --all --check`, `cargo clippy -p tokenscope-scenarios -p tokenscope-cli --offline --tests -- -D warnings`, `sh -n scripts/fuzz.sh`, and `git diff --check` passed. Two read-only reviews were authorized for this task. The CLI now requires matching provisioning and declared actions for generic corpus cases, and prioritizes those cases at small budgets.

- `CARGO_NET_OFFLINE=true sh scripts/fuzz.sh replay_scenario 1` passed end to end with a scratch target directory. The optimized build completed, and libFuzzer reported 25,624 input executions in 2 seconds and exit 0. Input executions include rejected parser inputs.
- Completion covers bounded prefix exploration of registered generic scenarios and directed escrow dependency preservation. Wider SBF coverage feasibility remains tracked in T09a.

## Checkpoint 16 — T09a pinned-runtime SBF coverage feasibility

| Field | Value |
|---|---|
| Baseline SHA | `865a9a2782a92779c1c2d2d6320ec01ee94d1e35` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T09a` pinned-runtime feasibility |
| Acceptance criterion | Verify whether the pinned Mollusk runtime exposes actual instruction PCs from a local SBF fixture, and record the limitations of the observed data. |
| Allowed files | Ledger, relevant executor tests if needed, and a temporary probe outside the checkout |
| Limits | 50K tokens, 30 tool calls, no full workspace builds or subagents |
| Status | `VERIFIED` (feasibility) |

- Built a temporary probe with the workspace lock as the resolution baseline and `cargo build --offline --manifest-path <probe>/Cargo.toml --target-dir target`. It enabled `register-tracing` on Mollusk 0.16.2 and used that release's embedded SPL Memo SBF fixture. `Mollusk::default` plus `memo::add_program` ran no-account instructions containing `a` and `é` in separate processes. Each traced process used a separate temporary `SBF_TRACE_DIR`.
- The tracing-disabled ASCII control succeeded at 1,773 CU and wrote no register traces. With tracing enabled, both ASCII runs succeeded at 1,773 CU with identical sequences of 1,673 instruction-PC entries and 1,213 unique PCs. The UTF-8 run succeeded at 1,926 CU with 1,826 entries and 1,243 unique PCs. All three used the same program ID and ELF SHA-256. Each register row's slot 11 supplied its PC, and the instruction dump contained one 8-byte record per PC entry.
- Pinned upstream source: [Mollusk 0.16.2 register tracing](https://docs.rs/crate/mollusk-svm/0.16.2/source/src/register_tracing.rs), [Agave runtime 4.3.2 invocation context](https://docs.rs/crate/solana-program-runtime/4.3.2/source/src/invoke_context.rs), and [SBPF 0.23.0 trace and dynamic analysis](https://docs.rs/crate/solana-sbpf/0.23.0/source/src/vm.rs). The installed package sources supplied the exact signatures and trace layout.
- This experiment establishes observed PCs for one loaded ELF. A percentage would require a defensible instruction denominator. CPI aggregation, repeated callbacks within a transaction, failure paths, and trace memory cost remain unverified. The default tracing callback writes full registers to disk, so the implementation should collect bounded PC sets through a custom callback.
- Proposed `T09b`: add opt-in, in-memory PC collection keyed by program ID and ELF hash and verify it on one fixture, including a trace-disabled control.

## Checkpoint 17 — T09b in-memory instruction coverage

| Field | Value |
|---|---|
| Baseline SHA | `8248293f8f758c2e62af2808619ac5162bbfeb58` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T09b` |
| Acceptance criterion | Demonstrate opt-in bounded in-memory SBF PC collection keyed by program ID and ELF hash, deterministic on a local fixture with a trace-disabled control. |
| Allowed files | Executor manifest, affected executor source and focused tests, lockfiles, and necessary docs |
| Limits | 50K tokens, 30 tool calls, 4 implementation/test files, no subagents or workspace-wide builds |
| Status | `VERIFIED` |

- RED: `cargo test -p tokenscope-executor --features sbf-coverage --offline --test ext_memo_transfer sbf_instruction_locations_are_opt_in_deterministic_and_bounded` reached the new regression and failed with missing constructor and accessor (exit 101).
- Implemented a feature-gated Mollusk callback that accumulates unique program/ELF/PC locations up to a caller-specified limit. The callback omits older top-level traces when Mollusk presents accumulated transaction traces and retains no register values.

- `cargo test -p tokenscope-executor --offline --locked --features sbf-coverage --test ext_memo_transfer` passed 9 tests. The coverage regression verified a disabled control, identical execution results and repeatable PC sets, coverage growth for a new input, distinct Memo v1/v2 ELF attribution in one transaction, capture from a rejected instruction, and truncation at one retained location.
- `cargo test -p tokenscope-executor --offline --locked --test ext_memo_transfer` passed 8 tests with the feature disabled. Repeating the coverage regression with `SBF_TRACE_DIR` set to an empty temporary directory passed without creating trace files.
- `cargo fmt --all --check`, `cargo clippy -p tokenscope-executor --offline --locked --all-targets --features sbf-coverage -- -D warnings`, and `git diff --check` passed. Locked detached fuzz metadata resolved offline with the engine feature, with no detached lockfile changes.
- The executor emits unique observed locations without a total-instruction denominator. CLI guided selection continues to use input dimensions. The retained location cap does not bound Mollusk's transient register-trace allocation.

## Checkpoint 18 — T10 transfer-hook extra accounts

| Field | Value |
|---|---|
| Baseline SHA | `56bf516ea7582b8a47df83fd5959f5e691b98f93` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T10` transfer-hook coverage |
| Acceptance criterion | Verify and close a transfer-hook extra-account list update or resolution gap against pinned SVM execution, with unsupported extension scope made explicit. |
| Allowed files | Hook fixture program and executor code/tests, associated manifests if needed, supported-extension docs and ledger |
| Limits | Focused builds and tests, up to four implementation/test files, no subagents |
| Status | `VERIFIED` |

- RED: `cargo test -p tokenscope-executor --offline --locked --test ext_transfer_hook authorized_list_update_changes_resolved_counter_and_rejects_stale_accounts` failed with `InvalidInstructionData` on the authorized update against the original fixture.
- The fixture checks the current mint authority and supports replacing one fixed writable counter. The executor reads the current validation TLV for the hook fixture.
- The first SBF build attempt found CLI 3.1.11 on PATH and failed before compiling. Use the installed pinned cargo-build-sbf 4.5.0 explicitly.

- Built the local demo-hook fixture with the installed `cargo-build-sbf 4.5.0` and cached platform-tools v1.58: `cargo-build-sbf --manifest-path programs/demo-hook/Cargo.toml --no-rustup-override --skip-tools-install --tools-version v1.58 --sbf-out-dir <repo>/target/sbf-programs`. The rebuilt ELF accepted mint-authority-signed updates to both static and literal-seed PDA counters. Unauthorized and malformed updates left the list unchanged. The old static counter failed account resolution without affecting balances or counters.
- `cargo test -p tokenscope-executor --offline --locked --test ext_transfer_hook --test ext_cpi_forwarder --test ext_compat` passed 33 tests. `cargo test -p tokenscope-core --offline --locked --test acceptance generic_non_escrow_sbf_target_enforces_applicability_and_custom_invariants` passed one test. Formatting, executor Clippy with `--all-targets -- -D warnings`, and `git diff --check` passed.
- The fixture uses the [SPL update instruction's account and payload layout](https://docs.rs/crate/spl-transfer-hook-interface/2.1.0/source/src/instruction.rs) and [extra-account TLV conventions](https://www.solana-program.com/docs/transfer-hook-interface/configuring-extra-accounts). The supported-extension docs identify the limits on seed types, resizing, other-program PDAs, and confidential/full metadata/group semantics.

## Checkpoint 19 — T11 report compatibility and JUnit

| Field | Value |
|---|---|
| Baseline SHA | `1678c8bbf9c625494c697cf756776e914f8a360f` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T11a` |
| Acceptance criterion | Validate supported report JSON and provide JUnit rendering with distinct setup errors and invariant failures. |
| Allowed files | Report source and tests, CLI reporting path, FORMAT.md, and ledger |
| Limits | Focused tests, up to four implementation/test files, no subagents |
| Status | `VERIFIED` (reporting slice) |

- RED: `cargo test -p tokenscope-report --offline --locked` failed to compile the new regressions because JSON schema validation and JUnit rendering were missing.
- Implemented schema-aware report loading and JUnit rendering at the report API, CLI, and artifact writer. Execution rejection is represented as a skip to preserve the distinction between rejected scenarios and invariant failures. SARIF now identifies the repository's current origin.

- `cargo test -p tokenscope-report --offline --locked` passed 8 tests, and `cargo test -p tokenscope-cli --offline --locked --test cli report_prints_stored_campaigns_in_both_formats` passed one. An end-to-end run verified that `report --format junit` matched the saved artifact byte for byte and parsed with Python's XML parser.
- `cargo fmt --all --check`, `cargo clippy -p tokenscope-report -p tokenscope-cli --offline --locked --tests -- -D warnings`, and `git diff --check` passed. Format sources were [XML 1.0](https://www.w3.org/TR/xml/#charsets) and [GitLab's JUnit ingestion reference](https://docs.gitlab.com/ci/testing/unit_test_reports/#junit-xml-format-specification).

## Checkpoint 20 — T11b execution provenance

| Field | Value |
|---|---|
| Baseline SHA | `d47d24a` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T11b` |
| Acceptance criterion | Record available binary and runtime/config identity from actual execution in a schema-compatible report path, with replay limits explicit. |
| Allowed files | Affected executor/adapter/model/report source and focused tests, necessary docs and ledger |
| Limits | Focused verification, up to four implementation/test files |
| Status | `VERIFIED` (escrow trace provenance) |

- RED: the focused escrow provenance regression failed at compile time because traces had no provenance field. The test also referenced an unavailable JSON dependency. The final fixture checks legacy deserialization by serializing an omitted field through the model's public API.
- The escrow adapter now records SHA-256 of its actual loaded target and optional hook bytes, bundled Token-2022 ELF, serialized scenario and the producer's dependency lockfile in optional campaign trace evidence. No version or identity is fabricated for a legacy trace.

- `cargo test -p tokenscope-model --offline --locked` passed 41 tests. `cargo test -p tokenscope-core --offline --locked --test acceptance --test replay_shrink --test regression_corpus` passed 23 tests. The new test checked exact ELF and configuration hashes, campaign round-trip, and loading a trace without the optional field. Existing escrow scenario and finding IDs were preserved.
- `cargo fmt --all --check`, `cargo clippy -p tokenscope-model -p tokenscope-adapter -p tokenscope-core --offline --locked --tests -- -D warnings`, and `git diff --check` passed. The workspace lock hash is a build input fingerprint, not a complete description of runtime flags or environment.

## Checkpoint 21 — T11c generic provenance and report projection

| Field | Value |
|---|---|
| Baseline SHA | `ad71faa` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T11c` |
| Acceptance criterion | Record generic program and effective configuration identity from loaded bytes and expose trace provenance in JSON reports without changing schema 1. |
| Allowed files | Generic and escrow adapters, model trace, report renderer, necessary docs and ledger |
| Limits | Focused verification, up to four implementation/test files |
| Status | `VERIFIED` (generic trace and report projection) |

- RED: the local corrected generic campaign completed, but its saved trace had no `provenance` key. The smoke test checks the loaded ELF digest and equality between trace and report projections.
- Generic provenance now records the exact loaded target and declared companion ELF bytes, the bundled Token-2022 ELF, and a digest of the effective configuration and resolved calls when serializable. The JSON report projects existing trace provenance.

- `cargo test -p tokenscope-adapter --offline --locked --test generic_sbf` passed 14 tests. `cargo test -p tokenscope-report --offline --locked` passed 8, and `cargo test -p tokenscope-cli --offline --locked --test cli` passed 24. An end-to-end corrected generic SBF run verified that the target ELF matched its file digest and that campaign and JSON report provenance were identical.
- Formatting, targeted Clippy with warnings denied, and diff checks passed. The provenance map describes identified loaded binaries. It does not imply every program in the set executed.

## Checkpoint 22 — T11d replay evidence comparison

| Field | Value |
|---|---|
| Baseline SHA | `71cf59c` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T11d` |
| Acceptance criterion | A caller can compare a replay with a saved campaign and distinguish matching evidence, changed execution identity, and legacy traces without provenance. |
| Allowed files | CLI replay argument, dispatcher and tests, necessary docs and ledger |
| Limits | Focused verification, up to four implementation/test files |
| Status | `VERIFIED` |

- RED: `cargo test -p tokenscope-cli --offline --locked --test cli replay_compares_saved_campaign_evidence` failed because the CLI did not accept `--against`.
- The replay comparison now checks observed provenance, outcome and invariant IDs and distinguishes missing evidence from environment mismatch. Ordinary scenario replay retains its artifact compatibility and established exit behavior.

- `cargo test -p tokenscope-cli --offline --locked --test cli` passed 25 tests. The new replay test verified a matching saved campaign, modified dependency identity, missing legacy provenance, and unchanged ordinary replay. `cargo fmt --all --check`, CLI Clippy with warnings denied, and `git diff --check` passed.
- Optional redaction is deferred. The current reports retain their requested finding evidence and local replay inputs for compatibility.

## Checkpoint 23 — T12 bounded local parallel campaigns

| Field | Value |
|---|---|
| Baseline SHA | `01c62a7` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T12` |
| Acceptance criterion | Run independent scenarios with bounded opt-in parallel workers, preserve complete serial campaign ordering and IDs, and record repeatable benchmark evidence. |
| Allowed files | Core campaign engine/test, CLI commands/options, relevant docs and ledger |
| Limits | Targeted checks, up to four implementation/test files, no full workspace build |
| Status | `VERIFIED` |

- RED: the focused serial-equivalence and cancellation regression failed to compile on the baseline because the core had no parallel campaign entry point.
- Implemented bounded scoped workers over contiguous input ranges, preserving serial serialization order. Library callers can cancel between scenarios. CLI jobs remain opt-in and default to one.

- `cargo test -p tokenscope-core --offline --locked --test acceptance` passed 13 tests. The added mid-run cancellation case passed separately using `cargo test -p tokenscope-core --offline --locked --test acceptance campaign_cancellation_discards_partial_runs`. CLI integration passed 25 tests. Formatting, targeted Clippy with warnings denied, and diff checks passed.
- A local CLI smoke check accepted the JSON jobs setting, rejected jobs 0 and 17, and compared serial, parallel, and JSON-config campaign files byte for byte. On macOS arm64, a 50-scenario corrected campaign went from a 3.238 s median with one worker to 0.912 s with four. Peak RSS across samples was 18,366,464 and 36,847,616 bytes respectively. The first timing attempt used `time -l`, whose host sysctl was blocked. The successful run used per-child Python timing and `getrusage`. The procedure and samples are in `docs/benchmarks.md`.
- Cancellation is exposed to library callers and stops between scenarios. CLI jobs are opt-in. Parallel execution occasionally emitted Mollusk debug lines to stderr, tracked under T13. Artifact output remained deterministic.

## Checkpoint 24 — T13 CLI and diagnostics stability

| Field | Value |
|---|---|
| Baseline SHA | `ef8b781` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T13a` |
| Acceptance criterion | Verify a bounded CLI stability fix for local execution diagnostics and report outcomes. |
| Allowed files | Affected CLI, scan or executor code, focused regressions and ledger |
| Limits | Targeted checks, up to four implementation/test files |
| Status | `VERIFIED` (bounded-input slice) |

- RED: the generic deployment regression observed the old load-program path instead of the expected allocation-limit error. The probe intentionally used an unavailable ELF so the old code would exit without allocating oversized data.
- Added per-account and aggregate deployment limits, checked PDA derivation, bounded AutoScan argument encoding and account-layout arithmetic, and preserved the process panic hook when reporting a caught scan panic.

- `cargo test -p tokenscope-adapter --offline --locked --test generic_sbf` passed 15 tests. After the final IDL layout changes, `cargo test -p tokenscope-scan --offline --locked` passed 22 tests. Formatting, targeted Clippy with warnings denied, and diff checks passed.
- The final IDL tests cover checked layout size arithmetic and rejection when encoding exceeds the budget. Successful scan paths were verified against both bundled escrow fixtures. The scan-local size constant avoids a new dependency.

## Checkpoint 25 — T13b score and exit semantics

| Field | Value |
|---|---|
| Baseline SHA | `da92682` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T13b` |
| Acceptance criterion | CLI and web reports distinguish completed comparisons from empty or inconclusive checks, and informational notes do not make scans exit with a violation. |
| Allowed files | Scan report logic, CLI scan command, web batch API and results UI, necessary docs and ledger |
| Limits | Targeted verification, up to four implementation/test files |
| Status | `VERIFIED` (score and reporting slice) |

- RED: the focused score and note regression failed to compile without centralized score eligibility and finding severity policy.
- AutoScan now scores applicable fee comparisons and treats note-only results as non-actionable. The generic web batch displays reported findings and configured check counts without presenting an unverified safety score.

- `cargo test -p tokenscope-scan --offline --locked` passed 23 tests and `cargo test -p tokenscope-cli --offline --locked --test cli` passed 25. Formatting, targeted Clippy with warnings denied, and diff checks passed.
- The loopback web UI was exercised in a browser at 1280 px and 390 px. Stubbed batch responses verified loading, an empty-check result without a safety score, and an HTTP 400 banner with submission re-enabled. No JavaScript errors occurred. Console resources reported the deliberately blocked external font and the expected mocked HTTP 400. This was UI verification against fixtures, not live RPC verification.

## Checkpoint 26 — T13c parallel CLI diagnostics

| Field | Value |
|---|---|
| Baseline SHA | `4bfc9b9` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T13c` |
| Acceptance criterion | Default parallel CLI runs keep runtime debug logs off stderr, and explicit runtime logging remains available. |
| Allowed files | CLI binary, manifest, targeted integration regression, lockfiles and ledger |
| Limits | Targeted checks, no full workspace builds |
| Status | `VERIFIED` |

- `cargo test -p tokenscope-cli --offline --locked --test cli` passed 26 tests, including quiet parallel execution with runtime logging enabled only when requested. Formatting, CLI Clippy with warnings denied, and diff checks passed.
- Built ordinary and `fault-injection` CLI binaries and ran `python3 scripts/check-tui-terminal.py --fault-binary target/debug/tokenscope-t13-fault`. All 15 checks passed for normal exit, Ctrl-C, error, panic, SIGTERM and SIGHUP, including terminal restoration.

## Checkpoint 27 — T14 release and CI gates

| Field | Value |
|---|---|
| Baseline SHA | `bc2cbf8` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T14` |
| Acceptance criterion | Add reproducible local release-artifact checks and CI wiring, verify what can run locally, and identify hosted evidence and disclosure settings separately. |
| Allowed files | Relevant release scripts, CI workflow, install/contributor docs, and ledger |
| Limits | Local changes and verification only. No push, publication, or settings changes. |
| Status | `PARTIAL` (local release gate verified, hosted and owner gates pending) |

- `cargo build -p tokenscope-cli --release --offline --locked` and `sh scripts/release-check.sh target/release/tokenscope` passed all 65 release checks after the lockfile update. The gate now includes parallel workers, JUnit and replay evidence. YAML parsing and shell syntax checks passed.
- Two archives built from identical inputs matched byte for byte. The archive checksum, all six content checksums, and unpacked `doctor` passed. The package script rejected a missing fixture, and checksum verification rejected an altered archive. A locked offline source install succeeded in a temporary prefix. Cargo initially warned about yanked `pin-project-lite 0.2.17`; updating both lockfiles to `0.2.19` cleared that warning and the release checks passed again.
- The CI workflow packages in the runner's temporary directory, verifies installed contents before retaining the archive, and uses [the existing major generation of GitHub's artifact action](https://github.com/actions/upload-artifact/tree/v4). Local packaging used macOS arm64. The new Linux hosted step has not run.
- Public GitHub Actions metadata shows the earlier [passing CI run](https://github.com/Zerovant-Labs/tokenscope/actions/runs/46213156454) at `1f7e98d` and a later [failed audit job](https://github.com/Zerovant-Labs/tokenscope/actions/runs/47688546205/job/146205556881) at `1fbc5da`. Lint and tests succeeded on the latter run. The audit step logs returned HTTP 403, so its failure reason was unverified. The local pin update does not establish that the hosted audit is clean.
- Hosted CI at the new head, private vulnerability reporting, and a human-owned disclosure contact remain external release gates. No push, release publication, or hosted settings changes were performed.

## Checkpoint 28 — T15 roadmap and advanced-scope disposition

| Field | Value |
|---|---|
| Baseline SHA | `da85aba` |
| Branch | `main` |
| Working tree at start | Only untracked `AGENTS.md` |
| Active task | `T15` documentation only |
| Acceptance criterion | Record evidence-based dispositions for the original advanced items and measurable Level 1–5 gates, including the unresolved hosted release gate. |
| Allowed files | `docs/roadmap.md`, README link, and this ledger |
| Limits | Documentation-only. Verify local links and current repository evidence. |
| Status | `VERIFIED` (documentation) |

- Added `docs/roadmap.md` and linked it from README. The original advanced items each have an evidence-based disposition. Levels 1 and 2 identify remaining release and non-escrow framework gates. Levels 3–5 are documentation only.
- Verified the README roadmap link, all eight relative links in the roadmap, and the presence of all five level sections. `git diff --check` passed. T14 hosted and disclosure gates remain explicitly open.

## V08 — Applicability and required-property parity

Planning revision TS-R2-7CB93BB6-P01. Product base `dcc1f5ad90a2cc8cfd9965a2a7626e449bd3fc60`,
Framework `df4d6e09471a72a64b0621bd55d1bf4a126cff58`. Verification only: no producer or consumer
behavior was changed.

**V08 is accepted** at `b037791` ([composed verification](#composed-verification)). The text
below records the earlier state, when G1 and G3 were resolved and G2 partly.
Full cross-interface parity and checked recording remain open.

**M04-3 candidate update.** The standalone WEB21/V16 receipt supports the G4 and
G5 assessments, adds standalone evidence for G6, and meets the Web prerequisite
for V09. The pinned viewer can display Complete and Satisfied on a VIEW-1
projection with a violated or missing required position. V08 and V09 remain open
at the product level. The corrected revision and composed smoke test scope are
recorded in the [adoption ledger](component-updates.md#web21-and-v16-receipt).
The comparison below describes the earlier composition.

### What was compared

Nine synthetic artifacts from the reviewed Framework samples: `campaign-v1` with only its
required-property ledger edited, plus `exact-amounts` (no applicable verdict) and `legacy`
(applicability unrecorded). SHA-256 prefixes: held `ef4ed57281d4d24c`, violated-position
`e4cc2f9fbe93ecba`, missing-position `d184eda427d8b54e`, unknown-position `d980b14b716c7889`,
inapplicable-not-permitted `76e7009de37ec20d`, inapplicable-excluded `c2fc2ce6e4c82a67`,
stale-digest `89f19dede8d40b29`, none-applicable `b2302e8d50ece0b4`, unrecorded
`b69b2291ab1d8f5a`.

- **CLI, TUI, JUnit:** tests named `v08_*` in `crates/tokenscope-cli/tests/cli.rs` and
  `crates/tokenscope-tui/tests/tui.rs`.
- **Standalone Web** at `443ffc6716eb379d6bdf85ac8f559a1e181a685a` (bundle SHA-256
  `198d39156bb24226...`): built from a clean checkout and loaded in headless Chromium with the same
  files. `TOKENSCOPE_V08_DUMP=<dir>` makes the CLI test write them. The loading script is not part
  of this repository, and Web's own suite was not re-run.

### Result after the corrective change

The first pass, at `dcc1f5a`, found product JUnit passing eight of the nine variants and the
dashboard counting six of them as `property-verified`. The table is the state after the
correction. The policy is selected with `--junit-policy`, default `legacy`.

| Variant | Recorded: complete / satisfied | `view`, TUI properties | JUnit `legacy` | JUnit `require-complete-evidence` | TUI dashboard row | Web |
| --- | --- | --- | --- | --- | --- | --- |
| held | yes / yes | agrees | passes | passes | property-verified | held 1 of 1 |
| violated-position | yes / no | agrees | passes | fails | violated | violated 1 |
| missing-position | no / unknown | agrees | passes | fails | incomplete | missing 1 |
| unknown-position | no / unknown | agrees | passes | fails | incomplete | unknown 1 |
| inapplicable-not-permitted | no / unknown | agrees | passes | fails | incomplete | inapplicable 1 |
| inapplicable-excluded | yes / unknown | agrees | passes | fails | inconclusive | inapplicable 1 |
| stale-digest | unavailable | agrees | passes | fails | unavailable | **held 1, no warning** |
| none-applicable | no declaration | agrees | passes | fails | inconclusive | untested, completeness unknown |
| unrecorded | no declaration | agrees | passes | fails | inconclusive | unavailable, completeness unknown |

Applicability true, false and unrecorded read alike in `view`, the TUI, `report` JSON and Web.
`legacy` keeps its historical result on purpose. The violated-position artifact keeps a passing
run outcome, which a producer would not normally write. It shows that no consumer may rely on
the outcome alone. The Web column is from the first pass and was not re-run.

### Gaps at the earlier composition

| # | Gap | State |
| --- | --- | --- |
| G1 | Product JUnit could not fail unestablished required evidence. | **Resolved:** opt-in `require-complete-evidence` policy. [Format](../FORMAT.md#junit-evidence-policy) |
| G2 | No product command declared required properties. | **Partly resolved:** PROFILE-1 declarations are validated, and saved evidence is checked for consistency with one. A declaration-specific strict result **cannot pass**: evidence is not bound to a declaration's digest. Product runs still record no ledger. Later [resolved](#checked-recording) |
| G3 | The TUI dashboard counted a run as `property-verified` from the any-applicable-check flag. | **Resolved:** counted only for complete, satisfied, applicable, readable evidence. Run status still reads `held` for an applicable check, and the dashboard says that is not property verification. |
| G4 | Web does not check the ledger's observation digest, so a stale ledger shows as held. | Open (Web) |
| G5 | Web shows position counts and no completeness or satisfaction. | Open (Web) |
| G6 | The embedded Web bundle (`11f9bc5`, SHA-256 `39b160d8...`) has no saved-evidence view, so composed-product parity cannot be checked. | Open (M04, not authorized) |

The `v08_*` tests assert the behavior recorded for this comparison.

### Declaration reporting before M04-3

The first correction let `report --declaration` pass evidence that matched a supplied file, with
the file's digest written only into the report. Evidence records a declaration's ID and version,
not its digest, so that did not show which declaration governed the recording. It is corrected:

- `tokenscope.declaration.binding` is `unavailable` and the gate fails, with exit `1`, or `3` on
  a setup error. No campaign the product can read today exits `0` with `--declaration`.
- `tokenscope.declaration.consistency` reports separately whether the evidence agrees with the
  file.
- Each run's recorded completeness and satisfaction are the same with or without the file.
- `legacy` reporting and strict reporting without a declaration are unchanged, so the table above
  still holds. [Format](../FORMAT.md#junit-evidence-policy)

### Merged revisions

| Change | Pull request | Merge commit |
| --- | --- | --- |
| First V08 record | #47 | `d9b07b8` |
| G1, G2 declarations, G3 | #49 | `5d3a50daf72861dc0b7825937ef88e14319d76eb` |
| Unbound declarations cannot pass | #51 | `e23e36939278a274eac296463ec88e9b7c300bba` |
| Read-only scenario inventory (`tokenscope scenarios`) | #52 | `7fc635ca792751f7b9f28d3754e4c5583e6987b6` |

### Dispositions after M04-4

M04-4 adopts Framework `719fa6d`, Scan `8729686` and Web `d406fa4`
([ledger](component-updates.md#m04-4b)). Framework supplies declaration identity and checked
campaign execution, and the corrected viewer resolves the VIEW-1 contradiction.

M04-4B was accepted at product revision `498c4b26fad89f7c061cd6cb7bd96d7b563818f2`
([#58](https://github.com/Zerovant-Labs/tokenscope/pull/58), with its approval
[#59](https://github.com/Zerovant-Labs/tokenscope/pull/59)). Hosted main passed:
[CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49839572263),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49839572181),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49839572227) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49839572124).
Archive SHA-256 `661c7018deff0579b0697270ac39efb28299ef31ec1b42e053cdcb5c4bab2e08`, provenance
`4f328e627b6631e0b5af8d007574f6dbd5e6806db0149b6c40d3df6216c29e21`. Revert the #58 merge to
restore Web `e2a97ec` and leave the M04-4A Rust composition.

### Checked recording

`run --declaration` records the Framework's ledgers through `Engine::run_campaign_checked`, and
`report --declaration` reports declared scope and campaign disposition separately
([format](../FORMAT.md#required-property-declarations), [design](decisions/required-property-evidence-integration.md)).
This resolves G2 and the two blockers above. Three tests that expected `binding=unavailable` now
expect the two results. Local verification: 161 workspace tests, both Clippy variants,
formatting and 65 of 65 release checks. Without a declaration, 227 artifacts and reports from
binaries built before and after the change are byte-identical.

- Corrected core: a declared scenario that holds gives `satisfied` scope and `not_accepted`
  disposition for `INV-ACCT-001`, because of unexpected rejections elsewhere. `INV-SOLV-001`,
  alone or with `INV-CUST-001`, is not accepted either.
- A campaign of generated scenarios without rejections, declared over those with an applicable
  verdict, is `accepted`. This is an end-to-end control from `run`, with no new fixture.
- The vulnerable escrow is not accepted, including when the violation is only in an undeclared
  scenario. A missing scenario, another definition version or position, an edited declaration,
  an unestablished identity and a historical ledger are not accepted.
- Program, ELF and lock mismatches, other targets, `--spec` and batch scope exit `2`, unprepared
  programs exit `3`, and none writes an artifact. A run cancelled before the checked call writes
  nothing. Discarding partial results mid-campaign rests on Framework's verification.

### Checked recording acceptance

Accepted at product revision `b037791143a5430dda131561548bdcad336156b1`
([#50](https://github.com/Zerovant-Labs/tokenscope/pull/50), tested head `b92f179b10d760a9d43e38db6fc468187c1fac57`,
identical tree). Hosted main passed: [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49846244779),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49846244569),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49846244598) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49846244619).
Evaluation archive SHA-256 `689e03bb62a00af13842ead43c148eb1001f8fc3a4a1b5f67f114d29d7b9ced1`.

### Composed verification

Tested product `b037791143a5430dda131561548bdcad336156b1` with Framework `719fa6d`, Scan `8729686` and
Web `d406fa4` (served page SHA-256 `f85594ec2012784a…`). Eighteen artifacts were recorded or
taken from reviewed samples and read by `view`, `report`, legacy and strict JUnit, the TUI
snapshots and the viewer served by `tokenscope serve`. No surface changed a file, and the viewer
made no request after load. The CLI, TUI and JUnit comparisons are committed as `v08_*` tests.
The browser pass was a temporary Chromium harness outside this repository.

| Artifact | SHA-256 prefix |
| --- | --- |
| Recorded: declared over holding scenarios (`rec-accepted`) | `339a69b7fd275893` |
| Recorded: subset declared, rejections elsewhere (`rec-subset-rejection`) | `aeaa80226a961e64` |
| Recorded: violation only in undeclared runs (`rec-undeclared-violation`) | `44633dad3a537597` |
| Recorded: violating scenarios declared (`rec-declared-violation`) | `172c08dd11702fc6` |
| Recorded without a declaration (`rec-undeclared-run`) | `2d576210409e2dfb` |
| Derived from the first: stale observation digest (`rec-stale-digest`) | `d6d8ab83a0a38736` |
| Reviewed: bound (`sample-campaign-bound-v1`) | `199d11601a64e781` |
| Reviewed: unestablished (`sample-campaign-unbound-v1`) | `507faa980a470acb` |
| Reviewed: mismatched (`sample-campaign-mismatched-v1`) | `101de1aa9bd3bb3c` |
| Reviewed: historical, held (`sample-campaign-v1`) | `ef4ed57281d4d24c` |
| Reviewed: applicability unrecorded (`sample-legacy`) | `b69b2291ab1d8f5a` |
| Reviewed: applicability false (`sample-exact-amounts`) | `b2302e8d50ece0b4` |
| Derived: violated (`var-violated`) | `247f2ddd671339d3` |
| Derived: missing (`var-missing`) | `4a270124793054a5` |
| Derived: unknown (`var-unknown`) | `ecbeb84cd8e44439` |
| Derived: exclusion permitted (`var-inapplicable-permitted`) | `538f93badf8dd2cc` |
| Derived: exclusion not permitted (`var-inapplicable-not-permitted`) | `15351a6df4a15e25` |
| Derived: stale digest (`var-stale-digest`) | `a5b59251eb4cf01b` |

| State | `view`, TUI | Strict JUnit | Embedded viewer | Declared result (JUnit) |
| --- | --- | --- | --- | --- |
| Held | complete, satisfied, verified | passes | Complete, Satisfied | bound: satisfied |
| Violated | complete, not satisfied | fails | Complete, Violated | violated |
| Missing, unknown, exclusion not permitted | incomplete | fails | Incomplete | not satisfied |
| Exclusion permitted, none held | complete, not established | fails | Complete, unknown | not satisfied |
| Applicability false or unrecorded | unknown | fails | untested or unavailable | none |
| Stale digest | unavailable | fails | Unavailable, binding invalid | unavailable |
| Unestablished or mismatched identity | incomplete | fails, `unavailable` | Incomplete | unavailable |
| Historical ledger | complete, satisfied | passes | Complete, Satisfied, identity Historical | unavailable |
| Edited declaration | unchanged | unchanged | unchanged | unavailable |

Declared scope and campaign disposition appear only in the strict declaration report. A recorded
subset with satisfied scope and failures elsewhere is `not_accepted`, and the other surfaces
claim no disposition. The viewer states that it is unavailable. Contradictions built from the
recorded VIEW-1 projection (violated, missing, unknown, unpermitted exclusion) are flagged, and
only the affected run is withheld.

| Gap | State |
| --- | --- |
| G1 strict JUnit for required evidence | Resolved, opt-in. |
| G2 declaration and recording | Resolved by #49, #51 and #50. |
| G3 dashboard over-counting | Resolved. The count equals complete and held runs on every artifact. |
| G4 viewer ignores a stale digest | Resolved. The served viewer marks the binding invalid and withholds both summaries. |
| G5 viewer shows no completeness or satisfaction | Resolved. |
| G6 composed parity not checkable | Resolved by the comparison above. |

**Disposition: V08 accepted** against its task card: true, false and missing applicability in
CLI, TUI, Web and JUnit, required-property completeness, and no misleading verified result from
strict or interactive surfaces.

Limits that remain:

- Legacy JUnit and the text report are not property gates. On the derived `violated` artifact,
  whose run outcome still says pass, they report the run as held. A producer does not record that
  combination: a real violation fails both.
- Mismatched and unestablished ledgers read `unavailable` in strict JUnit and incomplete
  elsewhere. Neither is positive.
- The browser comparison covers Chromium only, has no manual screen-reader pass and does not run
  in hosted CI.

**V08 acceptance.** The owner accepted this receipt, with its limits, and
[#60](https://github.com/Zerovant-Labs/tokenscope/pull/60) merged as
`2c7207b0cc9da7ff2448b9d58a91d2e5ba653bde`, tree identical to the reviewed head.

**D-V08-1, corrected (presentation).** The TUI and `view` text did not show declaration binding
state or digest, so mismatched and unestablished ledgers, and a historical and a bound one,
rendered alike. `view` text, the saved Properties screen and the saved scenario context now label
the Framework's recorded `identity` and `declaration_sha256`: `bound` (marked as not an
acceptance), `mismatched`, `unestablished`, historical with no digest recorded, or unavailable
for a ledger that cannot be read. Evidence without a ledger renders as before. No verdict,
completeness, satisfaction or artifact changes. Regressions use the reviewed declaration identity
samples. A digest field that is not a SHA-256 is shown as `malformed`, never printed or called bound. 165 workspace tests, both Clippy variants and formatting passed locally.

| ID | Disposition | What remains |
| --- | --- | --- |
| V08 | ACCEPTED | D-V08-1 is corrected. |
| V09 | NOT ACCEPTED, eligible | Composed import and report accuracy: schema validation, no side effects, exact large integers, missing and malformed input, legacy artifacts and safe text. |
| TUI12 | NOT STARTED | Unchanged. |
| TUI15 | NOT STARTED | Unchanged. |

**Next eligible assignment:** V09.

## D-V09-1 — Safe text rendering (corrected across the composed product)

Planning revision TS-R2-7CB93BB6-P01, base `fd978b001b76da257b8da06f81719fa2e106cdbe`. V09 verification
found that some text outputs printed strings from untrusted files without escaping them. **V09 is
not accepted.**

**Corrected here (Master).** `view` text, `declaration`, `corpus list`, `sbf-run` text,
`inspect --spec` target names and usage messages now show control and direction characters as
visible escapes, so a value cannot drive the terminal or start a line of its own. Identifiers that
share a line with stated values also have runs of spaces escaped. The renderer's own line breaks
and layout, ordinary Unicode, JSON output, evidence bytes, verdicts, dispositions and exit codes
are unchanged. 171 workspace tests, both Clippy variants, formatting and 65 of 65 release checks
passed. Outputs for reviewed samples match the previous build; `sbf-run` account maps print in a
varying order both before and after.

**Framework, adopted in M04-5.** Framework `6dcf21d` escapes its text and Markdown reports
([ledger](component-updates.md#m04-5)). The V09 hostile artifact was repeated on the composed
product: no terminal control or direction character reaches any text output and no value starts a
line. Markup stays inside code spans or is entity-escaped.

**Rerun on M04-6** (Framework `50425c1`, Scan `258fa46`). The hostile artifact was repeated on
`view`, `declaration`, `corpus list`, both TUI screens and every `report` format. `scan` text was
run against a local mock RPC with a hostile server error and a hostile IDL. No text output
carries a terminal control or direction character, and no value starts a line. Framework now also
shows invisible characters and runs of spaces in its reports.

**Remaining limits.** Scan leaves zero-width spaces and runs of spaces as they are. A very long
value can still wrap in a narrow terminal.

## V09 — UI import and report accuracy

Comparison first taken at `fd978b001b76da257b8da06f81719fa2e106cdbe`. The rendering row is
updated from the M04-6 rerun. The other rows rest on the committed tests, which pass at this
composition (171), and on 56 selected tests of the pinned Web suite run against the served page,
whose bytes are unchanged. The Web run was a temporary Chromium harness outside hosted CI.

| Criterion | CLI | TUI | Embedded Web | Result |
| --- | --- | --- | --- | --- |
| Owned reviewed fixtures | yes | yes | yes | Met |
| Schema validation | versions and kinds rejected | same | newer schema, wrong type and kind rejected | Met |
| Read-only import, no execution | `view_*` tests | saved view and comparison never run or write | no request on import | Met |
| Original evidence preserved | bytes unchanged | bytes unchanged | original downloads byte for byte | Met |
| Exact large integers | past 2^53 and 2^127 | exact amounts | exact digits on screen and export | Met |
| Missing and unavailable fields | stated | stated | stated | Met |
| Malformed, unsupported, oversized | exit `2`, escaped message | rejected | rejected without page error | Met |
| Historical and legacy artifacts | readable, not promoted | same | same | Met |
| Safe rendering of untrusted text | escaped, including `scan` | sanitized | literal text | Met, with the limits above |
| Integrity and comparison eligibility | source digest shown | ineligible comparisons show no differences | altered packages and incomparable sources refused | Met |
| Declaration identity | binding and digest | binding and digest | binding and digest | Met |

**Disposition: V09 ACCEPTED** by the owner against its original task card, with the limits
recorded above. D-V09-1 is corrected across the composed product.

### M04-6 acceptance

Accepted at product revision `1663b75d56c9491c60a84a11f7824d14a4bba6f9`
([#65](https://github.com/Zerovant-Labs/tokenscope/pull/65), with its approval
[#66](https://github.com/Zerovant-Labs/tokenscope/pull/66)). Framework
`50425c1d1cfd5f2bbed8545c1249974d32f16942`, Scan `258fa46487c68e9142856b6c29874eddecff7f1a`, Web
`d406fa49f6fa814fb7a768fc2c453e1d15c042da`. All four hosted main workflows passed:
[CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49878865194),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49878865319),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49878865232) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49878865138).

| Evidence | SHA-256 |
| --- | --- |
| Product `Cargo.lock` | `580bf4d6d021265eb3d61e25316226bce950ee92e7f2a5ba59d0437edcc8968b` |
| Evaluation archive (20,182 content files, 516 packages) | `fe93d3e151da0bbd61ca87ba79aaed5d5eca4eea7c14c29b1889fdc83d964225` |
| Archive provenance | `27b2e4c59280eb20804feb097e7df2dd6296525ce834af17b64f86c01dbc203f` |

## TUI12 — Read-only generic configuration preview

Planning revision TS-R2-7CB93BB6-P01, base `471a63e9605001d5fad9fb4508bb0ecb56f4e192`.
`tokenscope tui --spec` loads, validates and shows a local generic spec without deploying or
executing it ([design and behavior](decisions/local-generic-configuration.md#read-only-preview-as-implemented)).
Generic execution stays disabled.

The product lock changes by one dependency edge, to `0afe362c5b47699a5f4f947cf8341cae9b033997cfa0aa7457e8a3a13fa19b35`. Component pins and package
identities are unchanged. **A required-property declaration that names the previous lock is
refused by this build** and needs the new digest.

Local verification: 177 workspace tests, both Clippy variants, formatting and 65 of 65 release
checks. Under a pseudo-terminal the preview restored the terminal on `q` and on `SIGTERM`.

Not checked by the preview: deployment limits and whether a program loads. Not provided: a memory
ceiling, an interrupting deadline, or filesystem and network isolation.

## TUI15 — Coverage evidence view

Planning revision TS-R2-7CB93BB6-P01.

**TUI12 acceptance.** [#48](https://github.com/Zerovant-Labs/tokenscope/pull/48) merged as
`a9bc6dd6dfd5972ce38c61bb986a55fbd2a82619`, tree identical to its checked head. All four hosted
main workflows passed: [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49891021279),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49891021662),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49891021205) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49891021413).
Evaluation archive SHA-256
`4a2ee2b666b86bdb6e6274572395a8ed1b77acf9a27a308e2aea59abbd23dd92`. Generic terminal execution
remains disabled.

**TUI15.** The saved Execution inspector shows a run's recorded OBSERVATION-1 instruction
coverage: a summary line near the top and, at the end, the record version, collecting runtime,
retention limit, truncation and, for each binary, program ID, ELF SHA-256 and exact location
ranges. No percentage or completeness is stated.

- A missing record reads *not recorded (collection disabled or unavailable)*. The saved format
  has no field that tells those two apart. It is never shown as zero.
- Reading a campaign does not validate coverage records, so the view applies Framework's
  `InstructionCoverageObservation::validate` and shows nothing from a record that fails it.
- Identity compares the record's program and digest with the run's own recorded fingerprints. It
  flags a difference and says when there is nothing to compare. It verifies no program file.
- Only the saved view changes. No key, screen, live behavior or artifact changes.

Local verification: 182 workspace tests, both Clippy variants, formatting and 65 of 65 release
checks.

## A05 and O13 — Owner acceptance

Planning revision TS-R2-7CB93BB6-P01. The owner accepted
[A05](decisions/service-boundary.md#acceptance) as architectural policy and
[O13](operations/service-access.md#acceptance) within the local provider's scope, with the limits
each records. Neither activates hosting or execution. The A05 and O13 prerequisites of Web's
`WEB23` are met. Other tasks that name them still have their own prerequisites and gates.

## Owner acceptance of reviewed tasks

Planning revision TS-R2-7CB93BB6-P01. The owner authorized acceptance of the 27 tasks that the
read-only review classified as acceptance-ready. Each keeps its original acceptance scope. The
evidence revision is `99021e244631bf1b441384d5214502bb8ee3067f` unless the row names a delivery
record only. The review read records, criteria, delivery pull requests and hosted test results.
It did not re-exercise each behavior. No acceptance here covers a partial task, an unverified
operational requirement or a risk decision.

| ID | Accepted scope | Evidence | Limitation |
| --- | --- | --- | --- |
| A01 | Shared local application boundary | #16; static review | Describes base `8d5dbb2`, before later TUI work |
| O01 | Authorized scope and rules of engagement | #18; scope record template | Template only; no engagement |
| O10 | Execution isolation: policy and acceptance | #23; container smoke | No workload environment authorized or independently verified |
| O24 | Commercial assessment catalog | #44 | Nothing is offered; needs O23, channel, rates and pilot |
| S15 | Security regression governance (RG-1 1.0) | #45 | No release candidate or property set declared |
| V17 | API contract tests | #24; contract and denial tests; Web consumer suite | Loopback; no TLS or proxy |
| D08 | Company assessment methodology | #18 | Method only |
| D13 | Architectural decision records | #21 | Its note on open A01/A05 acceptance is historical |
| R14 | Supported platform policy | #20; R16 platforms | Evidence is per revision; no hosted macOS run |
| M01 | Read-only evidence contract adoption | #33; hosted tests at `99021e2` (182 passed) | Local import only |
| M02 | FORMAT and compatibility adoption | #32, #72; compatibility tests | — |
| M03 | Local HTTP boundary verification | #24; contract tests; container run | Public mode is opt-in |
| E10 | Cancellation parity | #37; hosted tests at `99021e2` (182 passed) | A scenario in progress is not interrupted |
| TUI01 | Dashboard | #38; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI02 | Scenarios | #39; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI03 | Execution | #38; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI04 | Findings | #41; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI05 | Token configuration | #42; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI06 | Invariants | #41; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI07 | Corpus | #39; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI08 | Reports | #43; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI10 | Read-only generic campaign import | #34; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI11 | Shared evidence rendering | #35; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI13 | Parallel progress and cancellation | #37; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI14 | Comparison view | #46; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |
| TUI16 | Layout and accessibility | #38; hosted tests at `99021e2` (182 passed) | Tested by automated snapshots; no manual accessibility review |
| TUI18 | No data loss or hidden side effects | #43; hosted tests at `99021e2` (182 passed) | Records and tests reviewed; not re-exercised manually |

### Corrections accepted

Verified against each original criterion at `a24f0f5b5ee3ac59483b1a967c5d2b0ad372b7bf`, whose
CI, live demo and invariant audit passed.

| ID | Merged | What was corrected |
| --- | --- | --- |
| O03 | #74 | Declaration, property and disposition capabilities stated as delivered |
| O04 | #74 | Definition version, digest and binding recorded when a declaration was used |
| O06 | #74 | Retest comparability includes definition version and declaration binding |
| D04 | #75 | Commands and modes added; Web contract links at the then pinned revision. `docs/http-contract.md` needed no change |
| D06 | #75 | Comparison, preview, binding and coverage described |
| TUI09 | #76 | Help names all modes, size limits and evidence caveats; 183 tests |

### Not accepted

- **R07.** Its criterion is a handoff against the selected candidate. None is selected.
- **D02.** `docs/roadmap.md` still calls `8d5dbb2` the current baseline, and the status wording in
  `README.md` rests on historical runs. `docs/release-candidate.md` and `SECURITY.md` are current.
- O11, O12, O14, O18, O21, V18 and R15 stay partial. S07 and D09 stay blocked.

### Framework Q18 and V13

Accepted by the owner within macOS arm64 AddressSanitizer scope. Framework
[#35](https://github.com/Zerovant-Labs/tokenscope-framework/pull/35), main
`517d5d4d60451017fbe4951164f6c750d5029700`,
[hosted main](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49909578526)
passed. Only fuzz tooling and documentation changed, so the product stays on Framework `50425c1`.

- Local evidence, not hosted: eight first-party wrappers, `nightly-2026-12-15`, instrumented
  standard library, 6,186,089 executions, no crash or sanitizer report.
- Unverified: x86-64 Linux and every other host under AddressSanitizer, leak detection, on-chain
  code and native code built by dependency build scripts. The hosted job fuzzes without a
  sanitizer. About eight minutes of fuzzing supports no claim of freedom from memory errors.

### M04-7 acceptance

Accepted at `62a1c1a00eef38ca82929543bea1a03b5b750190`
([#78](https://github.com/Zerovant-Labs/tokenscope/pull/78), with its approval
[#79](https://github.com/Zerovant-Labs/tokenscope/pull/79)). Web
`bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777`; all four hosted main workflows passed.
Evaluation archive SHA-256 `f0eb745cfceddeec98dcc812c0194f22edbca93330ef5f40838055544c98bf94`, provenance `1a8f6defe6f7f4188ccdd09d5087e798066026b1cdeba1a121c609ebcd3b5c47`. [Ledger](component-updates.md#m04-7)

### Planning progress

| State of the 246 canonical tasks | Count |
| --- | --- |
| Completed or accepted | 97 |
| Implemented, acceptance not reviewed (component repositories) | 82 |
| Blocked by another task | 25 |
| Blocked by an owner decision | 20 |
| Deferred research | 9 |
| Reviewed, partial | 7 |
| Reviewed, requires correction (R07, D02) | 2 |
| Reviewed, blocked (S07, D09) | 2 |
| Partial upstream (R10) | 1 |
| Recurring (M04) | 1 |

The counts classify evidence on record. The 82 were not reassessed, and blocked tasks were not
recomputed after these acceptances. WEB23 is counted as completed: Web's
[deployment policy](https://github.com/Zerovant-Labs/tokenscope-web/blob/bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777/docs/deployment.md)
records the owner's acceptance.

## Component acceptances

Planning revision TS-R2-7CB93BB6-P01. The owner accepted the tasks below from component reviews.
**None of these reviews is independent**, and none re-executed every behavior or audited each test
body against its criterion. Acceptance stays within each original scope and the limit stated.

### Web: 19 tasks

Reviewed at `bbd298a`. Common verification: 139 standalone Chromium tests in the
[Web main run](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49908915624), 183 product
workspace tests and 70 composed Web tests during M04-7. Common limits: Chromium only; no manual
screen-reader assessment; VIEW-1 is not campaign acceptance; no customer authorization or workload
containment; no deployment; large imports block about 0.4 s near 32 MiB.

| ID | Implementing merge | Evidence | Limitation |
| --- | --- | --- | --- |
| W01 | a95720c (PR3) | adapter + sample manifest tests; http-contract-v1.md | mock/synthetic responses |
| WEB01 | dfe3e05 (4) | catalog, figure-source and contact tests; page text read | behavior summary omits some newer supported extensions; matrix is correct |
| WEB03 | 65e057d (5) | metadata tests | some states synthetic |
| WEB04 | 65e057d (5) | comparison-state tests | synthetic where no SC03 sample |
| WEB05 | 89128f9 (6) | batch tests | saved batch carries no check list or SARIF |
| WEB06 | 89128f9 (6) | library and F01 manifest tests | validates only fields read; memory only |
| WEB07 | 70063c6 (7) | scenario tests; V08 cases (79655ea) | partly synthetic |
| WEB08 | 70063c6 (7) | trace tests | CPI tree shown as depth-indented list |
| WEB09 | 70063c6 (7) | finding tests | review status is not recorded in the artifact |
| WEB10 | 443ffc6 (8); 79655ea, e2a97ec, bee5726 | catalog, V08, identity and matrix tests | catalog digests cannot be recomputed |
| WEB11 | 443ffc6 (8); 79655ea, e2a97ec | disposition tests | synthetic reports, no X28 sample consumed |
| WEB12 | 1afaaab (10); e2a97ec, d406fa4 | export, package, VIEW-1 tests | no PDF (none approved); package fixtures synthetic |
| WEB13 | 1797bb1 (11); df308f1 | corpus tests | results only from opened campaigns |
| WEB14 | 1797bb1 (11); df308f1 | comparison tests | fail-closed: only campaigns can be eligible; report kinds never yield measurements |
| WEB15 | 1797bb1 (11) | coverage tests; its contract 93b2e89 is now inside pin 50425c1 | synthetic coverage fixtures |
| WEB21 | 27ef5ff (12); 7e75b75, df308f1, b375776 | state, a11y, contrast, width tests | contrast skips gradient text; 3 min deadline is a choice |
| V16 | 27ef5ff (12); b375776 | same suite | one keyboard test was racy until PR20 |
| D07 | 1afaaab (10); bee5726 | guide table lists all 17 readers | names d406fa4 for V08/V09 (true, historical) |
| WEB22 | dfe3e05 (4); 72cd374 (17) | measurements; exact-integer import 514->396 ms | one host; no file split (not justified) |

WEB23 was accepted earlier and is not repeated. WEB12, WEB21 and V16 were already counted as
completed; these rows add their receipts.

### Framework: 50 tasks

Reviewed against main `517d5d4`, whose
[hosted run](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49909578526) reports 478
tests passed. The product pin stays `50425c1`. The review read receipts, pull requests and static
checks. Q18 and V13 are recorded above.

| ID | PR / checkpoint / merge | Evidence | Limitation |
| --- | --- | --- | --- |
| A02 | #3 / 678443e / 33281b7 | static checks: links, corpus hashes; no runtime run by design | contract only |
| Q04 | #4 / 66b2328 / 9246340 | 18 core, 38 invariant, 35 model tests | legacy runs have no per-property history; identity binding tightened later (#30-#32) |
| Q22 | #4 / 4e1298d / 9246340 | 12 report, 103 targeted tests; redacted sample digest | IDs and totals can correlate exports; source check needs trusted campaign |
| A04 | #5 / 56454bf / 8613683 | 35 model, 15 report tests | 32 MiB input cap; legacy batch identity unknown |
| Q21 | #5 / d1f8db3 / 8613683 | 16 report, 18 core tests; later escaping fixes #33, #34 | unsupported needs explicit evidence |
| F01 | #5 / e2041b5 / 8613683 | 6 samples with digests; 6 read-only consumer tests | synthetic/owned samples; no behavior certified |
| A03 | #6 / b49586d / 07b7e46 | 38 model tests; synthetic declaration digest | issuer content and Scan integration out of scope |
| Q23 | #6 / 4aa2a25 / 07b7e46 | 43 invariant, 38 model, 16 report, 18 core tests; catalog digest | sample runtime lock unavailable; matched identity uses synthetic provenance; no batch assessment |
| D03 | #6 / c964dd0 / 07b7e46 | documented declaration decoded and assessed | synthetic identifiers |
| D05 | #6 / 55fee6b / 07b7e46 | counter and link checks; Master FORMAT.md documents required_property_evidence | docs/invariants.md omits later opt-in invariants |
| Q05 | #7 / 7d8bf83 / 5152f60 | 17 report tests | opt-in; legacy JUnit default |
| Q06 | #7 / 43b1e9b / 5152f60 | 4 adapter, 16 generic SBF, 43 invariant tests | opt-in adapter API; no product ingestion |
| E14 | #8 / 5356d71 / 3b7e039 | 2 build-provenance tests with real fixtures, synthetic runtime metadata | features/limits need host-supplied values; else unknown |
| Q12 | #8 / 03428b4 / 3b7e039 | 9 replay/shrink, 2 provenance, 18 core tests | strong equality needs known identity |
| E15 | #9 / d7b1fce / 66151c2 | 19 report tests: access, tamper, redaction | trust digest and authorization come from caller; 32 MiB, 64 members |
| F02 | #9 / 78a4189 / 66151c2 | 38 model, 21 report tests | numeric diffs only for bound campaigns/traces |
| E17 | #10 / f4b7da8 / 50812a6 | 38 model, 1 core test; one Darwin child sample | adapter CPU/RSS unavailable; timing opt-in |
| S14 | #10 / 3c4e296 / 50812a6 | 7 malformed-input, 5 fuzz-target tests; reader memory bound later (#29) | service sandboxing and authorization are Master's |
| R10 | #11 / 1f0dbcd / d5047b8 | locked-edge review, audit at DB 94bf588; lock c61b81be unchanged | no compatible fix for Dalek 4.1.3 or crypto-bigint 0.5.5; risk acceptance is a separate owner decision |
| R12 | #11 / 0e260b0,84ac6ff / d5047b8 | hosted rerun passed; audit passes on current main | text says ecdsa RUSTSEC-2026-0675 is reported; advisory withdrawn 2026-12-15 (crate still yanked) |
| R13 | #11 / 8eb31f2 / d5047b8 | 4 warnings matched with owner and trigger; same 4 in hosted fuzz-lock report | installer graphs separate |
| E11 | #12 / 1d8c314 / 11a602b | identical canonical digests Darwin arm64 and Ubuntu x86-64 (run 49481748025) | 2 controls; Linux result recorded in PR only; artifact expires 2026-12-29; Darwin captures not retained in repo/CI |
| V14 | #12 / 554f56d / 11a602b | verifier run on Darwin pair and Darwin/Ubuntu pair; 21 core tests | same retention limit as E11 |
| E13 | #12 / 6cb6062 / 11a602b | owned Agave 3.1.11 validator receipt 07f7f171; 21 core tests | distinct runtime versions; validator receipt not retained in repo/CI; not re-runnable in CI |
| X25 | #13 / 39acaef / 3cccaf2 | 28-row inventory keyed to ELF b2a7ce1e | interface newer than ELF |
| X26 | #13 / 6df3a6b / 3cccaf2 | 66 pairs run, 65 accepted, 1 expected rejection | pairs only; ELF accepts NonTransferable+ConfidentialTransferMint against interface rule (inconclusive) |
| D10 | #13 / 2662323 / 3cccaf2 | dated scope; hosted Linux now runs the tests | 'Linux x86-64 unmeasured' line is out of date; fix with V15 |
| X27 | #14 / 58ac1c0 / 20ec239 | 42 model unit, 7 integration tests; sample digest | stances not evaluated by module (later via S06); no ELF identity check |
| E20 | #15 / 2aef5a6 / df4d6e0 | 3 baseline processes, values published; 5 verdict controls | one runner (Apple M2); escrow paths not re-measured; no CI baseline or gate |
| V22 | #15 / f8dc721 / df4d6e0 | unchanged, altered CU, other CPU, faster baseline, noisy controls | same-runner comparison only |
| D11 | #15 / a6c246d / df4d6e0 | methodology and evaluation guide | one runner |
| Q10 | #17 / 2521c6a / bd7922b | 44 model, 12 differential tests; negative controls | covers the reference model; generic-target actions unsupported; reviewer should confirm that meets 'generic model' |
| Q19 | #17 / 8ce2e4e / bd7922b | relations with negative controls | example-based; demo escrows only |
| V12 | #18 / 2f08a5d / 831ab8a | 8 wrappers x 60 s, about 21.2M executions, 5 deterministic tests | stable, no sanitizer; earlier revision; not listed as accepted by Master |
| X03 | #20 / 40ae959 / 20eb94e | allowed and denied transitions with state | single harness authority; multisig untested |
| X04 | #20 / 9304809 / 20eb94e | 15 default-state tests incl. fee and pause compositions | some rejections lack a specific code |
| X05 | #20 / 1c2a009 / 20eb94e | 9 pausable tests | some rejections lack a specific code |
| X15 | #22 / 32d3b3d / bd30c0e | real-ELF tests, hosted Linux | no validator run |
| X16 | #22 / 84ddd47 / bd30c0e | denial plus mutable control | no validator run |
| X17 | #22 / 41a12a0 / bd30c0e | authorization and supply preconditions, denial and closure | no validator run |
| X18 | #22 / 5fdbcc0 / bd30c0e | balance reconciliation, rollback | mint-only reallocation asserted as rejected only |
| X19 | #23 / a631663 / e8298d7 | named clocks and rates vs interface crate | f64 display inexact above 2^53 (recorded exclusion) |
| X20 | #23 / b897f7a / e8298d7 | rounding boundaries, raw values kept | conversion not invertible |
| X21 | #23 / 580602f / e8298d7 | contents and authority, denials | Emit not exercised; under-funded realloc untestable |
| X22 | #23 / 81f444c / e8298d7 | sizes to u64::MAX, denials | member removal not exercised; ELF accepts foreign pointer (observed) |
| S01 | #25 / 341332e / 0b17939 | model-based lifecycle test; 51 invariant tests | opt-in; conservation only for fully tracked assets; closure at executor level |
| S02 | #26 / 9700178 / 9a369f1 | ledger reconciled with real fee-bearing vault | synthetic model; opt-in INV-RECON-001 |
| S04 | #26 / 04b571f / 9a369f1 | fee and scaled display matched runtime | runtime f64 differs at u64::MAX |
| S05 | #26 / b579e8f / 9a369f1 | CollateralPool reconciled on two real mints | no oracle, interest, time or multi-step liquidation |
| S08 | #27 / d87586f / 93b2e89 | 5 rollback/recovery acceptance tests | one local runtime; no validator, fees, concurrency or compute exhaustion |

**Later Framework handoff.** Main `1f92349` corrects E12, V15 and R12's text and adds finding-level
and report-level evaluation ([hosted run](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49922632840):
481 passed). Only documentation, tests, evaluation fixtures and the fuzz script differ from the pin,
so nothing is adopted. Raw E11 and E13 evidence is preserved in the owner's local evidence folder,
`SHA256SUMS` `ebe818a767d5de981a357ab7d41d3947d447c39a50a8b31d8bb0a5c353082cff`.

Ready and not yet accepted: Q14 and X06 (re-export deviations approved), E12 and V15 (corrected),
Q24 and V20 (criteria reported met on synthetic data whose labels share an author with the code;
the owner's conditional acceptance reached this ledger only through a relay).

### Scan: 7 tasks

Reviewed at `258fa46`, Framework `50425c1`, by the session that wrote Scan PRs 13 to 16. Receipts
were reused: 42 local tests and
[Scan main CI](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49873286255). Nothing was rerun.

| ID | PR | Evidence | Limitation |
| --- | --- | --- | --- |
| SC02 | 17 | 47 local tests; [PR](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49919963563) and [main](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49920741674) CI | `ok` means at least one amount compared, not all; a program refusal is recognized only from custom code 6000 |
| SC01 | 3 | Field tables; mocked timeout and null tests | A typed round trip loses omitted versus null |
| SC03 | 5 | Manifest, 3 samples, digests | Unscored sample is constructed; producer revision `576e302`; SC02 applies |
| SC04 | 5 onward | Mocked RPC, malformed input, legacy consumers | No regression for the SC02 cases |
| SC05 | 6, 14, 16 | Own lock reviewed, no exceptions | Advisories open; full audit output not retained; no review date; no audit job in Scan CI |
| E16 | 7 | Verified, observed and unavailable asserted | "Verified" is a caller-authenticated digest match; synthetic only |
| X28 | 10, 11 | Scoped dispositions from digest-checked inputs | Caller supplies trusted digests; synthetic fixtures; no product consumer |

SC02 corrected a path that recorded success with no accounting comparison, and is adopted in
[M04-8](component-updates.md#m04-8). Scan confirmed SC03, SC04 and X28 evidence after it. Neither the
review nor the correction had independent human review. S10 stays partial. S11 is corrected in [S11 and the operational readiness batch](#s11-web17-and-the-operational-readiness-batch).

### M04-8 receipt

Adopted at `59def88a9552f79d7200adcc08abc4f9b557f238`
([#84](https://github.com/Zerovant-Labs/tokenscope/pull/84), with its approval
[#85](https://github.com/Zerovant-Labs/tokenscope/pull/85)). Scan `e1f3606`, product lock
`d9fb11ebb853ad3ff348c01856b19e51e2936905335ed3a1614057bcd2b31b3b`.

- Hosted main: CI (183 tests, 65 of 65 release checks), container and evaluation source, live demo
  and invariant audit passed.
- Evaluation archive SHA-256 `0844772b7087f1c09df1824a8921f35307832f40ca93209649ba0ad909eec828`,
  20,187 content checksums verified; provenance
  `6e79fd6af048684158763c796135bfdcccbae14861923aeb1c5810854950a65f`.
- Rollback: revert the adoption and its approval. [Composed results](component-updates.md#m04-8)

### R07 and D02

Reassessed against the nominated candidate under the owner's authorization to accept them if
their criteria are met. The handoff names the candidate and separates local, hosted and
unpublished evidence (R07). The five D02 documents describe it, with hosted success and the audit
qualification. Both are accepted. R04's receipt is recorded and awaits acceptance. R19 and V11 are
open.

### Progress

[Task dispositions](planning/dispositions.md) holds all 246 rows: 201 completed, 21 partial, 7 blocked by another task, 9 deferred research, 1 awaiting acceptance, 3 excepted for 0.2.0, 1 blocked by owner decision, 2 blocked (reviewed), 1 recurring maintenance.

## Further owner acceptances and RG-1 decision

Planning revision TS-R2-7CB93BB6-P01.

| ID | Scope and limitation |
| --- | --- |
| R04 | Candidate `b3df807` and its archive `1919aee4…d2e0` only. Built on the development machine with its toolchains and download cache; not independent. |
| D12 | Changelog, contributor guide and format reference as delivered in #72 |
| E12, V15 | Framework documentation corrections in #36. Read, not re-measured. |
| Q14, X06 | With the approved out-of-claim re-exports. Original limits stand. |
| Q24, V20 | Synthetic data; labels share specification and author with the code; several invariants have no violating real run; escrow model only |

**RG-1.** The owner chose to correct the evidence: Framework records why a position is
inapplicable, Scan aligns, and M04-9 adopts it. The declared property set is not narrowed and no
exception is granted. [Frozen scope and cases](security/rg1-regression-cases.md). Candidate
`b3df807` and its archives stay as historical evidence and are superseded for release once the
correction is adopted. No release and no RG-1 approval is authorized.

## O15 to O17 acceptance, and WEB18 to WEB20

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed.

- **O15, O16, O17**: the owner accepts the synthetic implementation scope at Web revision
  `983cec35df7c73695883bced61ff7309cc377320`. All documented production limitations remain, so the
  tasks stay partial.
- **O19, W02, WEB16**: the owner accepted them for internal synthetic development on the
  condition that Web [#28](https://github.com/Zerovant-Labs/tokenscope-web/pull/28) merges. **That
  condition is met:** #28 merged on 2026-12-17 as `b6bd233`, with the same head (`572f747`) the
  owner reviewed. This is not operational or production acceptance. Master has not adopted this Web
  revision; the pin stays at `9f01a08` until a later M04.
- **WEB18, WEB19, WEB20**: synthetic-only implementation is now sequenced, in prerequisite order
  (WEB18 after WEB16; WEB19 after W02; WEB20 after O17, W02 and O18). O23 and every original
  production acceptance requirement stay. O18 remains partial.

## S11, WEB17 and the operational readiness batch

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **Web #28 and #29.** [#28](https://github.com/Zerovant-Labs/tokenscope-web/pull/28) merged as
  `b6bd233` and carries O19, W02 and WEB16. [#29](https://github.com/Zerovant-Labs/tokenscope-web/pull/29)
  (head `7c36d2c`, draft, not merged) carries WEB18 to WEB20 and a synthetic local demo. Its 74 service
  tests and 6 workspace browser tests were run by its implementer only. It notes that O08, O09 and O18 are
  partial, so WEB19 and WEB20 inherit that. Master has adopted neither revision.
- **Scan #20 (S11), merged as `66b3105`, not adopted.** It adds a local `Monitor`: subscriptions,
  finalized-slot collection, persisted change history, stale-report detection and notification events,
  with Monitor events version 1 beside unchanged SCAN-V1 reports. It has no scheduler, delivery channel,
  hosted service or retest, live RPC collection had not been exercised at merge (one devnet sample is
  recorded below), and its handoff reviewer is
  pending. **Correction:** the earlier ledger line "no collector, delivery or persistence" is outdated. The
  collector and persistence exist; delivery does not. S11 is awaiting acceptance, not partial. Master
  adopts it in a later M04.
- **WEB17 authorized**, synthetic only, on the existing Monitor events v1 contract and its approved sample
  (`events.json`, SHA-256 `d4eb4ba9…d1b0`). No new contract, scheduler, delivery channel or automatic
  retest. Web shows `unverifiable` as unknown. O23 stays open.
- **Operational readiness batch (O18, O20, D09).** Existing measurements are reused, not repeated. New:
  [`scripts/monitor-service.py`](../scripts/monitor-service.py), a local alert evaluator for seven alerts,
  with a stub-provider test in CI and one hand run against the current debug build; an
  [incident exercise plan](operations/incident-exercise.md); and updated runbooks. Thresholds are local
  defaults, not approved. No hosted alerting, uptime target, notification channel or exercise exists.
  **O18 and O20 stay partial; D09 stays awaiting acceptance.** The exercise has not been held and no
  independent responder is claimed.
- **Unchanged:** C07 stays deferred. O23 stays open.

### WEB18 to WEB20 acceptance, WEB17 pending, and the second readiness step

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **WEB18, WEB19, WEB20**: the owner explicitly accepts them for internal synthetic use at merged Web
  [#29](https://github.com/Zerovant-Labs/tokenscope-web/pull/29) (merge `4ec619a`, head `7c36d2c` as
  reviewed). The tasks stay partial: WEB19 and WEB20 inherit partial O08, O09 and O18, and O23 and every
  production requirement remain. Master has not adopted this Web revision.
- **WEB17**: accepted for internal synthetic use at merged Web
  [#30](https://github.com/Zerovant-Labs/tokenscope-web/pull/30) (merge `d58ed88`, head `220a09c`; hosted CI
  run 50135195747 passed). The correction limiting the organization export to the requesting account's own
  notice settings is in the merged revision with a regression test, which I confirmed in the test source.
  Web's handoff reports 81 service tests, a 320px Chromium test and a demo test, and that it consumes the
  approved Monitor events v1 sample (`d4eb4ba9…`). The task stays partial: the service checks event shape
  only and cannot confirm that a real monitor produced an event; there is no polling, hosted monitoring,
  delivery channel or automatic retest (events keep `requires_human_approval`); browser coverage is Chromium
  only with no screen-reader pass; O08, O09, O15 and O16 stay partial; O23 remains. Master has not adopted
  this Web revision, and I did not re-run Web's tests.
- **S11 and WEB17**: Scan's implementation (#20, `66b3105`) is complete for its local scope and is the
  producer for WEB17. Its limits carry over unchanged. Live RPC collection was unexercised at that time (see the devnet
  evidence below) and the handoff
  reviewer is pending.
- **O18, O20, D09 (second step)**: the monitor now ends each run with an availability summary of that run,
  not an uptime measurement. `scripts/check-exercise-record.py` (with a test) validates the O20 outcome
  record, rejecting gaps, secret-looking values and an independence claim without a named independent
  observer. [`docs/operations/README.md`](operations/README.md) indexes the runbooks. The exercise is still
  not held, so O20 stays partial and D09 awaiting acceptance. No other task was eligible without O23, an
  owner setting or a responder.

## O11, O12, V18 acceptance, S11 review and M04-11

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **O11, O12, V18**: the owner accepts them within their documented Linux and container test scope (hosted
  `ubuntu-24.04` x86-64 run `50101927628`, the published `v0.2.0` binary, benign fixtures, no deployment). The
  limits stand: hostile workloads, a program executed through the provider, per-tenant quotas, other hosts and
  deployment values are not verified; the worker's network and filesystem are not isolated; and hosted
  execution stays disabled. The tasks are complete within that scope. [Limits](operations/workload-limits.md) ·
  [Isolation](operations/workload-isolation.md).
- **S11 reviewed, not accepted.** Against "subscribed public metadata, program digest and authority or
  configuration change notifications; mark prior reports stale, human-approved retests only": subscriptions with up
  to 32 configuration accounts, the `elf_sha256`, `upgrade_authority` and `configuration_sha256` fields (and
  loader and deploy slot) as change events with a sequence cursor, `stale` freshness restored only by
  `accept_report`, and a single `requires_human_approval` retest policy are present in Scan's source and tested
  with a mocked source. The one gap then was that **live RPC collection had never been exercised**, so the criterion's
  reading of public chain metadata is not demonstrated end to end. The handoff reviewer is also pending. S11 stays
  awaiting acceptance. A bounded read of a public program through the finalized read would close the gap, and it
  needs a decision because it calls an external RPC endpoint.
- **M04-11** adopts Scan `66b3105` because its library enters the product build. Web `d58ed88` is **not**
  adopted: `web.html` is byte-identical to the pinned bundle and the customer workspace is outside the
  distributed product. The export approval is unchanged, so the exporter refuses the new Scan pin until the
  owner approves it. [Receipt](component-updates.md#m04-11).
- **Next unblocked.** After recalculation no master task is both unblocked and implementable without an owner
  decision, a signed release or responders. O18 and O20 wait for hosted settings and an exercise; R15 needs a signed
  release. S06 (Framework) and S10 (Scan) have no unmet prerequisite but belong to those repositories, so Master
  can only assign them. O23 remains open.

## Q24 and V20 accuracy evidence, and S11 devnet evidence

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **Q24 and V20 (Framework [#41](https://github.com/Zerovant-Labs/tokenscope-framework/pull/41), merge `d94fe37`).**
  Measured locally on 2026-12-18 (macOS arm64, Rust 1.99.0, targeted tests only), as reported by the Framework
  session. I did not re-run them. Divergence detector, 72 items: 17 true positives, 55 true negatives, no false
  positive or negative (sensitivity 17/17, 95% Wilson 0.816 to 1.000; specificity 55/55, 0.935 to 1.000).
  Invariant step verdicts, 13 invariants, 1,638 verdicts: 48 TP, 1,590 TN, 0 FP, 0 FN. Reported findings, 936
  pairs: 43 TP, 893 TN, 0 FP, 0 FN. 52 synthetic cases (26 positive, 26 negative) gave no errors, and the report
  matched on run outcome 72/72, findings 43/43, state deltas 43/43 and rejection counts 72/72. **Limitations.**
  The labels are synthetic and one author wrote them from the specification the invariants implement, so this
  is not independent adjudication. Real-engine sensitivity is unmeasured for ATOM, CONS, AUTH, SYMM, PAUSE,
  FREEZE, CPI and HOOK, which have no violated steps and only synthetic cases. Items are not independent (36
  scenarios by two escrows, 13 invariants per step), so the intervals are optimistic, and zero observed errors
  is not a zero error rate. Only the two demo escrows and one host were measured. Generic targets, severity,
  finding prose and the redacted report are not covered. **Linux is not verified:** the Framework guide says
  hosted CI runs `finding_accuracy` on Linux x86-64, but the `framework` job was skipped on #41, so that is
  configured coverage, not an observed run. Framework will correct the wording. Q24 and V20 stay accepted
  within their earlier synthetic scope; the ledger notes now carry these limits.
- **S11 (Scan [#21](https://github.com/Zerovant-Labs/tokenscope-scan/pull/21), merge `23049e3`, docs only on
  base `66b3105`).** One read-only sample on public devnet on 2026-12-17: four finalized slots inside an
  independent `getSlot` bracket, freshness stayed `current` with no events, an unreachable source produced one
  `unverifiable` event with a null slot and freshness `unknown` with no endpoint text, freshness stayed
  `unknown` after recovery until `accept_report`, and the state file round-tripped. This addresses the live
  collection gap I found. **Not exercised:** a live change, a lagging node, rate limits, malformed responses, a
  closed program and mainnet; change detection still rests on the five synthetic monitor tests. Web reviewed
  the handoff against its WEB17 consumer and accepted with notes: its schema accepts only
  `requires_human_approval`, and subscription ids such as `sub-1` are unique only within one state file, so
  import one state file per engagement. Web's review of the handoff against merged WEB17 (`d58ed88`) found it compatible with no blocking
  defect, and recorded two discrepancies that are not fixed: Web imports whole files idempotently on
  (engagement, subscription, sequence) and keeps no cursor or gap detection, which differs from the handoff's
  "track the last sequence seen"; and Web labels an unverifiable event's Changed column "None recorded", which
  could read as unchanged, where "Not compared" is intended, and its contract text still says live collection
  was never exercised. This is an agent review from existing evidence, **not an independent human review**.
  Scan's record still shows the Reviewer as Pending.
  **The owner then accepted S11** within its implemented read-only monitoring scope, on the basis of Scan #20,
  the #21 devnet evidence and Web's review. The review is agent-based and **no independent human review is
  claimed.** Not accepted and kept separate: hosted monitoring, notification delivery, scheduling, automatic
  retests and production readiness. **Web follow-up, merged and accepted.** The owner accepted Web #31 for internal synthetic use and closed the sequence-handling follow-up. Web
  [#31](https://github.com/Zerovant-Labs/tokenscope-web/pull/31) (main `406d52e`, feature commit `449cc7e`)
  tracks sequences per engagement, shows the highest imported sequence and missing ranges, accepts out-of-order
  and partial imports, refuses a different event under an imported sequence (`409`), shows unverifiable events as
  "Not compared", documents one Scan state file per engagement and records the devnet sample. Web reports its CI
  run 50146873489 passed and 84 of 84 service tests; I did not re-run them, and it is agent verification only.
  Limits that remain: gaps are computed from stored events, so events lost before any import are invisible; the
  one-series-from-1 rule holds only with one state file per engagement and the service cannot enforce it; event
  origin is not checked; no live RPC from Web. Master has not adopted this Web revision. Scan's Reviewer field is
  unchanged by this record. The Scan pin stays at `66b3105`, because #21 changes no code.

## Lean private verification, incident exercise tooling and O23 drafts

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **Lean private verification** (private repository PR 1, merged). Receipts are reused only for an identical build-input
  digest within 7 days, and every build-input change runs in full; caches hold public material only; `fresh=true`
  disables both. Trial on product `1ffbab5`: the cold full run took 20m39s (the earlier uncached run took 26m34s), and
  an immediate second run took 24 s with its verify job skipped and a receipt naming the original run. Not measured: a
  warm-cache run with a real change, so no routine five-minute target is claimed. Checks are not selected by file.
  Documentation-only and ledger-only changes already needed no private verification, which the #113 gate showed. See
  [distribution policy](distribution-policy.md#when-pins-move-past-the-snapshot).
- **Incident exercise tooling.** `scripts/incident-exercise.py` causes the faults for injects 1 to 5 and drafts the record.
  A scripted rehearsal on 2026-12-18 fired `provider-saturated`, `provider-unreachable` and `probe-itself-failing`. It also
  found that the runbook gave `TOKENSCOPE_SERVE_EXECUTION=disabled`; the provider accepts `on` or `off`, and the runbook is
  corrected. The exercise has not been held and no responder took part; O20 stays partial and D09 awaiting acceptance.
- **O23.** Drafts for a qualified reviewer are prepared outside every repository. Nothing is reviewed or approved, and O23
  stays open.

## O18 thresholds approved and the guided incident exercise

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **O18.** The owner approved all recommended starting thresholds in the
  [decision packet](planning/owner-decision-packet-o23-o18-o20.md). They are now in
  [`alerts.yaml`](../deploy/operations/alerts.yaml) and in `scripts/monitor-service.py`, which also reports each
  alert's severity. Unreachable is High at 90 s; saturation is Medium at 60 s and marked escalated past 150 s;
  readiness and a blind monitor are Medium at 90 s; denials are Medium with a `401` and Low otherwise; a first restart
  is Low and a second within an hour Medium; a page digest mismatch is High. Monitoring stays local, with no uptime
  guarantee, external notification or deployment, so **O18 stays partial** until the hosted requirements are met. CPU,
  memory and temporary-space alerts still have no number. Tests cover each threshold; a single run against the
  debug build showed no alert on a healthy provider.
- **O20.** The owner approved the exercise plan. `scripts/incident-exercise.py` now guides all six scenarios with
  `hint`, `auto` and automatic containment checks, and lists the decisions only the owner makes (`--brief`). A scripted
  rehearsal passed its 8 counted checks, and a piped run of the interactive path worked. **Neither counts as the
  exercise:** no responder took part, the record draft of a rehearsal is rejected by the validator, and O20 stays
  partial and D09 awaiting acceptance until the owner runs it and completes the record.
- **O23.** Drafts stay private and pending professional review. See the next section for the owner's operating policy.

## O23 operating policy, sequencing and the S09, O02, O05 batch

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data and internal environments only; nothing is deployed.

- **O23 is owner-policy approved, pending qualified legal and privacy review.** The approved scope, privacy and
  commercial policy is in [the decision record](decisions/o23-operating-policy.md). It is not legal advice, and the
  original production acceptance criterion (a qualified reviewer's advice plus the owner's approval of the resulting
  terms and notice) is unchanged.
- **Explicit sequencing.** Gate A (owner policy) is satisfied and no longer blocks engineering with synthetic data and
  internal environments. Gate B (professional review) blocks customer activation only: a real customer, engagement,
  agreement or data, a hosted customer service, and production acceptance of tasks that depend on O23.
- **S09, O02, O05.** No process was added that already existed. What was missing was something executable:
  `scripts/check-engagement-records.py` validates an intake record, a report approval and delivery receipt, and a
  source review record against the policy (customer-owned, written authorization, local execution, no live
  transactions, encrypted and tenant-isolated evidence, retention of at most 30 days, no secrets, a reviewer who is
  not the assessor, human approval of reports and retests, no certification or guarantee, and no real customer
  before a recorded review). It has a test and synthetic examples, and it approves nothing. The three task documents
  now state the policy and name the checker. O02 and O05 stay partial (accepted for internal synthetic use), and S09
  stays partial because a person has not led a review.
- **A06, O16, S17, V21.** A06 and O16 remain partial. For O16, the 30-day default retention after closure becomes
  Web's default for its synthetic service, a handoff for Web. S17 still waits for O20's exercise, and V21 for S07 and
  a real consenting pilot, which is activation. Their O23 prerequisite is now an activation gate only.


## M04-13: final Framework and Scan adopted; Q24, V20 and S06 evidence; O15 to O19 reconciled

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; no release, deployment or visibility change.

- **Adoption.** Framework `8566c88` and Scan `ada0347` are pinned together in one change ([M04-13](component-updates.md#m04-13)), with the vendored fixture manifest, the lock digest and both crate manifests
  moving as one. The owner approved Framework `8566c88` and Scan `ada0347` for adoption and evaluation export, with Web `9f01a08` retained, and `evaluation-sources.toml` names exactly those
  ([receipt](decisions/m04-13-evaluation-export-approval.md), which holds the scoped source review). The older Scan approvals are superseded for the exporter.
- **Monitor state.** Scan 25's state cannot be read by an earlier Scan. The adoption record says to preserve and pin existing state before an upgrade, to leave a newer file untouched on rollback, and to reset consumer cursors if events were delivered after the upgrade (Scan's wording supersedes an earlier "discard" line). Nothing in this repository writes monitor state today.
- **Q24, V20.** Framework #44 and #45 extended the accuracy evidence: 507 step verdicts (TP 52, FP 0, FN 0, TN 455) and 273 finding pairs (TP 52, FP 0, FN 0, TN 221) on macOS arm64, with all 52 state deltas matching. Linux
  is now observed as pass or fail in hosted CI (all 11 ELFs rebuilt and verified; the accuracy tests passed), but counts are macOS only. Limits kept: labels share specification and author with the code, expectations were frozen before
  the engine ran, 12 of 13 invariants have a real positive, ATOM cannot be measured because the SVM rolls back failed steps, and FREEZE, CPI and HOOK rest on one defect idea. The earlier receipts stay as written.
- **S06.** The governance semantics changed since acceptance, so the row records them: approvals accumulate across steps per proposed transition until it executes, pending approvals are voided when the target's authority
  changes, and an under-approved execution is not applicable without any approval record and a violation once the trace reports one. Policy and policy-version changes are not observable, and approvals are observed records, not signed ones.
- **S10, S11.** Scan #24 and #25 add the publisher trust lifecycle (key periods, rotation, revocation, supersession, expiry, fail-closed empty trust) and monitor hardening (a slot-regression fix, bounded state, synthetic delivery). S10's earlier
  "no key rotation or revocation" limit is replaced by what is still missing: real keys, releases and a real revocation channel. All of it is synthetic and agent-reviewed.
- **O15 to O19.** Web #34 and #35 were checked against the original criteria and against Web's own contract. **O17** is accepted. The others stay open for stated reasons: O15 lacks encryption in transit (no TLS) and a key service;
  O16's contractual retention waits for gate B; O19 lacks persistent artifact keys and an off-host backup. O08 and O09 gained an OIDC boundary and wider isolation tests but have no reviewed provider and no human isolation review. Master reran Web's service suite: 96 of 96 pass on `c1625cd` and 109 of 109 on `dc8e4a9` (Web #35), with `web.html` unchanged.
- **Web #35 accepted** at `dc8e4a9` for internal synthetic use, as agent-verified work with no independent human review: OIDC boundary and step-up (O08), a wider isolation matrix (O09), artifact key versioning (O15), audit key rotation epochs and an anchored ledger (O17), and an interrupted-restore marker (O19). Web reports a browser spec of eight tests; Master did not run it. The obsolete limits (no key rotation, an unanchored ledger, no step-up) are removed from the ledger; the open ones are TLS, a persistent key service, an off-host backup, a reviewed identity provider with real provisioning, a human isolation review and a route-by-route inventory.
- **Not done here.** The fixtures were not rebuilt on this machine, and neither Framework's nor Scan's tests were rerun; producer CI and the private Verify run are the evidence.
- **The remaining 45 tasks, in three groups** ([register](planning/external-evidence.md), enforced by `scripts/check-dispositions.py`): 35 external blockers, each naming the real evidence needed; 9 deferred research tasks that need an owner decision before any brief; and 1 recurring maintenance task, M04. None of the 35 is waiting on an engineering task of Master's that is still open apart from the three below, which are now done.
- **Three engineering gaps found and closed.** (1) O18's original criterion names resource alerts, and none existed: the local monitor now has `provider-cpu-high`, `provider-memory-high` and `temp-space-low` (`--provider-pid`, `--temp-path`), each Medium and **off until a threshold is set**, because no baseline is approved. Unit tests cover them with a fake reader and clock, and a real provider process was read (about 8 MB resident, idle). (2) M04 adoption was a manual, error-prone edit of about eight places: `scripts/adopt-components.py` now moves manifests, fixture manifests and digests and `Cargo.lock` together and refuses unless the lock resolves exactly one Framework and one Scan revision; it reproduced this adoption's lock digest exactly. (3) The 90-day dependency review was only enforced through the exception expiry: `scripts/check-dependency-review.py` fails on a stale review or a mismatched expiry and warns, or fails with `--strict` before a release, when the lock changed since the last recorded review.

## Export approval; release verification; operational completion; remaining-evidence register

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; no release, deployment, visibility change or real customer.

- **Export approval (M04-12).** The owner approved exact revisions for evaluation export: Framework `e87f33e`, Scan `3c47bf9` and Scan `0ec9e29`, with Web `9f01a08` retained.
  `evaluation-sources.toml` now lists only the composition pinned at this commit (Framework `e87f33e`, Scan `3c47bf9`, Web `9f01a08`). Scan `0ec9e29` is approved but
  not pinned, so it is in the [receipt](decisions/m04-12-evaluation-export-approval.md) only. A scoped diff review found no credential, local path, symlink, submodule or licence file change; the only
  manifest change is Scan's direct `ring` dependency, already in the build. No later revision is approved.
- **Peers since #117.** Scan merged #24 (`0ec9e29`: S10 key lifecycle and an S11 slot-regression fix). Web merged #33 (`d8c9240`, fail-closed ledger-less restore) and #34
  (`c1625cd`, O17 hardening); `web.html` is unchanged, so the Web pin stays. Master reran Web's 96 service tests on `main`: all pass. Framework #44 (`6766d72`) merged and changes
  fixtures; Framework's follow-up (#45) is in review, so the final Framework and Scan revisions are adopted together in a later M04-13, not here.
- **R15, O21, R19, V11 readiness.** `sign-release.py verify` now also refuses a tampered or replaced signature, a manifest taken from another release, provenance that names
  another artifact or has a wrong digest, a modified build tree, a disagreeing sidecar, a missing provenance, and values that differ from ones the verifier obtained separately
  (revision, lock digest, archive digest); with `--repo` it refuses provenance whose component pins differ from a checkout (stale). The record carries no time, so staleness is a mismatch, never an age.
  `scripts/qualify-install.py` runs the checklist's steps 1 to 8 on a clean machine and writes an unattributed draft receipt; a run by an agent or maintainer is recorded as a
  check and never satisfies R19 or V11. [Clean-machine qualification](security/clean-machine-qualification.md) is the reusable procedure for Linux x86-64 and macOS arm64. Tests use throwaway keys and a
  stub binary. No signing identity was created, no release was issued, and R15, O21, R19 and V11 stay open for real evidence. The 90-day review is current: a lock-change entry
  for 2026-12-18 is in the [dependency review](dependency-review.md).
- **O18, O25, S09, S16, S17.** New record kinds in `check-engagement-records.py`: `change` (a reviewer's judgement of a monitoring change), `retest` (pinned revisions, authorization, before and
  after evidence, unknown never fixed) and `mailbox` (a mailbox that does not exist cannot carry an address). `check-evidence-bundle.py` pins review and retest evidence by digest and compares
  two bundles without ever calling an absent item fixed. [Support mailbox](operations/support-mailbox.md) states requirements and a synthetic workflow; O25 stays awaiting acceptance until the owner
  creates the mailbox. O18 stays local-first. S09, S16 and S17 stay partial: no human-led review, real engagement or customer exists.
- **O17 accepted** within its synthetic scope (Web #34). O19 stays partial: artifact keys live in process memory, so stored files are unreadable after a restart, and there is no off-host backup.
- **O23 package.** [O23 review package](security/o23-review-package.md) and `scripts/assemble-review-package.py` assemble the policies and records at a pinned commit, plus the private drafts, into a directory outside the
  repository with a verified manifest. It records no approval and is not legal advice. Gate B is still open.
- **Register.** [Remaining evidence](planning/external-evidence.md) lists every task that is neither completed nor deferred and the real evidence it needs; `scripts/check-dispositions.py` fails if it
  disagrees with the dispositions. Counts: 201 completed, 21 partial, 7 blocked by another task, 9 deferred research, 1 awaiting acceptance, 3 excepted, 1 blocked by owner decision, 2 blocked (reviewed), 1 recurring maintenance.

## V23 closed; S06 and S10 accepted; M04-12 adoption; O18, O25 and S17 operational pieces

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; no release, deployment or visibility change.

- **V23 accepted.** The owner accepted Web's recovery evidence and V23 for internal synthetic use ([recovery drill](operations/recovery-drill.md)):
  the O20 exercise (staff response, response owner alone), Web's drill at `f62e4e4`, access revocation, and a synthetic customer notice
  that validates and was not sent. Web's drill found one limit, that a restore without the old ledger brought a revoked membership back.
  Web's correction is merged (PR 33, `d8c9240`): such a restore now quarantines every account until a trusted operator confirms the
  person and reauthorizes them. It is agent-verified, not independently reviewed, and the service cannot verify the operator's confirmation.
- **S06 accepted** within its implemented scope (Framework PR 42 at `1360a51` and PR 43 at `e87f33e`): approvals above one are
  evaluated as distinct co-recorded actors and ownership follows authority changes. The obsolete "approvals above 1 unsupported" limit
  is gone. Remaining limits: no signed approval ledger, approvals across separate steps are not accumulated, and issuer-policy
  conformity compares extension names only. Agent review; no independent human review.
- **S10 accepted** within its synthetic-fixture scope (Scan PR 22 at `c35571f`): Framework revision against the lockfile,
  source-to-binary comparison with a named reason when unverifiable, and Ed25519 release verification against a trusted key. The
  obsolete "no publisher attestation or source-to-binary rebuild" wording is replaced by what is still missing: a real publisher key,
  a real rebuild and attestation, and key rotation and revocation. Reviewer not set; no independent review.
- **O16 stays partial.** The 30-day default retention after closure is in Web (PR 32). The criterion's contractual retention, backup
  terms and customer process wait for the professionally reviewed terms (gate B).
- **M04-12.** One adoption: Framework `e87f33e` and Scan `3c47bf9`, with the lockfile and fixtures moving together. Web's pin is
  unchanged because `web.html` is byte-identical. No export approval is implied; see [component updates](component-updates.md#m04-12).
- **O18.** Inert local-monitor templates (systemd, launchd, an environment example with no token) in `deploy/operations/templates`;
  a test checks they hold no token and use real flags. O18 stays partial: no hosted monitoring, channel or uptime target.
- **O25.** A private support procedure and a `support` record check. O25 stays awaiting acceptance: no real private channel exists,
  and choosing one is the owner's decision.
- **S17.** The incident-communication playbook and notice check were already built; S17 stays partial because its criterion is
  customer-specific and customer use waits for gate B.
- **Verification handoff.** Private PR 2 adds `scripts/verify-pr.sh`, one maintainer command for the routine path. It adds no
  credential: a fully unattended handoff would need a workflow able to write to the public repository, which the design forbids on
  purpose, so granting one is an owner settings decision, not assumed.
- **Counts.** 200 completed, 22 partial, 7 blocked by another task, 9 deferred research, 1 awaiting acceptance (O25),
  3 excepted, 1 blocked by owner decision, 2 blocked (reviewed), 1 recurring maintenance. `scripts/check-dispositions.py` is consistent.

## O20 exercise held; O20 and D09 accepted; reconciliation across all 246 tasks

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **Exercise.** The response owner ran all six injects once, at a terminal, with the express tool, acting alone with AI-assisted
  guidance. Eight of eight containment checks passed. The redacted outcome is in
  [incident-exercise](operations/incident-exercise.md). It involved no independent observer and no backup responder, and claims
  neither. For injects 1 to 5 the responder took the suggested response, so it tested the runbook steps, tooling and checks more
  than independent judgment; inject 6 was a typed decision. The `provider-unreachable` alert did not fire because the provider
  was restarted within about two seconds, faster than its threshold.
- **Record handling.** The captured Participants line was cut off mid-word and began with a stray character; the recorded
  section supplies the obvious ending and says so. The checker had read "No independent human observer took part" as a claim of
  independence; it now ignores denials. The raw timeline stays outside version control.
- **Accepted.** The owner accepted O20 and D09 on their original criteria (roles, runbooks, deployment boundary, local alerting
  and a held exercise), for internal operations only. O18 stays partial and local; no uptime guarantee, no external notification.
- **S17.** Its O20 prerequisite is met. It stays partial: customer-specific use waits for professional review (gate B).
- **V23.** Its O20 prerequisite is met and O19 is accepted for internal synthetic use, so a synthetic joint drill can be prepared.
  It is ready for implementation, not done; no drill has been held.
- **Reconciliation.** `scripts/check-dispositions.py` checks that all 246 registry tasks have exactly one row, that the count
  table matches the rows, and that listed unmet prerequisites agree with the graph. It is consistent. Counts: 197 completed,
  24 partial, 7 blocked by another task, 9 deferred research, 1 awaiting acceptance (O25), 3 excepted, 1 blocked by owner
  decision, 2 blocked (reviewed), 1 ready for implementation, 1 recurring maintenance. Completed was 195 before this change.
  The tool judges no acceptance.

## Owner decisions, S17 and the express exercise

Recorded on 2026-12-18 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed. No release.

- **Owner decisions.** The absence of a backup responder is accepted as a temporary risk for internal operations only
  (it is not acceptable for any customer service). S11's acceptance stands, and an independent human review is required before
  any commercial assurance claim. S09 needs a human-led review before final acceptance. O18 stays local with the approved
  thresholds, no uptime guarantee and no external notification. O23 gate A is approved and gate B (professional review) is pending.
- **S17.** The parts that do not depend on the O20 exercise are built for internal synthetic use:
  [customer playbooks](operations/customer-playbooks.md) for governance, monitoring and incident communication, all advisory
  with a person approving, and a `notice` record check in `scripts/check-engagement-records.py`. S17 stays partial: the exercise
  has not been held, and customer use waits for gate B.
- **O20 exercise.** `scripts/incident-exercise.py --express` is the shortest interactive path: Enter takes the suggested response,
  inject 6 takes a typed answer, and three questions at the end produce `record-final.md`, which the checker validates. It
  requires a terminal and refuses scripted input, so no participation or outcome is produced for the owner. Testing it through a
  pseudo-terminal exercised the mechanics, was discarded and is not an exercise. The test also fixed a record-checker false
  positive on the phrase "independent observer" inside "Not exercised". The exercise is still not held.

## O09 evidence for PR #27, and O19, W02, WEB16

Recorded on 2026-12-17 under TS-R2-7CB93BB6-P01.

- **Updated O09 verification for Web [#27](https://github.com/Zerovant-Labs/tokenscope-web/pull/27)**
  (head `32ec15e`, merged at `983cec3`): the owner reports it **passed with 516 assertions and 267
  HTTP requests** and asked Master to record it. The updated report and test files **have not been
  located**, so their content, revision and independence are not checked here. The committed evidence
  remains the `b5eeca5` set, which does not run unchanged against #27. O09 stays partial. This
  corrects an earlier entry that said no verification of #27 existed.
- **O15 to O17**: acceptance of their synthetic scope is confirmed below.
- The owner authorized internal, **synthetic-only** development of **O19, W02 and WEB16**, in
  dependency order (O19 after O16; W02 after O08, O09 and O15 to O17; WEB16 after W02). O23 and every
  production acceptance requirement stay. No customer activation, real customer data, hosted
  execution or external deployment.

## Web customer control plane: merges, O09 verification and O23

Recorded on 2026-12-17 under TS-R2-7CB93BB6-P01. Synthetic data only; nothing is deployed.

- **Merged in Web:** [#25](https://github.com/Zerovant-Labs/tokenscope-web/pull/25) (`8356b46`, A06,
  O08, O09) and [#26](https://github.com/Zerovant-Labs/tokenscope-web/pull/26) (`b5eeca5`, O15 to
  O17). The scanner page is unchanged.
- **O09 isolation evidence accepted by the owner** as independent, AI-generated evidence within the
  synthetic implementation scope: 426 assertions across 220 HTTP requests against `b5eeca5`. It is
  not a human security review. The implementer saw one result and read the test. Committed unchanged in Web at
  `acf581ed0e99f0c686dffa62df653262813ae699`, branch `evidence/o09-b5eeca5`, not merged; a copy is
  in the owner's evidence folder: `o09-verification.md`
  `025028448ba28476e3bd07722f6f7b6575a4bf8c4bbc6be3bcff095659ff9d81`, `o09-isolation.test.mjs`
  `418e5ac3521adf5eaeb7c0fead441c24de1d88643d65bf35912f33a0e8e68ef2`. It does not cover routes added
  after `b5eeca5`. O09 stays partial; identity-provider, operational and production requirements
  remain.
- **O15, O16** partial, **O17** awaiting acceptance. Synthetic artifact storage, authorized as an
  extension of A06, is in Web draft [#27](https://github.com/Zerovant-Labs/tokenscope-web/pull/27),
  not merged.
- **O23 is open again**, by the owner's instruction. The approval recorded below is withdrawn. O02
  and O05 were accepted on synthetic records while it was recorded as approved; their final
  acceptance stays subject to O23.

## O25, S09, S16

Recorded on 2026-12-17 under TS-R2-7CB93BB6-P01.

- **O02, O05** accepted by the owner, on synthetic records only.
- **O25** [support and ownership policy](operations/customer-support.md) published. Awaiting
  acceptance. No private engagement channel is set up.
- **S09** [procedure](security/source-review.md) prepared; no review performed and no independent
  reviewer. Partial.
- **S16** [workflow](security/remediation-retest.md#assessment-remediation-and-retest-workflow-s16)
  prepared; no engagement run. Partial.

## O23 approved by the owner

Recorded on 2026-12-17 under TS-R2-7CB93BB6-P01. The owner approved O23 on the
[requirements](security/service-terms-requirements.md). **No professional review was obtained, and
no terms or privacy notice exist yet.** This removes O23 as a sequencing blocker. It does not accept
O02, O05 or any other task, and does not authorize customer activation, real customer data,
commercial engagements, hosted execution or external deployment.

## Customer control plane: A06 approval and extended sequencing

Recorded on 2026-12-17 under TS-R2-7CB93BB6-P01.

- **A06**: the owner approved the architecture for internal use.
- **O08, O09**: partially implemented. No reviewed identity provider; the cross-tenant tests are not
  independent. The work is in Web [draft PR #25](https://github.com/Zerovant-Labs/tokenscope-web/pull/25),
  not merged.
- The sequencing adjustment below now also permits internal, synthetic-only implementation of
  **O15, O16 and O17**, in the established architecture and prerequisite order. O23 and every
  production acceptance requirement stay. No customer activation, real customer data or external
  deployment.

## Sequencing adjustment: customer control plane

Authorized by the owner on 2026-12-17 under TS-R2-7CB93BB6-P01. Web may implement **A06, O08 and
O09** internally, with **synthetic data only**, before O23 is accepted. O23 stays open and is
mandatory before any customer is activated. No O23 or customer-service acceptance is claimed. The
architecture boundaries and each task's acceptance criteria are unchanged. No real customer data,
commercial engagement, hosted execution or external service activation is authorized.

## Assessment service preparation: O23, O02, O05

Planning revision TS-R2-7CB93BB6-P01.

- **R15, O21**: the owner accepted the implemented portions; both stay partial until the next actual
  signed release. No release is to be created for them.
- **O23** [requirements](security/service-terms-requirements.md) finalized for professional review.
  Not reviewed, not approved.
- **O02** [intake](security/engagement-intake.md) and **O05**
  [report approval and delivery](security/report-approval.md) prepared with synthetic records.
  Acceptance is subject to O23.
- O25, S09, S16 and Web A06, O08, O09 are not started: they wait for O23.

## Supply chain: R15 and O21

Planning revision TS-R2-7CB93BB6-P01.

- **O21**: the owner approved a 90-day dependency review; the register matches the current lock;
  exception scope and expiry are enforced by CI. Previous audit evidence reused. **Partial** until
  R15 is met.
- **R15**: offline release signing and verification implemented and tested with throwaway keys.
  **Partial**: no maintainer key listed and no release signed. `v0.2.0` is unchanged.

## Workload isolation, cancellation and operations

Planning revision TS-R2-7CB93BB6-P01. After `v0.2.0`; its assets are unchanged.

- **O14** accepted by the owner and complete.
- Provider scans and batches run in bounded workers with cancellation and deadlines, and a different
  campaign is never overwritten. 117 CLI tests passed; the isolation check gave 28 passes and no gap.
  [Record](operations/workload-isolation.md#worker-isolation-cancellation-and-artifacts)
- **O11, O12, V18** keep their recorded measurements and await acceptance.
- **O18** partial: readiness and metrics implemented; no alert or uptime monitor configured.
- **O20** partial: [runbook and technical drill](operations/incident-response.md); no exercise with
  responders.
- **D09** runbooks written, awaiting acceptance.

## Lean CI, private verification and service limits

Planning revision TS-R2-7CB93BB6-P01.

- **C04** accepted by the owner. **Lean CI** approved and merged in all four repositories; `gate` is
  the only required check.
- **C06** complete. Private Verify run `50095701280` passed for `daf9640`: lint, fixtures, Web
  rebuild, tests, release and package checks, terminal, audit, demo and invariant audit, after the
  token was revoked. The handoff recorded `private-verification` on that commit.
- **C07** deferred; [readiness and rollback](distribution-policy.md#c07-readiness-not-authorized).
- **O14** [access review](operations/secret-management.md#access-review-2026-12-17); default
  repository permission reduced to `none`. Awaiting acceptance.
- **O11, O12, V18** [measured](operations/workload-limits.md#linux-and-container-measurements-2026-12-17)
  on Linux and in a container. Two isolation gaps remain. Awaiting acceptance.

## Public separation and private integration

Planning revision TS-R2-7CB93BB6-P01.

- **C09** accepted by the owner, for the macOS-only demonstration.
- **C04** public verification now builds only the frozen published snapshot, including a container
  image. Current-tree container and export checks moved to the private rehearsal; current-tree CI
  still fetches components until C07. [Record](distribution-policy.md#public-verification-c04).
  Awaiting acceptance.
- **C05** complete: private repository and least-privilege GitHub App provisioned and verified.
- **C06** rehearsal passed at `fcbaa94`; [receipt](distribution-policy.md#rehearsal-receipt-c06-2026-12-17).
  Awaiting acceptance.
- No visibility change. `v0.2.0` assets unchanged.

## Post-release governance and M04-10

Planning revision TS-R2-7CB93BB6-P01.

- **Release notices.** `THIRD-PARTY-NOTICES.txt` and its checksum added to `v0.2.0`. The twelve
  original assets and the tag are unchanged. Seven MIT crates publish no license file; the notices
  take the holder from package metadata.
- **C02** decided and **C03** published and verified. [Record](distribution-policy.md#published-evaluation-source)
- **C04** implemented: a job builds the frozen published source. Awaiting acceptance.
- **C08** applied on all four repositories. [Enforcement and limits](../CONTRIBUTING.md#repository-governance)
- **WEB02** accepted by the owner; Web `9f01a08` adopted. [M04-10](component-updates.md#m04-10)
- **C05** deferred until C03 and C04 are complete.
- **C09** performed on the `v0.2.0` demonstration programs: the macOS archive downloaded without
  credentials, checksums matched, `doctor` passed, vulnerable control exit `1` with 8 violations,
  corrected control exit `0`. Linux was not run. Awaiting acceptance.

## 0.2.0 publication

Planning revision TS-R2-7CB93BB6-P01. The owner confirmed that vulnerability report notifications
reach the response owner, clearing B3. [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0) was published on `5a3b421a046dde861898eac5365467e1f5073d92` as a prerelease with twelve
verified assets. R05, R06 and O07 are recorded complete. R05 is complete for this release with
V11 excepted, R20 waived and C02/C03 open. R19, V11 and R20 are not completed.

## 0.2.0 approval

Planning revision TS-R2-7CB93BB6-P01. Ayush Verma approved candidate `5a3b421` subject to clearing
B3, accepted the dependency dispositions and residual risks (expiry 2027-03-15) and unsigned
provenance for this release only, retained the R19/V11 exception and waived R20. Private
vulnerability reporting is enabled; notification delivery is unconfirmed, so **nothing is
published**. R06 and O07 stay partial until it is confirmed. [Record](release-approval-0.2.0.md)

## Self-verification and exception for 0.2.0

The owner reports verifying candidate `5a3b421` personally and excepted independent verification
(R19, V11) for that candidate only. This is self-verification; no platform details or receipts were
given. R19 and V11 are not completed. No release approval or publication.
[Approval package](release-approval-0.2.0.md)

## Replacement candidate and M04-9 receipt

Planning revision TS-R2-7CB93BB6-P01.

- **M04-9**, merged at `5a3b421a046dde861898eac5365467e1f5073d92`
  ([#91](https://github.com/Zerovant-Labs/tokenscope/pull/91), approval
  [#92](https://github.com/Zerovant-Labs/tokenscope/pull/92)). Framework #39 and Scan #18 are
  accepted by the owner within their reviewed scope. [Adoption](component-updates.md#m04-9)
- **Candidate** `5a3b421`. [Evidence and gate](release-candidate.md#qualification-candidate-020)
- **Previous candidate** `b3df807` is historical; its accepted R04 receipt covers it alone.
- **R07 and D02** stay accepted, with the handoff refreshed for this candidate. **R04** for this
  candidate is accepted by the owner, for its recorded archive `d84a6c2c…0b54` only. **R19 and V11** are open.

## Backlog status

| ID | Status | Sanitized summary / evidence |
|---|---|---|
| R00 | PARTIAL | Primary session inventoried; Desktop backup, DB fallbacks and 1 uncompleted candidate log remain sandbox-blocked without local export |
| R01 | VERIFIED | Primary session research extracted into local git-ignored findings store (24 deduplicated leads across 6 topics) |
| R02 | VERIFIED | Reconciled against 10 core/test files + 46/46 passing focused Round 3 executor tests at `1f7e98d`; bounded implementation slices defined |
| T01 | VERIFIED | R3-A transfer fees (18/18 pass, incl. unauthorized/over-max `SetTransferFee` `Custom(4)`/`Custom(30)` and authority rotation/renunciation `Custom(29)`) and R3-B multisig (8/8 pass, incl. raw `n=0` `Custom(7)` and 2-of-3 multisig governing `TransferFeeConfig`/`WithheldWithdraw`) verified in `tokenscope-executor` |
| T02 | VERIFIED | R3-C required memos & multi-ix transactions (8/8 pass in `ext_memo_transfer.rs`: `NoMemo` `Custom(36)`, SPL Memo v1/v2 via `load_memo_programs`, empty memo, strict adjacent ordering, byte-exact `raw_snapshot` & `reallocate` rollback) and `docs/architecture.md` semantics verified |
| T03 | VERIFIED | R3-D real `demo-forwarder` CPI Guard restrictions, exceptions, privilege pass-through & atomic rollback (13/13 `ext_cpi_forwarder`, 4/4 `ext_cpi_guard`) and synced `docs/supported-extensions.md` verified |
| T04 | VERIFIED | R3-E pointers (13/13 `ext_pointers.rs`) & R3-F Round 3 composition (`ext_compat.rs` 10/10, unified 74/74), synced docs (`supported-extensions.md`, `README.md`), `b3bfdfe` patch-export disposition (`SUPERSEDED`), and delivery checks (`59/59` `release-check.sh`, 4 `.so` hashes, `doctor` OK) verified |
| T05 | VERIFIED | Generic execution architecture complete (`Action::Generic`, `ObservationModel::Generic`/`StepObservation`, `Invariant::is_applicable`, decoupled `GenericSbfAdapter::run`, `Engine` target registration/resolution; 134/134 targeted tests pass; optional standalone share-vault fixture tracked as `T05b`) |
| T06 | VERIFIED | Atomic multi-ix execution in `EscrowAdapter`, transaction/CPI/authority/freeze/pause observations in `GenericSbfSession`, `INV-PRIV-001`, and aligned `TokenReferenceModel` with 7/7 real-SVM differential tests verified (155/155 targeted tests pass) |
| T07 | VERIFIED | Generic CLI campaign, replay and corpus spec resolution, extended-mode persistence, safe case IDs, deterministic failure-preserving shrinking, and schema v1 regression compatibility. 98 focused tests and a generic CLI lifecycle smoke check passed. |
| T08 | VERIFIED | Verified stateful and corpus-guided generation, delegate dependency preservation, bounded generic guided prefixes, real-SVM differential checks, and eight instrumented framework fuzz wrappers. The stable replay runner passed end to end. |
| T09 | VERIFIED | Pinned-runtime feasibility and opt-in bounded in-memory SBF instruction locations verified, including deterministic output, ELF attribution, failed execution, cap enforcement and a trace-disabled control. |
| T10 | VERIFIED | Verified mint-authority list updates and runtime resolution for static and literal-seed PDA counters, tested stale-account rollback and multi-program regressions, and documented unsupported extension semantics. |
| T11 | VERIFIED | Verified schema-aware JSON and JUnit output, escrow and generic ELF/config/dependency fingerprints, JSON report projection, and opt-in saved-campaign replay comparison. Optional redaction deferred. |
| T12 | VERIFIED | Bounded opt-in parallel workers, byte-identical serial equivalence, cooperative library cancellation, CLI bounds and local throughput/RSS benchmark verified. |
| T13 | VERIFIED | Input limits, score applicability, note-only scan semantics, opt-in parallel logging, browser loading/empty/error states and TUI terminal restoration verified. |
| T14 | PARTIAL | Verified 65 local release checks, source and archive installs, reproducible packaging and checksum validation. CI wiring is local. Hosted audit/CI at the new head and an owner-confirmed disclosure channel remain open. |
| T15 | VERIFIED | Recorded original-item dispositions and measurable Level 1–5 gates in the checked-in roadmap. External release and distinct non-escrow control evidence remain documented gaps. |
| A05 | VERIFIED | Owner-accepted policy. |
| O13 | VERIFIED | Owner-accepted within local-provider scope. |
| TUI15 | VERIFIED | Saved coverage view. |
| TUI12 | VERIFIED | Read-only preview. Generic execution disabled. |
| V09 | VERIFIED | Accepted by the owner at `1663b75`, with recorded limits. |
| V08 | VERIFIED | Composed parity accepted at `b037791`. Presentation defect D-V08-1 corrected. |

## O09 accepted; Web #36 noted; O22 and V19 reassessed (2026-12-18)

- **O09 accepted** by the owner for the demonstrated internal synthetic scope at Web `dc8e4a9`. The external sandbox verification (787 assertions, 431 counted HTTP requests, 16 phases, no observed failure; archive `TokenScope-O09-Web35-dc8e4a9.zip`, SHA-256 `48fb12eabc4eadc2a2590f915e463705b3def818089e98b7dc2556c3831d8f82`) is recorded as agent verification by a party with prior implementation exposure. It is not independent human review and not exhaustive coverage. Master did not receive the archive and did not rerun the suite. Counts: 202 completed, 20 partial.
- **Web #36** (`f3a9563`, `web.html` unchanged, so the Web pin stays) reports a route matrix over eight callers, revocation races, and a production-profile configuration check. Reported by Web, agent-run, not accepted or rerun here.
- **O15, O17, W02, WEB16 to WEB20** reconciled: nothing further is satisfied. O15 still lacks TLS and a key service, W02 needs O08, O15 and O16 at production standard, and WEB16 to WEB20 keep only the O23 gate B and production items.
- **O22 and V19** stay blocked. There is no production profile, TLS, key service or off-host backup to review. The internal readiness checks that can exist today are Web's production-profile validation and this repository's alert, recovery and evidence tooling, all already in place; nothing further here is eligible without a platform.

## Web #36 sandbox evidence reconciled; M04-13 dependency review recorded (2026-12-18)

- **Web #36** (`f3a9563`, `web.html` unchanged) external sandbox verification: 787 assertions across 431 HTTP requests, including verified TLS 1.2 and 1.3, a synthetic OIDC flow, separated keys, encrypted backup restoration and rejected corrupted backups. Reported to the owner; the archive was not given to this repository and the suite was not rerun here, and it is agent verification, not independent human review. The owner accepts the **demonstrated internal capabilities** (TLS in transit in the sandbox, key separation, encrypted backup restore and corrupted-backup rejection).
- **Dispositions unchanged** (counts still 202 completed, 20 partial): O15, O19, O08, V19 carry the reconciliation in their rows and in [external evidence](planning/external-evidence.md). What stays open is a production certificate and platform, a persistent key service, an off-host backup with production objectives, a real identity provider and the independent reviews (O22, V19).
- **M04-13 dependency review** recorded in [dependency-review.md](dependency-review.md) for lock digest `9500a912…6543`, reusing hosted audit run 50234198944 (job 154935572292) on `2f366af`, whose lock has that digest. The exception expiry stays 2027-03-15. `check-dependency-review.py` now takes the last digest-bearing entry in document order when review dates are equal. The strict check passes. The monitoring thresholds in `deploy/operations/monitoring.json` are approved for internal operation as provisional values.
