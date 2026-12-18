# Local verification and CI scope

Run `python3 scripts/verify-local.py` before pushing. It checks only what the changed files can affect, then you push once.

| Command | What it does |
| --- | --- |
| `verify-local.py` or `fast` | Changed files against `origin/main` plus staged, unstaged and untracked. Docs under `docs/planning` run the register check. Changed scripts run their own `test-*.py`. A changed lock or pin file runs the metadata and dependency-review checks. Changed workflows run `actionlint` if installed. Changed Rust runs `cargo fmt`, then clippy and tests for the affected crates and their workspace dependents. |
| `full` | Every script test, the metadata and dependency checks, and workspace format, clippy and tests. |
| `install-hook`, `uninstall-hook` | An optional `pre-push` hook that runs `fast`. Never installed automatically, and an existing foreign hook is never overwritten. |

It installs nothing and reuses what is on the machine. **A local result never satisfies the hosted `gate` or the private verification**, and nothing records it. A change that needs the private verification still needs `scripts/verify-pr.sh` once, on the final head.

## What hosted CI does for what

| Change | Hosted jobs |
| --- | --- |
| Documentation only | `classify` and the required `gate` |
| Code, scripts, lock or workflows while the lock differs from the public snapshot | `audit`, then the maintainer private verification |
| The same, when the lock matches the public snapshot | lint, test, audit, demo, invariants and snapshot |
| A push to `main` whose tree a pull request already verified | `classify` and `gate` |
| Weekly schedule | `audit` only |

A newer push to a pull request cancels the older run. Pushes to `main` and scheduled runs are never cancelled.

## Tool caches

The pinned `cargo-build-sbf`, the Solana platform-tools and the pinned `cargo-audit` are installed by `.github/actions/solana-tools` and `.github/actions/cargo-audit`. Their caches are keyed only by version and archive checksum, never by `Cargo.lock`, so an unrelated lock change cannot invalidate them. The platform-tools archive is checksum verified on every download, and a restored tree is accepted only if the checksum recorded beside it equals the pin. Dependency and build caches are separate and fall back to the closest earlier key. The weekly `cache-warm` workflow saves the tool caches on the default branch, where pull requests can restore them. Caches hold public tools and public crates only, never credentials or private source.

`sccache` is not used: no measurement shows compilation, not tool installation, dominating a run, and the existing target caches already cover rebuilds.

**Not yet measured:** the first natural run after this change. Until then the effect on run time is unknown. The test, demo and invariants jobs cannot run while the lock differs from the public snapshot, so their edited steps are checked with `actionlint` but have not executed.
