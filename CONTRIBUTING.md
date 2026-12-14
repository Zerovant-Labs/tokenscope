# Contributing

## Setup

Install the pinned Rust and SBF tools, then run these checks from the repository
root. The fixture build prepares the escrow, hook, forwarder, and test-only
share-ledger programs for real-execution tests. [Toolchain setup](docs/toolchain.md#prerequisites)

```sh
python3 scripts/bootstrap-components.py
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
```

CI also checks the test-only TUI fault-injection feature, CLI commands and
exit codes, package checksums and the unpacked CLI, terminal restoration,
and dependency advisories. Framework CI runs the detached stable fuzz smoke
and opt-in instruction-location regression.
[Product CI workflow](.github/workflows/ci.yml) · [Framework CI workflow](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/.github/workflows/ci.yml) · [Verification commands](docs/README.md#verification-commands)

The audit policy records the existing exception. The dependency review
documents its rationale, local audit scope, and unresolved advisories.
[Audit policy](.cargo/audit.toml) · [Dependency review](docs/dependency-review.md#dependency-audit)

Never silence a warning or weaken a test to get a green build. If a test expectation is wrong,
fix the expectation and say why in the commit message.

## Principles

* Use decoded account state from real execution as evidence. Independent fee
  models can check the observation.
* Preserve the distinction between setup errors, unexpected execution
  failures, invariant violations, and pass outcomes. Expected rejections and
  applicability are recorded separately. A suspected vulnerability requires
  human judgment. [Persisted formats](FORMAT.md#campaign-campaignjson-schema_version-1)
* Document each invariant's preconditions, expected behavior, and legitimate
  exceptions. Test held, violated, and inapplicable cases. [Invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md)
* Scope support claims to behavior verified by executable tests. [Supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md)
* Keep dependencies minimal and justified. Prefer safe Rust and structured errors (`thiserror`).
* No fabricated metrics, results or security claims in code, docs or commit messages.

## Commits

Keep each commit focused on one change. Write a descriptive message with a
conventional prefix such as `feat`, `fix`, `test`, `docs`, `build`, or `chore`.
Run the relevant checks above before committing. Keep secrets,
keypairs, caches, and build artifacts (`target/`) out of commits.

## Pull Requests

Use the standard GitHub fork-and-pull-request workflow.

1. Create a descriptive feature branch from `main`.
2. Run the project checks under [Setup](#setup).
3. Open a Pull Request against `main`. All CI checks must pass before merging.

## Development aids

RTK (https://github.com/rtk-ai/rtk) may be used to compress verbose command output
(`rtk cargo test`, `rtk git status`). It is not a dependency. Use raw output whenever you need
complete diagnostics.
