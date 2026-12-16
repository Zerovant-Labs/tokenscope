# M04-4B · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized a redistribution
review of exact M04-4 revisions and, if it passed, their approval. This record
covers the second composition. It follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Web | `d406fa49f6fa814fb7a768fc2c453e1d15c042da` | `e2a97ecc50d8c3d216be73073004eb61286ed9b0` |
| Framework and Scan | unchanged from [M04-4A](m04-4a-evaluation-export-approval.md) | same |

No newer or broader revision is approved, and no visibility change or release
follows.

## Review

The delta is `web.html` and `tests/browser.spec.mjs`. The revision descends from
the approved one, every commit in the range is the owner's and the repository was
public at review time.

- No license, notice, manifest or lockfile changed, and no package was added.
- A pattern scan of the added lines found no key, token, credential, email
  address, local path, new external origin or customer material. No
  credential-like file name, symlink, submodule or binary is in the tree.
- The page change only withholds contradictory summaries.

No redistribution blocker was found.

## Verification

The `public-evaluation` job assembles the archive anonymously, verifies its
checksums and builds it with no network or credentials. Receipts are recorded on
the approval pull request.
