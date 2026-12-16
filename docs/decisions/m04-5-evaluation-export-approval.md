# M04-5 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized adopting and reviewing exactly these
revisions for redistribution and, if the review passed, approving them. This record follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | `6dcf21d8519d61b6332b042e829e4dee23c4a984` | `719fa6d2c9833cafa20599239832b84eb4751bc5` |
| Scan | `377ccddf7066dc06dd026e998f65db558dc1b838` | `8729686c76fdf7f699b1a92c8028da8d58d52ce5` |
| Web | `d406fa49f6fa814fb7a768fc2c453e1d15c042da`, unchanged | same |

No newer or broader revision is approved, and no visibility change or release follows.

## Review

The delta is two Framework report files and three Scan files (manifest, lock and one document).
Both revisions descend from the approved ones, every commit in the ranges is the owner's and both
repositories were public at review time.

- No license or notice file changed and no package version was added. Scan's lock also moves one
  `windows-sys` dependency edge between versions it already contains.
- A pattern scan of the added lines found no key, token, credential, email address, local path or
  customer material. No credential-like file name, symlink, submodule or binary is in either tree.
- No fixture file changed.

No redistribution blocker was found.

## Verification

The `public-evaluation` job assembles the archive anonymously, verifies its checksums and builds
it with no network or credentials. Receipts are recorded on the approval pull request.
