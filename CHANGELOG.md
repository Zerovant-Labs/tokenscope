# Changelog

All notable changes to TokenScope are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

- **Execution record views (R3 B2).** `tokenscope runtime` shows saved EXEC-1 handshake, observation and
  failure records and compares two observations field by field, in text, JSON or a terminal view. It
  runs nothing, and a value that was not observed is never counted as equal. [Guide](docs/r3/b2.md)
- **Live local jobs (R3 M03).** `tokenscope jobs` serves the OPS-1 `/api/v2` routes on `127.0.0.1` only,
  behind an access token, and starts, follows and controls escrow campaign jobs from the command line
  and a terminal view. `tokenscope serve` and HTTP v1 are unchanged. Results are references only: the
  contract has no route that returns the artifact. [Guide](docs/r3/m03.md)
- **Local job coordinator (R3 M02).** Durable campaign jobs in separate worker processes, with limits,
  cancel, checkpoints, resume, crash recovery and bounded event queues. It is a library API only: no
  command or `/api/v2` route uses it yet. [Guide](docs/r3/m02.md)
- **OPS-1 local operation contract (R3 M01).** Types, checks, a JSON Schema and shared fixtures for
  starting, following and controlling local jobs. It defines the contract only: no command or
  `/api/v2` route exists yet, and HTTP v1 is unchanged. [Guide](docs/r3/m01.md)

## [0.3.0-rc.2] - 2026-12-19, internal evaluation candidate (not published)

A second internal evaluation candidate, replacing [`0.3.0-rc.1`](docs/release-notes-0.3.0-rc.1.md) for evaluation. It changes the build and the release evidence, not the product: the pinned components, commands and HTTP contract are those of `0.3.0-rc.1`. It is not published, not signed with a production key and not independently verified. Candidate-specific owner exceptions for R19, V11 and C04 apply to this candidate only and are recorded in [`docs/release-notes-0.3.0-rc.2.md`](docs/release-notes-0.3.0-rc.2.md).

- **Deterministic release paths.** `scripts/release-rustflags.py` remaps the builder's home directory, Cargo registry and git checkouts, the private component checkouts and the build root, and checks a binary for what remains. The private release build and the local build use it.
- **Licence notices.** `scripts/third-party-notices.py` finds licence texts in more places, including the upstream repository at the commit the crate records. Components with no text are listed with what was found; nothing is inferred.
- **Qualification.** `scripts/qualify-release.py` separates satisfied, excepted, missing and failed evidence, and binds receipts and exceptions to the revision and archive digests.
- **Binary-only distribution.** A documented option and an offline check, `scripts/check-binary-distribution.py`. It is the intended future model and needs licensing and publication decisions first.
- Compiled Python files are no longer tracked.

## [0.3.0-rc.1] - 2026-12-18, internal evaluation candidate (not published)

A release candidate for internal evaluation. It is not published, not signed with a production key and not independently verified. Its signatures are development signatures. Candidate-specific owner exceptions for the clean-machine and release-evidence requirements (R19, V11, R20) apply to this candidate only and are recorded in [`docs/release-notes-0.3.0-rc.1.md`](docs/release-notes-0.3.0-rc.1.md).

- **Release signing.** `scripts/sign-release.py` signs and verifies a release directory offline.
- **Provider workers.** Scans and batches run in bounded worker processes and stop when the client
  disconnects or at a deadline (`504`). Token-protected `/api/ready` and `/api/metrics`.
- **Campaign artifacts.** A run no longer overwrites a different campaign with the same ID; it exits
  `3`.
- **Confidential-transfer awareness (Framework).** Confidential-transfer mint and account
  configuration is decoded, and an invalid combination of confidential extensions is rejected on the
  pinned runtime. A token amount that cannot be observed, such as a confidential balance, is reported
  as not applicable with a reason and is never reported as held. Run output can now list a
  `balance_unobservable` flow for such an account. No proof is generated and no
  confidential amount is recovered.
- **Evidence and assurance wording (Framework).** One table of evidence classes, runtime-keyed
  assurance scope, and a regression matrix that refuses mismatched imports without comparing values.
- **Evaluation fixtures (Framework).** A recorded comparison of the seeded, guided and stateful
  scenario strategies on the owned escrows. It does not rank them for finding unknown defects.
- **Operations.** `scripts/qualify-release.py` runs the offline pre-release checks in one command.
  Local monitoring adds alert de-duplication, recovery, history and a Prometheus text export, with
  alert rules and a disabled-by-default Alertmanager setup. A TLS termination guide and a synthetic
  engagement lifecycle check are added.
