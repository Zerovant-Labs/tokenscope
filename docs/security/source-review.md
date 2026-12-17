# Secure development review

Planning revision TS-R2-7CB93BB6-P01, S09. **A procedure only: no review has been performed, and no
reviewer independent of the author is available today.**

## Before starting

An approved [scope record](assessment-methodology.md#scope-record-template) naming the repository,
exact commit, directories, dependencies and lock file, the authorizing party and the time window.
Only owned or customer-authorized source is reviewed. The [agreement terms](service-terms-requirements.md)
must be signed for a customer.

## Review, led by a person

| Area | Look for | Evidence to record |
| --- | --- | --- |
| Architecture and trust boundaries | Who can call what; authority, signer and account-owner checks; cross-program calls | Diagram or list with file and line |
| Account and state validation | Missing owner, mint, seed or type checks; reinitialization; closing | File, line, triggering input |
| Arithmetic and token semantics | Overflow, rounding, transfer-fee and other Token-2022 behavior | Case, and a TokenScope check where one applies |
| Upgrade and administration | Upgrade authority, pause and freeze paths, key handling | Observed configuration |
| Dependencies | Advisories, pinning, unreviewed or yanked packages | Tool, database revision, result |
| Tests | What is not exercised | Named gaps |

Tool output is input to the reviewer, never the finding itself. Each finding follows
[finding review](finding-review.md); the report follows [report approval](report-approval.md).

## Stated limitations

A review covers only the named commit and directories on the dates given. It is not a formal
verification, a certification or a guarantee that no defect remains, and it says nothing about
deployed bytecode unless the source-to-binary relation is established.
