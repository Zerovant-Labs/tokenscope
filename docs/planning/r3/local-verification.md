# Verification, adoption and review

The trusted local operator verifies the exact intended merge tree. No command on this page was run to qualify product behavior during planning. Packet names beginning r3_ and scripts beginning r3- are proposed tests or harnesses owned by their first listed task. Add them before closing that task. A missing test or absent runtime blocks its affected acceptance.

| Tier | Minimum local evidence |
|---|---|
| V0 | Prose and links only. Verify references, scope and accuracy, no unrelated suites |
| V1 | Local internal change. Run affected package checks, build and focused negative test |
| V2 | Public contract, property, accounting or security behavior. Require producer and consumer fixtures, actual branch behavior, error and legacy controls |
| V3 | Backend, adoption and cross-repository feature. Require pinned real composition and affected end-to-end paths, reference evidence where applicable |
| V4 | One full qualification per immutable candidate across supported platforms with independent review and restricted evidence |

## Checklist

1. Review exact scope and reconcile intended main in the assigned isolated worktree. Use only approved toolchains, fixture and runtime manifests. Capture base, HEAD and tree with `git rev-parse HEAD HEAD^{tree}`, clean status and `git diff --check` on the intended comparison. Exclude unrelated files and secrets. Resolve shared edits in a serialized slot.
2. Run the task packet commands from the owning repository. The local wrappers supply affected checks. If already covered at matching identity, cite that output once. For critical Rust changes add `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo build --locked --workspace` and `cargo test --locked --workspace` where absent from the full wrapper. Check detached locks separately.
3. Verify the task's documented example from a clean fixture. Confirm actual added behavior, negative control, setup failure, unsupported outcome, resource bound, progress and replay. Public features close only after matching adopted consumer proof. Do not run unrelated campaigns per push.
4. Sign or attest the reviewed receipt in the authorized local evidence store. Use the repository's ordinary PR path. Satisfy all current required checks and reviews. Merge promptly once authorized without duplicate heavyweight runs. Verify merge tree equivalent to tested content. A changed base invalidates affected claims. Recheck those claims before accepting.
5. Record revisions and safe receipts in the execution ledger. A failure creates a correction linked to failing fixture, target, predecessor and focused retest. Never mark absent or different-tree results verified.

## Verification inventory

| Repo | Local commands and applicability |
|---|---|
| F | `scripts/verify-local.sh fast --base origin/main` and affected packet tests. At shared boundaries `scripts/verify-local.sh full`. Existing core tests via `cargo test --locked -p tokenscope-core --test replay_shrink --test regression_corpus --test workers --test research --test strategy_comparison` as affected. Use owned SBF fixtures with build-sbf 4.5.0 and platform-tools v1.58 |
| S | `scripts/verify-local.sh fast`, `cargo test --locked -p tokenscope-scan` at major change. `scripts/verify-local.sh full` on coherent Framework adoptions, citing reusable results |
| M | `python3 scripts/verify-local.py fast`. `python3 scripts/verify-local.py full` at critical integration, `python3 scripts/check-dispositions.py` only when applicable. D1 owns scripts/r3-composed.py, M07 owns scripts/r3-acceptance.py |
| W | `npm ci` using the reviewed lock on clean setup, `npm run verify:local`, packet browser matrix and `npm run verify:full` for shared UI boundaries. W02 additionally exercises isolated staging processes and restart recovery |
| I | `python3 -m unittest discover -s tests` on the private tree. Use existing `scripts/verify-pr.sh "$PR"` when current policy requires authorized final-head private verification. A trusted independent operator supplies platform receipts |

## Composition

A tasks pin one full verified Framework SHA in Scan dependencies and Cargo.lock, test the new facade and retain all prior profiles. D tasks use the accepted cumulative main revisions. From Master with immutable Framework checkout and verified SHAs run `python3 scripts/adopt-components.py --framework "$F_SHA" --scan "$S_SHA" --framework-checkout "$F_DIR"` for preview. The designated future integrator alone applies the same command with `--apply`. Web remains separate. Rebuild pinned Web, compare dist/SHA256SUMS, vendor the exact bytes and update Web revision, digest and HTTP contract metadata in the same integration commit. Preserve v1 compatibility, document v2 operations separately, adapt bootstrap verification if metadata changes. Never edit evaluation approvals, public snapshots or historical evidence as part of automated adoption. Verify lock and fixture digests, single dependency identities and no earlier adopted feature dropped. Rebase or reject stale adoption candidates.

Each D gate runs an owned local scenario through real entry points, compares CLI JSON, TUI terminal state, embedded browser and saved evidence, validates live and static behavior and checks controls on a failed path. Attach composition and consumer digests. D6.nn reuses unchanged B6/C6 receipts plus live selection and results for the new pack. Failed adoption rolls back the whole tuple. No partial release.

## Receipt and candidate

RECEIPT-1 fields are task, child IDs, repository, base/commit/tree hashes, adopted revisions, schema/fixture/config digests, toolchain/runtime and feature set, environment/platform, command argv, exit codes, observed results, timestamps, operator, reviewer independence, resource limits, artifact hashes and sanitized evidence references. Bind the test scope to relevant file content, dependencies and execution environment. Reuse only equivalent evidence. Changed inputs invalidate the corresponding receipt and affected consumers. Private evidence stays outside public Git.

M07 sets CANDIDATE to the immutable SHA and ARCHIVE to each release directory. Include original C04/C06 and independent receipts only where actually applicable via the qualifier's receipt flags. Run `scripts/release-check.sh` once on that candidate. Inspect installation, doctor, manifests, platform archives, SBOM, provenance, third-party notices, paths, signatures, revocations, checksums, disclosure channels and R3 traces. I02 independently verifies Ubuntu 24.04 x86-64 and macOS arm64 using separate clean environments. Missing production terms, signing, independent review or pilot keeps corresponding M08 items open. No publication or hosting is implicit.

## Hosted policy

At capture all public main rules require PRs, deletion/force-push protections and GitHub Actions status gate. Preserve them. Keep existing private verification when required. Do not convert a local receipt to a remote status. Private effective rules require authorized confirmation.

After X07 only, retain .github/workflows/ci.yml classification and gate on every PR and main push. Filter jobs inside the workflow so required checks always report. Prose under docs/** and Markdown only gets integrity and link checks. Cargo.lock, Cargo.toml, **/Cargo.*, package-lock.json, integration/**, scripts/** and .github/** get dependency, provenance, receipt or policy validation. W web.html and scripts/build.mjs get bundle integrity. Preserve security scans, scheduled audits and independent release requirements. Move routine heavy F framework, S verify, M lint/test/demo/invariants/snapshot and W verify/firefox/customer-api suites to approved local evidence with manual and candidate triggers only after administrator review. Preserve M tokenscope-audit.yml, live-demo.yml and post-migration.yml scopes and private verify.yml, rehearsal.yml and service-checks.yml protections unless separately approved. Test docs, code, lock, workflow and failed-receipt PR classifications under old enforcement first. Roll back workflow and rule changes together if required status fails. If the local device is unavailable, use a second trusted machine or authorized restricted manual workflow. Otherwise wait.