- **Pilot assessment profile (Scan).** A library module with a fixed scoping checklist and a repeatable
  report layout for a first pilot, built from synthetic fixtures. It marks anything it cannot check as
  unassessed. No command calls it yet.
- **Pinned components.** Framework `2db6f7b`, Scan `4f390e8`, Web `9f01a08`. No CLI command was
  removed or renamed, and HTTP contract v1 is unchanged.
- **Embedded scanner page** (not in `v0.2.0`): `not-compared` checks are labelled, an earlier `ok`
  is explained, a security and trust section is added, and import and heading accessibility are
  improved. HTTP contract v1 is unchanged.

## [0.2.0] - 2026-12-17, early evaluation prerelease

Published as [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0) on `5a3b421`: unsigned, not independently verified, limited property coverage.

A declaration written for an earlier build names an earlier product lock. The `0.2.0` lock differs,
so update `runtime.dependency_lock_sha256` in new declarations. Keep saved declarations and their
campaigns unchanged; they describe the build that ran them.

- Split Framework, Scan, and Web into independently built repositories. The
  product pins component revisions and verifies fixture and Web artifacts.

The [support and update policy](docs/component-updates.md#product-support-and-update-policy)
applies from the first full release.

### Breaking and behavior changes

- `report --declaration` now reports `tokenscope.declared_scope` and
  `tokenscope.campaign_disposition` and can exit `0`. The earlier
  `tokenscope.declaration.binding` and `.consistency` properties are gone. [Format](FORMAT.md#required-property-declarations)
- A declaration must name the lock of the running build. The lock changes with dependency
  updates, so declarations need updating after them. [Product lock identity](FORMAT.md#product-lock-identity)
- Terminal text output shows control and direction characters from input files as visible escapes.
- **Scan comparison eligibility.** A check is `ok` only when at least one amount was compared. A
  successful replay with nothing to compare is now `not-compared`, which does not count toward a
  score. A report with no eligible check has no score, where it could show 100 before. In the
  built-in escrow layout a program's own refusal (custom code 6000 or higher) is no longer a
  violation, and a failed `init` now adds a warning finding. [Scanner outcomes](https://github.com/Zerovant-Labs/tokenscope-scan/blob/e1f3606511857ab740e94c6892b50adba7cc9946/docs/scanner.md#interpreting-autoscan-results)
- **Applicability reasons.** A newly recorded required-property ledger says why each inapplicable
  position does not apply, so it can count as a justified exclusion. An excluded position was not
  evaluated. Earlier campaigns keep no reason and stay incomplete.
- **Earlier `ok` results.** Saved reports are not rewritten. An `ok` from an earlier build does not
  by itself show that an amount was compared, and a 100 score from one may rest on no comparison.
  Scan again to find out. The web page shows `not-compared` as an unrecognized, uncounted outcome.

### Added

- **Required-property declarations.** `declaration` validates one. `run --declaration` records
  evidence through Framework's checked campaign execution and refuses a known program or lock
  mismatch before anything runs. Declared-scope satisfaction and campaign disposition are
  reported separately, and a failure outside the declared scope is not hidden.
- **Strict JUnit policy.** `--junit-policy require-complete-evidence`; `legacy` stays the default.
- **Saved evidence.** `view`, `tui --import` and `tui --compare` read saved artifacts without
  running them, including declaration binding and instruction coverage. [Commands](FORMAT.md#reading-saved-and-local-input)
- **Scenario inventory.** `scenarios` lists the predefined controls without running them.
- **Configuration preview.** `tui --spec` previews a local generic spec. It executes nothing.
- **HTTP provider controls.** Opt-in bearer token, origin allowlist, per-peer rate limit and a
  public mode that disables execution. Off by default. [Access policy](docs/operations/service-access.md)
- **Release evidence.** The packager writes an SBOM and unsigned build provenance. Nothing is signed.

- **Generic SBF batches and sessions.** JSON specs declare accounts, watched fields, and calls for a local SBF ELF. `sbf-run` evaluates declarative checks and exports SARIF findings. `sbf-session` supports snapshots over JSON-RPC. Specs support associated token accounts through `associated: true`. [Generic target guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md)
- **Registered generic campaigns.** Spec-driven targets use the existing engine for seeded prefix exploration, replay, finding-preserving minimization, and corpus replay. An explicit spec can override a stored corpus spec path. The test-only share-ledger pair exercises the full lifecycle with a declared property and controls. [Fixture acceptance evidence](docs/development-status.md#checkpoint-31--l2-a-shared-lifecycle)
- **Saved evidence and reports.** Campaigns record ELF and configuration fingerprints. `replay --against` compares saved provenance, outcomes, and invariant IDs. Versioned JSON, JUnit, and existing SARIF reports use the campaign artifacts. [Format reference](FORMAT.md)
- **Opt-in execution checks.** `--extended` selects the 13-invariant catalog, and the TUI supports switching between that catalog and the six core invariants. `INV-PRIV-001` is separately registerable. The `profiles` and `full` suites exercise combined mint configurations. Optional `sbf-coverage` records observed instruction locations, with a targeted memo regression wired into CI. [Invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md) · [Instruction-location test scope](docs/roadmap.md#optional-sbf-instruction-locations)
- **Demo and distribution.** The bundled Solana Foundation Anchor escrow example retains its upstream MIT license and has documented control runs. The CI test job retains checksummed CLI archives after checking extracted files and running `doctor`. [Upstream example and controls](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/demo/README.md) · [Release handoff](docs/release-candidate.md)

### Known limitations

- Pre-1.0. No platform has completed independent release qualification.
- Generic execution has no memory ceiling, interrupting deadline or filesystem and network
  isolation, and is disabled in the terminal UI.
- The HTTP provider has no customer authorization, native TLS or tenant isolation, and is not
  accepted for production deployment.
- Legacy JUnit and text reports are not property gates.
- No compatibility disposition, certification or complete program assurance is produced.

### Changed

- Campaigns support opt-in bounded `--jobs` with serial-equivalent ordering and artifacts. Runtime diagnostics remain opt-in. [Recorded worker comparison](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/benchmarks.md#local-worker-comparison)
- Campaign reports distinguish held, violated, unavailable and non-applicable checks while preserving schema v1 and legacy exit behavior. Reports count expected rejections separately. CLI and web scan summaries expose unscored comparisons and informational notes.

### Fixed

- Bounded generic account provisioning and IDL argument handling. Note-only AutoScan results remain non-actionable.
- Updated `serde_json` to `1.0.157` in the host, fuzz, and Anchor demo locks. The remaining dependency findings and release prerequisites are recorded separately. [Dependency review](docs/dependency-review.md)

## [0.1.0] - 2026-11-19

### Added

#### Round 3: Extension Operations and Runtime Semantics
* **Transfer fee operations and epoch mechanics:**
  * Added `transfer_checked_with_fee_ix` instruction builder for exact fee verification (`FeeMismatch` 32).
  * Added instruction builders for `harvest_withheld_to_mint_ix`, `withdraw_withheld_from_mint_ix`, `withdraw_withheld_from_accounts_ix`, and `set_transfer_fee_ix`.
  * Added `warp_to_epoch` and `epoch` helpers in `Harness` for testing epoch-delayed fee transitions (2-epoch lag).
  * Added `mint_withheld` account inspection helper to track withheld fee tokens on mint accounts.
  * Added 6 integration tests in `crates/tokenscope-executor/tests/transfer_fee.rs` verifying fee collection, fee rate updates, and withheld token conservation.
* **Multisig authority management:**
  * Added `create_multisig` instruction and `multisig()` state decoder supporting $M$-of-$N$ threshold signers.
  * Added `transfer_checked_multisig_ix` supporting multiple signer seeds and accounts.
  * Documented and verified on-chain runtime behavior: client builders reject $M > N$ and $M=0$, but the on-chain runtime accepts $M > N$, permanently locking funds.
  * Added 6 integration tests in `crates/tokenscope-executor/tests/ext_multisig.rs`.
* **Required transfer memos and atomic rollback:**
  * Integrated SPL Memo program (`mollusk-svm-programs-memo = "=0.16.2"`).
  * Added `execute_transaction_logged` and `execute_transaction` in `Harness` for multi-instruction transaction execution with atomic rollback.
  * Added `token_memo_transfer` and `memo_transfer_instructions` scenario builders.
  * Documented and verified runtime behavior: transfers without memo fail with custom error 36 (`0x24`), an empty memo string `""` fully satisfies the requirement, and later failures in the transaction roll back state changes atomically.
  * Added 6 integration tests in `crates/tokenscope-executor/tests/ext_memo_transfer.rs`.
* **CPI forwarder and CPI Guard restrictions:**
  * Added `programs/demo-forwarder` Pinocchio native SBF program forwarding instructions via CPI (`invoke_with_slice`).
  * Added forwarder integration helpers `demo_forwarder_program_id`, `forward_instruction`, and `install_demo_forwarder`.
  * Added `owner` field to `TokenAccountView` for authority tracking.
  * Added 8 integration tests in `crates/tokenscope-executor/tests/ext_cpi_forwarder.rs` verifying that CPI Guard blocks owner-signed transfers (42), burns (43), approvals (45), closing to third parties (44), and authority changes (46) inside CPI, blocks changing CPI Guard settings inside CPI (41), but permits delegate transfers inside CPI.
* **Pointer extensions lifecycle and authority:**
  * Added `MetadataPointer`, `GroupPointer`, and `GroupMemberPointer` variants to `MintExt`.
  * Added `PointerView` struct and readers `mint_metadata_pointer`, `mint_group_pointer`, and `mint_group_member_pointer`.
  * Added instruction builders `update_metadata_pointer_ix`, `update_group_pointer_ix`, and `update_group_member_pointer_ix`.
  * Added 10 integration tests in `crates/tokenscope-executor/tests/ext_pointers.rs` verifying initialization, authority updates, clearing to `None`, rejection of unauthorized updates (`OwnerMismatch` 4), rejection of immutable pointer updates (`NoAuthorityExists` 29), and coexistence of all three pointers.
* **Independent reference model and differential testing:**
  * Added pure `TokenReferenceModel` in `tokenscope-model` modeling expected fee calculations, ceiling division, caps, pause, freeze, and atomic rollbacks.
  * Added differential testing suite in `tokenscope-adapter/tests/reference_differential.rs` verifying full agreement with real Mollusk SVM execution and proving divergence on vulnerable escrow.
* **Audit-grade reporting formats:**
  * Added Markdown campaign audit reports (`--format markdown`) and SARIF 2.1.0 output (`--format sarif`) for code scanning and CI integrations.
* **Target adapter architecture:**
  * Added stable `TargetAdapter` trait in `tokenscope-adapter` decoupling program deployment and trace capture from the engine.
  * Implemented `TargetAdapter` for `EscrowAdapter` and re-exported via `tokenscope-core`.
  * Added `run_scenario_with_adapter` and `run_campaign_with_adapter` in `Engine`, verified with a custom target acceptance test.
* **Extensible invariant engine:**
  * Added `Invariant` trait and dynamic `InvariantRegistry` in `tokenscope-invariants` allowing registration and evaluation of custom invariants alongside built-ins.
  * Maintained full backward compatibility for free functions `evaluate()` and `catalog()`, re-exported via `tokenscope-core`.
* **Stateful model-based scenario generation:**
  * Added `generate_stateful` generator in `tokenscope-scenarios` driving action selection from `TokenReferenceModel` simulated state.
  * Added `--strategy stateful` option to CLI (`tokenscope run`) and configuration files.
  * Added property-based determinism and validity test in `tokenscope-scenarios`.
* **Reference model fuzzing:**
  * Added `reference_model_scenario` fuzz target in `tokenscope-fuzz-harness` and `fuzz/` verifying pure state machine transitions, fee ceilings, and atomic rollback on arbitrary inputs.
  * Added seed corpus and stable compiler mutation tests in `tokenscope-fuzz-harness/tests/targets.rs`.
* **Release verification and CI hardening:**
  * Added automated clean-room verification for workspace crates, ensuring tree hash integrity, clippy compliance, and deterministic test outputs.
  * Verified reproducible test passes across all 11 workspace crates and native SBF programs.

#### Round 2: Hooks, State, Invariants, and Fuzzing
* Added transfer-hook fixture program `programs/demo-hook` for atomic transfer validation and rejection.
* Added support and verification for `DefaultAccountState`, `Pausable`, `PermanentDelegate`, and extension compatibility constraints.
* Added dimension-guided scenario generation and boundary exploration in `tokenscope-scenarios`.
* Added 6 libFuzzer targets in `crates/tokenscope-fuzz-harness` and `fuzz/`.
* Added reproducible benchmark suite across scenario generation, SVM lifecycle, invariant checks, and shrinking in `docs/benchmarks.md`.

#### Round 1: Core Architecture and Demo
* Scaffolded 11 workspace crates with `tokenscope-model`, `tokenscope-executor`, `tokenscope-adapter`, `tokenscope-invariants`, `tokenscope-scenarios`, `tokenscope-core`, `tokenscope-shrinker`, `tokenscope-report`, `tokenscope-cli`, `tokenscope-tui`, and `tokenscope-fuzz-harness`.
* Implemented native SBF escrow demo (`programs/demo-escrow`) with vulnerable and corrected flavors.
* Implemented 6 core invariants (`INV-ACCT-001`, `INV-SOLV-001`, `INV-ATOM-001`, `INV-CONS-001`, `INV-AUTH-001`, `INV-CUST-001`).
* Implemented bounded deterministic shrinker with gap-halving candidates.
* Implemented 9-screen Ratatui TUI with headless snapshot testing and safe terminal restoration on exit/signals.
* Implemented CLI with stable exit codes (0, 1, 2, 3, 4).
