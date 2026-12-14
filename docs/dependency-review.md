# Dependency, `unsafe` and resource-limit review

The [product CI](../.github/workflows/ci.yml) audits the composed Cargo graph.
[Framework CI](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/.github/workflows/ci.yml)
audits its host graph and the four native fixture lockfiles. The original
workspace measurements below remain evidence for the recorded revisions.

The inventory counts checked-in lockfile entries. The license and source
observations describe the original review. The audit section records the
December 2026 checks and outstanding decisions.

## Inventory

Each `[[package]]` entry counts once, including local packages and distinct
versions of the same crate.

| Lockfile | Package entries |
| --- | ---: |
| Host workspace | 529 |
| Detached fuzz harness | 357 |
| Detached Anchor escrow demo | 429 |
| Escrow fixture | 25 |
| Hook, forwarder, and share-ledger fixtures | 21 each |

The host graph includes the Mollusk/Agave runtime and terminal UI dependencies.
Several Solana crates occur at multiple versions because the pinned runtime and
Token-2022 interface pull in different versions.

## Licenses

`cargo metadata` license fields were inspected for all packages. No GPL-family, AGPL or BUSL
license applies to a dependency except the *option* of LGPL in the multi-licensed `r-efi` (the MIT
or Apache option is used). Four `mollusk-svm*` crates have an empty `license` field because they
ship a `LICENSE` file instead; those files were read and are Apache-2.0. RTK (a development tool,
not a dependency) is not part of this inventory.

## `unsafe`

* First-party host crates: `unsafe_code = "forbid"` (workspace lint); `grep` finds no `unsafe` in
  `crates/` or `fuzz/`.
* On-chain programs: `unsafe_code = "deny"` because pinocchio's `entrypoint!` macro expands to
  unsafe code; the program source itself contains no `unsafe` block.
* Third-party crates (Agave, Mollusk, ratatui, ...) contain `unsafe`; it was not audited here.

## Dependency audit

The hosted baseline failed on four host lockfile vulnerabilities, reported five
warnings, and stopped at the host audit. The workflow also lists the escrow,
hook, and forwarder locks. The local review additionally covers the detached
fuzz, Anchor demo, and share-ledger locks.
[Hosted baseline audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48102505970/job/147605329641) · [CI configuration](../.github/workflows/ci.yml)

| Dependency | Lockfile ownership and disposition |
|---|---|
| `serde_json` 1.0.157 | Updated from 1.0.154 in the host, detached fuzz and detached Anchor demo locks. The host workspace declares it directly. Fuzz inherits it through the model, adapter and report, and the Anchor demo resolves it through `anchor-lang-idl` and Solana dependencies. |
| `curve25519-dalek` 4.1.3 | Transitive in the host, fuzz and Anchor demo locks. The host and fuzz locks resolve it through `solana-address` 2.9.0 and `solana-curve25519` 4.0.1. Both require `^4.1.3`. The Anchor demo also has Dalek consumers through Ed25519 and confidential transfer dependencies. |

Both dependencies are absent from the four lightweight fixture locks.

RustSec lists three JSON fixes. The stack overflow and raw JSON validation findings require
`serde_json >=1.0.157`. The malformed error for boolean map keys requires `>=1.0.156`.
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html),
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html),
[RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html)

