# Dependency, `unsafe` and resource-limit review

The inventory, license and source checks below describe the original review. The audit
section records the December 2026 dependency review and outstanding decisions.

## Inventory

* Host workspace: **465** crate dependencies (`cargo audit` count for `Cargo.lock`). The size comes
  almost entirely from `mollusk-svm` (the Agave runtime) and `ratatui`.
* On-chain programs (`programs/demo-escrow`, `programs/demo-hook`): 25 and 21 crates (pinocchio and
  its tiny dependency set). Fuzz package: 367 crates (libFuzzer + the harness).
* Direct dependencies of first-party crates are intentionally few: `serde`, `serde_json`, `sha2`,
  `thiserror`, `clap`, `ratatui`, `signal-hook` (unix, already in the tree via crossterm),
  `proptest`/`tempfile` (tests only), and the Mollusk / Token-2022 interface crates.
* Duplicate versions exist for several Solana crates (for example `solana-pubkey` 3.x and 4.x)
  because the Token-2022 interface crate and Mollusk sit on different minor lines. This is
  an upstream split, not something TokenScope can unify.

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

The [hosted baseline audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48102505970/job/147605329641)
failed on four host lockfile vulnerabilities and reported five warnings. That run stopped
at the host audit. The workflow also lists the three lightweight SBF program lockfiles.
The detached fuzz and Anchor demo lockfiles fall outside that job's audit commands.

| Dependency | Lockfile ownership and disposition |
|---|---|
| `serde_json` 1.0.157 | Updated from 1.0.154 in the host, detached fuzz and detached Anchor demo locks. The host workspace declares it directly. Fuzz inherits it through the model, adapter and report, and the Anchor demo resolves it through `anchor-lang-idl` and Solana dependencies. The three lightweight program locks do not contain it. |
| `curve25519-dalek` 4.1.3 | Transitive in the host, fuzz and Anchor demo locks. The host and fuzz locks resolve it through `solana-address` 2.9.0 and `solana-curve25519` 4.0.1. Both require `^4.1.3`. The Anchor demo also has Dalek consumers through Ed25519 and confidential transfer dependencies. The three lightweight program locks do not contain it. |

RustSec lists three JSON fixes. The stack overflow and raw JSON validation findings require
`serde_json >=1.0.157`. The malformed error for boolean map keys requires `>=1.0.156`.
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html),
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html),
[RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html)

**Open audit finding — `curve25519-dalek`.** RustSec's patched range begins at `5.1.0`,
outside the pinned Solana requirements. For `4.1.3`, the affected backend requires a nightly
compiler and an x86-64 CPU with AVX-512 IFMA and VL. The supported Rust `1.99.0` stable host
build and the stable CI fuzz smoke use the compiler workaround. The documented optional
nightly fuzz workflow on a capable x86-64 host does not inherit that protection. Use stable
or the upstream serial-backend workaround when assessing that configuration. The pinned
graph still reports the advisory. Agave 4.5 carried an audit exception upstream. TokenScope
keeps the finding visible pending a maintainer decision on release applicability or a
compatible Solana/Mollusk upgrade that resolves the affected Dalek requirement.
[RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html),
[Agave 4.5 backport](https://github.com/anza-xyz/agave/pull/17161)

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
buffer handling with a fix in `1.1.6`. These warnings remain visible under the audit
tool's default policy.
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

Parsers are property-tested with arbitrary and mutated input, and fuzzed with libFuzzer
(`fuzz/README.md`); that fuzzing found one real panic (fixed).

## Failure handling

Setup problems, rejected instructions, invariant violations and suspected vulnerabilities are
distinct outcome classes; harness problems never become findings. All command failures map to
documented exit codes (`scripts/release-check.sh` checks 49 of them on the release binary). The TUI
restores the terminal on quit, error, panic, SIGTERM and SIGHUP (`scripts/check-tui-terminal.py`);
SIGKILL cannot be handled.
