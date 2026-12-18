# Secure development review

Planning revision TS-R2-7CB93BB6-P01, S09. **A procedure and a record validator: no review has been performed, and no
reviewer independent of the author is available today.** Work uses owned or synthetic source under the owner's
[operating policy](../decisions/o23-operating-policy.md); customer-authorized source waits for the professional review of O23.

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

`python3 scripts/check-engagement-records.py review FILE.json` checks a review record: a person led it, the commit and lock
file are pinned, each finding cites a file, line, evidence and disposition, tool output is not the finding, an author who
reviews their own work records the limitation, and the limits are stated. `--example review` prints a synthetic one.

Tool output is input to the reviewer, never the finding itself. Each finding follows
[finding review](finding-review.md); the report follows [report approval](report-approval.md).

## Reproducible evidence

Pin the evidence of a review so another person can check the same bytes: `python3 scripts/check-evidence-bundle.py create DIR --revision <40-character commit>`,
`verify DIR` before relying on it, and cite `digest DIR` in the record. `check-engagement-records.py review FILE.json` checks the review record. Tool output
is evidence, not a finding, and an agent's check is not a human-led review: S09 still needs a person to lead one.

## Stated limitations

A review covers only the named commit and directories on the dates given. It is not a formal
verification, a certification or a guarantee that no defect remains, and it says nothing about
deployed bytecode unless the source-to-binary relation is established.
