# M04-4A · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized a redistribution
review of exact M04-4 revisions and, if it passed, their approval. This record
covers the first composition. It follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | `719fa6d2c9833cafa20599239832b84eb4751bc5` | `2f14789c5fb161cd155032805d57f07c7d0a1b3b` |
| Scan | `8729686c76fdf7f699b1a92c8028da8d58d52ce5` | `4f3cfa1d08d80d468210b13c43f28754fd58d6cd` |
| Web | `e2a97ecc50d8c3d216be73073004eb61286ed9b0`, unchanged | same |

No newer or broader revision is approved, and no visibility change or release
follows. The [M04-3 record](m04-3-evaluation-export-approval.md) stays intact.

## Review

The delta is 6 Framework files and 2 Scan files. Both revisions descend from
the approved ones, every commit in the range is the owner's and both
repositories were public at review time.

- No license or notice file changed. No package was added: Framework changed no
  manifest or lockfile, and Scan changed only its Framework selectors.
- A pattern scan of the added lines found no key, token, credential, email
  address, local path or customer material. No credential-like file name, symlink,
  submodule or binary is in either tree.
- No fixture file changed.

No redistribution blocker was found.

## Verification

The `public-evaluation` job assembles the archive anonymously, verifies its
checksums and builds it with no network or credentials. Receipts are recorded on
the approval pull request.
