# Baseline B0 · 19 December 2026, 06:48 UTC

Read-only GitHub default-branch and PR query, local worktree inspection and committed product manifests. All five repositories belong to Zerovant-Labs, default to main and had no open PRs at capture. A clean remote PR list says nothing about active local work. No local component branch is an R3 worktree. No tracked nested AGENTS.md was found in the public trees.

| Owner | Repository | Visibility | Captured main |
|---|---|---|---|
| F | tokenscope-framework | public | 0b4c23dec4eca490a0fdba02321d731e3b56a616 |
| S | tokenscope-scan | public | 11d1b1e31a948d7c53302823c81ad67eb4d17f4e |
| M | tokenscope | public | fe65cdf2d03a64ffa78d982c1e1c2ce0198fe985 |
| W | tokenscope-web | public | c45d3cc0423ead5cd3b52626368c1482ceead9a1 |
| I | tokenscope-integration | private | 281e76fba22757b6444f3e0656dc9761dc1bf4d0 |

The inline planning snapshot had Web at 56f9545110475252ea6806f2d9ca5f634568187d. PR #54 merged staging branch 5c05af434c462b92627bb8dd93a4194f03cab73c. Only BL06 and its W02/I02 inputs change. No Web adoption is inferred. Main revisions are fixed observations, never future pins.

## Actual Master composition

Source of truth [integration/components.toml](../../../integration/components.toml) at M above. Product 0.3.0-rc.2 in Cargo.toml, Rust 1.99.0, edition 2024. Artifact and HTTP versions 1.

| Component | Adopted Git revision or SHA-256 |
|---|---|
| Framework and fixtures | 5804a996375b5ede850378764d79499537868176 |
| Scan | 29094339d5b3404a9bcb9013f3f51baa6b16ecf1 |
| Web | 9f01a08fb41b25b8c12d8fb7aef749731d2f2faa |
| Cargo.lock | f80f8767d8e7092a6ec5e03b8aa272f5cc6376c78f746cebb9b1ca588953f70d |
| integration/web/web.html | 277a51ae97ca626ff9c0c93c2f980134880c9bea9128ac5b427c3301f604a6fe |
| fixture manifest | 45313a329cba8b99da48dc2e3bd1b529e706143de8da434ff38d39607eb40678 |
| Anchor Darwin | ad3820e25a49bc7b3c5942b6741da51c5e248898e5eeed54f7e97a11c7bfd0b4 |
| Anchor Linux | 1789cef5db843fad66248d015f83d677504494704ddc5743f040c48c210eadb8 |

Recomputed host lock and Web hashes only. [M04-17](../../component-updates.md) and the manifest supersede older pending notes. That adoption verified composition and compilation, with no new CLI behavior. The Web customer service is separate from the vendored page. The evaluation export allowlist still binds Framework 2db6f7b5ffc328f24c0d08facef8453eeeaf57b7 and Scan 4f390e8278cc74220326b0ded1abf38a07fb609d. Never change it automatically. Keep the historical public snapshot intact.

## Acceptance boundaries

[Reconciliation](../register-reconciliation.md), [dispositions](../dispositions.md), [supplementary work](../supplementary-milestones.md), [owner decision](../../decisions/final-owner-decision-2026-12-18.md) and [external evidence](../external-evidence.md) govern TS-R2-7CB93BB6-P01. Earlier untracked Master review and remaining-plan drafts are context only. Of 246 original items, 213 formally completed, 18 engineering accepted, 7 internal exceptions, 0 in group D, 5 external, 2 research/future and 1 recurring. The 238 internal count includes waived reviews. Original replacement objectives retain their limited scope.

v0.2.0 was an unsigned evaluation prerelease. Preserve rc.1 and [rc.2](../../release-candidate-0.3.0-rc.2.md) at 99f3edc8f797b6a29187db6a97dccfff138c0c1c with lock da52521ed2a78c631fd390ab8d80ffa4f37122dfa22d0590e82afc9fc75cbe9e. Linux x86-64 and macOS arm64 archives, development signing, SBOM, provenance and C06 have scoped evidence. R19/V11/C04 exceptions bind only those artifacts. R15 production identity, independent machines, three unresolved notices, binary terms and publication remain outstanding. No approval transfers to R3.

## Revision-pinned capability map

Paths use the owner main above unless explicitly scoped. Rust paths abbreviate crates/tokenscope-<package>/src/. Each limit is a regression boundary.

