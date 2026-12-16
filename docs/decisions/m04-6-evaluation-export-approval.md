# M04-6 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized adopting and reviewing exactly these
revisions for redistribution and, if the review passed, approving them. This record follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | `50425c1d1cfd5f2bbed8545c1249974d32f16942` | `6dcf21d8519d61b6332b042e829e4dee23c4a984` |
| Scan | `258fa46487c68e9142856b6c29874eddecff7f1a` | `377ccddf7066dc06dd026e998f65db558dc1b838` |
| Web | `d406fa49f6fa814fb7a768fc2c453e1d15c042da`, unchanged | same |

No newer or broader revision is approved, and no visibility change or release follows.

## Review

The delta is two Framework report files and four Scan files (manifest, lock, library and one
document). Both revisions descend from the approved ones, every commit in the ranges is the
owner's and both repositories were public at review time.

- No license or notice file changed and no package version was added.
- A pattern scan of the added lines found no key, token, credential, email address, local path or
  customer material. No credential-like file name, symlink, submodule or binary is in either tree.
- No fixture file changed.

Scan's `docs/scanner.md` records two vulnerability and four unmaintained advisories against its
own lock, with no exception. They are not a redistribution matter and remain with Scan and O21.

No redistribution blocker was found.

## Verification

The `public-evaluation` job assembles the archive anonymously, verifies its checksums and builds
it with no network or credentials. Receipts are recorded on the approval pull request.