**Open audit finding — `curve25519-dalek`.** RustSec's patched range begins at
`5.1.0`. Cargo rejected that version because the pinned Solana requirements
select 4.x. The published `solana-address` 2.9.1 removes its own Dalek edge.
The runtime still reaches Dalek through `solana-curve25519` 4.0.1, which
requires `^4.1.3`. The registry check also found this edge in
`solana-syscalls` 4.5.0, the latest published version found within the
`mollusk-svm` 0.18.1 requirements.
The detached Anchor graph has additional 4.x consumers.
[Solana curve registry entry](https://index.crates.io/so/la/solana-curve25519) · [Dalek resolution evidence](development-status.md#checkpoint-45--l1-a-dalek-release-disposition)

Dalek 4.1.3 can select the affected backend when compiled with nightly and
run on a capable x86-64 CPU. The pinned Rust 1.99.0 stable distribution and CI use
RustSec's compiler workaround. For engine fuzzing, use the stable replay
runner or select the upstream serial backend on nightly.
[RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) · [Fuzz guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/fuzz/README.md#running)

Agave adopted a CI exception based on its stable build configuration.
TokenScope's maintainer approved a temporary exception for the stable host
audit in CI. The workflow applies `--ignore RUSTSEC-2026-0620` when the
declared toolchain and active `rustc` both match stable Rust 1.99.0, the host
lock contains a single registry-sourced Dalek 4.1.3 entry, and the compiler
override checks pass. Every other host configuration runs the default audit.
Plain `cargo audit` and separate fixture and detached audits retain the
existing policy. Remove the exception once the pinned graph resolves a
patched Dalek release. [Agave audit rationale](https://github.com/anza-xyz/agave/pull/17153) · [Scoped workflow](../.github/workflows/ci.yml)

**Existing exception — `crypto-bigint` 0.5.5.** The host and fuzz locks reach it through
`k256`, `solana-secp256k1-recover`, Agave syscalls and Mollusk. The existing exception in
[`.cargo/audit.toml`](../.cargo/audit.toml) covers timing variability in secret-dependent
arithmetic. TokenScope's host and bundled escrow and hook fixtures do not perform
secret-dependent secp256k1 operations. The pinned `k256` 0.13 line requires
`crypto-bigint` 0.5. The fix begins at `0.7.6` and upstream recommends `>=0.7.9`
because `0.7.6` through `0.7.8` were yanked. Reassess the exception when the runtime graph
changes. [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html)

The hosted baseline's unmaintained warnings were `bincode` 1.3.3, `derivative` 2.2.0,
`libsecp256k1` 0.7.2 and `paste` 1.0.15. They are transitive in the pinned Agave/Mollusk
graph. The fifth warning was `rustix` 1.1.5, an unsoundness advisory for extended-attribute
buffer handling with a fix in `1.1.6`. The hosted follow-up below records the
current dispositions.
[Bincode advisory](https://rustsec.org/advisories/RUSTSEC-2025-0141.html),
[Derivative advisory](https://rustsec.org/advisories/RUSTSEC-2024-0388.html),
[libsecp256k1 advisory](https://rustsec.org/advisories/RUSTSEC-2025-0161.html),
[Paste advisory](https://rustsec.org/advisories/RUSTSEC-2024-0436.html),
[Rustix advisory](https://rustsec.org/advisories/RUSTSEC-2026-0486.html)

### Local audit after the JSON update

`cargo-audit` 0.23.0 checked all six locks with the existing project policy and
[RustSec database revision `35cac1c`](https://github.com/RustSec/advisory-db/commit/35cac1c5054654c38bccc4e77818412dd03f1f3d).
None reported the three `serde_json` advisories.

| Lockfile | Result |
| --- | --- |
| `Cargo.lock` | Exit 1. Dalek advisory and the five warnings listed above. |
| `fuzz/Cargo.lock` | Exit 1. Dalek advisory and four unmaintained dependency warnings (`bincode`, `derivative`, `libsecp256k1`, `paste`). |
| `demo/escrow-anchor/Cargo.lock` | Exit 1. Dalek advisory and the same four unmaintained dependency warnings plus [`ansi_term` 0.12.1](https://rustsec.org/advisories/RUSTSEC-2021-0139.html). |
| `programs/demo-{escrow,forwarder,hook}/Cargo.lock` | Exit 0 for each program. Zero vulnerabilities and warnings reported. |

The later share-ledger lock audit used the same database revision and exited 0
with no findings. Cargo reported yanked versions of `serde`, `serde_core`, and
`serde_derive` at `1.0.229` during the verified source install. These install
warnings are recorded alongside the audit dispositions in the release handoff.
[Share-ledger audit evidence](development-status.md#checkpoint-30--l2-a-isolated-fixture-build) · [Release handoff](release-candidate.md#hosted-status-and-remaining-release-gates)

### Hosted audit follow-up

At `94581cd`, the hosted and local host audits each reported the Dalek
vulnerability and eight warnings. The compatible lockfile updates address the
`rustix` warning and replace the yanked dependencies. [Hosted audit job](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48292450017/job/148263159382)

| Scope | Patch updates | Result after update |
| --- | --- | --- |
| Host | `rustix` 1.1.5 → 1.1.6, Serde family 1.0.229 → 1.0.230 | Exit 1 on Dalek, with four unmaintained warnings |
| Detached fuzz | Serde family 1.0.229 → 1.0.230 | Exit 1 on Dalek, with four unmaintained warnings |
| Detached Anchor demo | Serde family 1.0.229 → 1.0.230, `pin-project-lite` 0.2.18 → 0.2.19, `sha2` 0.11.2 → 0.11.3 | Exit 1 on Dalek, with five unmaintained warnings |

The Serde family is `serde`, `serde_core`, and `serde_derive`. The audit uses
the existing policy. The pinned Dalek constraints and disposition above still
apply. [Follow-up verification](development-status.md#checkpoint-44--l1-a-hosted-audit-follow-up)

### Remaining transitive warnings

The four host warnings are allowed by `cargo audit`. RustSec lists no patched
release for these unmaintained packages. The scoped stable host audit still
reports them. The earlier hosted audit at `94581cd` exited 1 on Dalek.
[Hosted audit job](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48292450017/job/148263159382)

| Warning | Locked owner and upgrade constraint |
| --- | --- |
| `bincode` 1.3.3 | Mollusk and several Solana crates require 1.x. The checked `mollusk-svm` 0.18.1 and `solana-bincode` 4.0.0 releases still require it. Removing it requires an upstream serialization migration. |
| `derivative` 2.2.0 | Arkworks 0.4 enters through `solana-poseidon` 4.0.0 and `light-poseidon` 0.2.0. `solana-poseidon` 5.0.1 uses Arkworks 0.5. The pinned syscalls require Poseidon 4.x. |
| `libsecp256k1` 0.7.2 | `solana-syscalls` 4.3.2 requires it. The checked 4.5.0 release still requires it. Removing it requires an upstream migration of the syscall implementation. |
| `paste` 1.0.15 | `ark-ff` 0.4.2 and 0.5.0 both require it. `ark-ff` 0.6.0 drops this direct dependency. The pinned Poseidon and BN254 dependencies select earlier Arkworks lines. |

The host and detached fuzz locks share these owners. The detached Anchor demo
also uses the same syscall and Arkworks paths and has extra Bincode consumers.
[Locked graph and resolver checks](development-status.md#checkpoint-46--l1-a-remaining-audit-warnings)

## Resource limits and malformed input

| Input / work | Limit | Enforced in | Tested |
|---|---|---|---|
| JSON document size (scenario, finding, campaign, trace, corpus case, run config) | 32 MiB, checked from metadata and while reading | `tokenscope_core::read_document` (CLI + corpus) | `oversized_inputs_and_limits_are_rejected_with_usage_errors` |
| JSON nesting | serde_json recursion limit (128) | serde_json | `deeply_nested_json_is_rejected_not_a_stack_overflow` |
| Actions per scenario | 64 | `Scenario::validate` | model unit tests |
| Mint extensions per scenario | 8 | `Scenario::validate` | `too_many_extensions_are_rejected` |
| Scenario name | 128 bytes | `Scenario::validate` | model unit tests |
| Generated scenarios per run | 10,000 | CLI | CLI tests |
| Shrink attempts | 100,000 (default 300) | CLI + shrinker budget | CLI + shrinker tests |
| TUI activity log | 200 lines | `App::push_activity` | - |
| Compute per instruction | Mollusk's compute budget | Mollusk | - |
| Web batch shape | 32 calls, 16 setup calls, 64 checks | [`serve`](../crates/tokenscope-cli/src/serve.rs) | - |
| Retained SBF instruction locations | Caller-supplied limit that applies after transient runtime trace allocation | [`Harness`](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/crates/tokenscope-executor/src/harness.rs) | [Opt-in memo regression](roadmap.md#optional-sbf-instruction-locations) |

Parsers are property-tested with arbitrary and mutated input, and fuzzed with libFuzzer
(`fuzz/README.md`); that fuzzing found one real panic (fixed).

## Failure handling

Setup problems stop before invariant checks. Reports distinguish execution
failures, expected rejections, applicable verdicts, and missing evidence.
The release checks exercise documented command exit codes and terminal
restoration. [Format and exit codes](../FORMAT.md) · [Verification commands](README.md#verification-commands)