| Owner | Existing evidence | Scope limit | Extension |
|---|---|---|---|
| F | executor/harness.rs, tests/transfer_fee.rs in executor, core/tests/acceptance.rs | Mollusk sessions and bounded tracing, no general transaction parity | F01–07 |
| F | model/runtime_identity.rs, runtime_comparison.rs, invocation_graph.rs, surface.rs and docs/specifications/capability-surfaces.md | log graph capped at 1024 nodes and depth 64, top-level privileges only. Runtime expectations never inherited | F03, F07, F11 |
| F | adapter/generic_sbf.rs, strict_config.rs, generic_checks.rs, docs/invariants.md | declared batch checks separate from six core and seven extended campaign checks | F08–13 |
| F | scenarios/guided.rs, stateful.rs, core/research.rs, workers.rs, corpus.rs, shrinker/lib.rs | observed locations separate from input dimensions. Thread panic recovery cannot contain aborts | F14–18 |
| F | docs/supported-extensions.md X25/X26, executor/extensions.rs, hook.rs | bounded inventory, unresolved layouts and proof workflow | F19–23 |
| F | model/reference.rs, report/lib.rs, docs/architecture.md | existing escrow and generic evidence, limited correlation | F24–27 |
| S | scan/rpc.rs, idl.rs, classify.rs, autoscan.rs, docs/scanner.md | loader and trimmed binary identity, recognized layouts and Anchor inputs | S01–04 |
| S | scan/product.rs, pilot.rs, compat.rs, provenance.rs, lifecycle.rs, delivery.rs | saved-input facade, synthetic histories and signed delivery, no arbitrary retest | S05–12 |
| M | cli/serve.rs, isolate.rs, ops.rs, commands.rs, tui/app.rs, runner.rs, ui.rs, FORMAT.md | HTTP v1 batches, TUI sessions and reports, no durable multi-job stream | M01–06, B and D |
| W | web.html, scripts/build.mjs, tests/browser.spec.mjs, docs/http-contract-v1.md | 192 KiB single-page budget and browser report consumer | W01, C |
| W | apps/customer/monitoring.mjs, services/customer-api/src/monitor-receiver.mjs, signed-report.mjs, recovery.mjs | synthetic reviewer stack, separate tenant API | W02 |
| I | README.md, Verify, Rehearsal and service checks, private PR #6 | private evidence and bounded build cache. Inspection limited to metadata and README guidance | I01–02 |

## Existing agents retain these handoffs

| Key | Delivery state and evidence | Exit needed before corresponding R3 work |
|---|---|---|
| BL01 | F #59 merged at captured main, SM-F01/02 internally demonstrated | Consume surface schemas and fixture receipts |
| BL02 | S #36 merged at captured main, SM-S01–04 internal | Consume ProductOutput and retained provenance |
| BL03 | F feat/second-runtime at 0b4c23d, untracked runtimes/mollusk-0.13 selects 0.13.4 | Record actual runtime identity, supported comparisons and remaining gaps |
| BL04 | M feat/assess-commands at 3414060d48a4236d731b4e4c3eda41cbf1e4861f, tests and adoption review pending | Reuse assess.rs, example fixtures, final CLI and pin receipt |
| BL05 | M c07/readiness at 2e0cef5990cc73f1cfb2690b9209a94de3aa26ae | Consume inventory and rollback scope. C07 visibility remains deferred |
| BL06 | W #54 merged, services/customer-api/staging/stack.mjs and tests/staging-ports.test.mjs | Reuse configurable ports and process ownership, verify final staging receipt |
| BL07 | SM-W06 recovery ongoing | Require recovery, rotation and actual RPO/RTO evidence |
| BL08 | SM-W07 quality queued | Inherit accepted design system, keyboard and browser coverage, test only new flows |
| BL09 | F docs/research/e19-isolated-worker-recovery.md is a specification, O22 review conditional | Require O22/E19 disposition and worker implementation handoff before F16 |
| BL10 | SM-F03–06 partial, F #58 | Bind existing runtime, feedback, corpus and worker receipts, isolate residual work |
| BL11 | SM-S05 partial, SM-W03 merged W #53 | Require actual delivery, restart and approval ledger handoff |
| BL12 | M04 recurring, SM-M01–08 internal with demonstration, site, alert and signer limits | Consume closing immutable tuple and final reconciliation before composition |

SM-W01–05 have internal evidence, including W #48–53. Web alternate worktree web/web18-20 was observed at 7c36d2c2b265d2e32533e5cd188e38368230c909. No partial checkout is acceptance evidence. See [delta procedure](reconciliation.md).
