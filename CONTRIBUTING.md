# Contributing

## Repositories and ownership

| Repository | Owns |
| --- | --- |
| [tokenscope](https://github.com/Zerovant-Labs/tokenscope) (this one) | CLI, terminal UI, HTTP provider, product tests, packaging and the component pins |
| [tokenscope-framework](https://github.com/Zerovant-Labs/tokenscope-framework) | Model, execution, invariants, reports, evidence contracts, SBF programs and fixtures |
| [tokenscope-scan](https://github.com/Zerovant-Labs/tokenscope-scan) | Program ID scanner and its response contract |
| [tokenscope-web](https://github.com/Zerovant-Labs/tokenscope-web) | The single-page viewer, embedded here as a pinned, checksummed bundle |

Change code in the repository that owns it. Do not copy a component's validation or contract into
this one, and do not edit the embedded Web bundle by hand. A component change reaches the product
only through an [adoption](docs/component-updates.md#update-procedure) with exact revisions, and
exporting new revisions needs its own owner approval.

Keep each change to the files it needs. Run the checks it affects once, reuse results recorded at
the same revision, and say what was not verified.

## Repository governance

Policy (C08), for all four repositories:

- No rewriting of published history by force push.
- No routine direct pushes to `main`. Substantive changes go through a reviewable pull request.
- Critical code changes pass the applicable verification. Documentation changes get
  proportionate verification.
- One authorized writer per repository at a time.
- A component is adopted only with its producer's exact receipt.

**GitHub enforces part of this**, by rulesets on `main` in all four repositories (2026-12-17):
pull request required, no force push or deletion, no bypass, zero approving reviews, and one
required check, `gate`. `v*` tags cannot be moved or deleted. Only merge commits are allowed. Secret
scanning with push protection and private vulnerability reporting are on. Do not use `[skip ci]`: it
leaves `gate` unreported and blocks the merge.

`gate` passes only when every verification the change needs has succeeded
([`scripts/ci-classify.py`](scripts/ci-classify.py)). A change to documentation alone skips builds,
tests, audits and containers. Anything else, or anything the classifier cannot decide, runs
everything. The classifier runs from the base branch. A merge whose tree the pull request already
verified is not run again. A draft pull request with code changes runs only the classifier and
keeps `gate` closed until it is marked ready for review.

Not enforced by any setting: who the single writer is, whether a producer receipt is complete, and
review. Path-filtered checks are not required. Organization-wide rulesets and required reviewers or
environment secrets for private repositories are not available or not used on the Free plan;
two-factor authentication is not required by the organization.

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
