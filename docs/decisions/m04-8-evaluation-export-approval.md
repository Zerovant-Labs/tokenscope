# M04-8 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized evaluation-only redistribution of
exactly Scan `e1f3606511857ab740e94c6892b50adba7cc9946`, conditional on the scoped source review,
licensing, credential exclusion, dependency alignment and required verification. This record
follows the [component update policy](../component-updates.md#public-export-approval-is-separate).
**It authorizes no public release and no durable distribution.**

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Scan | `e1f3606511857ab740e94c6892b50adba7cc9946` | `258fa46487c68e9142856b6c29874eddecff7f1a` |
| Framework and Web | unchanged from [M04-7](m04-7-evaluation-export-approval.md) | same |

## Review against `258fa46`

| Condition | Finding |
| --- | --- |
| Source scope | `autoscan.rs`, `tests/contract.rs` and `docs/scanner.md`. Three commits by the owner. The repository was public at review time. No symlink or submodule. |
| Licensing | No manifest, lockfile, license or notice changed. No dependency added. |
| Credential exclusion | A pattern scan of the added lines found no key, token, credential or address. The only new environment and file access is in a test. |
| Dependency alignment | Framework stays at `50425c1`. Scan's lock is unchanged. The product lock changes only in the Scan source line. |

No redistribution blocker was found.

## Verification

The [adoption record](../component-updates.md#m04-8) holds the composed results. The
`public-evaluation` job assembles the archive anonymously, verifies its checksums and builds it
with no network or credentials.
