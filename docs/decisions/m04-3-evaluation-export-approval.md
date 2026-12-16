# M04-3 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. This record carries the owner's
authorization for a scoped redistribution review of the M04-3 component
revisions, and the review behind the allowlist change. It follows the
[component update policy](../component-updates.md#public-export-approval-is-separate)
and leaves the [M04-2 record](m04-evaluation-export-approval.md) intact.

## Owner decision and scope

The owner authorized the review and, if it passed, approval of exactly these
revisions:

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | [`2f14789`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/2f14789c5fb161cd155032805d57f07c7d0a1b3b) | `df4d6e09471a72a64b0621bd55d1bf4a126cff58` |
| Scan | [`4f3cfa1`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/4f3cfa1d08d80d468210b13c43f28754fd58d6cd) | `ca429554cfc4ffd270457cdb3877fe0850f3baea` |
| Web | [`e2a97ec`](https://github.com/Zerovant-Labs/tokenscope-web/commit/e2a97ecc50d8c3d216be73073004eb61286ed9b0) | `11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8` |

The approval does not cover any newer revision, including Framework
`719fa6d` and Web `d406fa4`. It adds no range or wildcard, changes no
repository visibility and publishes no release. Reverting the approval commit
restores the M04-2 allowlist.

## Review of the selected trees

Each revision descends from the previously approved one. The reviewed delta
is 45 Framework files, 7 Scan files and 19 Web files. All three repositories
were public at review time.

- **License and notices.** No `LICENSE`, `NOTICE` or `COPYING` file changed.
  The Apache-2.0 licenses and the Anchor example's upstream MIT
  `demo/escrow-anchor/LICENSE` remain.
- **Rights and third-party code.** Every commit in the three ranges is
  authored by the owner. No Framework or Web package manifest or lockfile
  changed. Scan changed only its Framework selectors and lock sources. The
  composed product lock adds no package.
- **Secrets and personal data.** A pattern scan of the added lines found no
  private key, token, credential assignment, keypair byte array, email
  address or local path. No credential-like file name is in any tree.
- **Confidential material.** Matches for "customer" and "restricted" are
  sanitized planning text. Web's `docs/planning/execution.md` is byte-identical
  to the copy already public in this repository. No customer, engagement or
  held-research content.
- **Fixtures and records.** Declaration identity, saved evidence, HTTP and
  accuracy samples are synthetic or from owned controls. The only new
  address-shaped strings are two `Mock…` placeholders in Web's HTTP samples.
  Framework's added fuzzing records cover first-party code, report no crash in
  the sustained run and state that no sanitizer run took place.
- **Web page.** The Google Fonts origins predate this change. New links point
  to this organization's public GitHub pages. Some of them name the M04-2
  Framework and Scan revisions, so they describe the earlier documents.
- **Export boundary.** No symlinks, submodules or binary files are in any
  tree. No build output, history or Git configuration is exported.

The review found no redistribution blocker.

## Verification

The closure workflow's `public-evaluation` job runs against the combined
candidate. It assembles the archive anonymously, verifies the archive and
content checksums and builds the extracted tree with no network or
credentials. The hosted receipts and archive digest are recorded on the
approval pull request.
