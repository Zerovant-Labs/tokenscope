# Remediation and retest

Remediation review, retest and closure for master-12 / O06 under planning
revision TS-R2-7CB93BB6-P01. It follows the
[finding review](finding-review.md) and expands the remediation step of the
[assessment methodology](assessment-methodology.md#7-remediation-and-retest). The
worked example uses only the project's own fixtures with a simulated fix.
**No customer, engagement or third-party data appears here.** The process is a
template and authorizes no engagement and no retest.

`python3 scripts/engagement-lifecycle.py` runs a whole synthetic engagement (intake, scoped evidence, findings, report v1, remediation,
retest, report v2, withdrawal) and checks that the stages agree: one engagement reference, matching revisions and manifest digests,
findings that exist, evidence that verifies and differs, ordered dates and retention within 30 days of closure. The `withdrawal`
record kind of `check-engagement-records.py` covers the report withdrawn or superseded state in [report approval](report-approval.md).
It is synthetic and approves nothing.

## Principles

- **The customer owns the fix.** TokenScope neither writes nor reviews the
  change itself. It reviews whether the remediation claim matches the finding.
- **A retest is a new assessment.** Authority to assess a revision is not
  authority to retest a later one. A retest needs its own authorization.
- **Closure is a judgment about evidence.** The tool compares recorded runs. It
  never declares a finding fixed.
- **No clean bill.** A closure covers one revision, one set of properties and one
  set of inputs, and says so.

## Reviewed remediation

Remediation is reviewed before any retest. A finding qualifies when its
disposition is `Confirmed` or `Confirmed with qualification`. A finding that was
`Not confirmed` or `Needs more evidence` returns to review first.

| Field | Entry |
| --- | --- |
| Remediation reference | An opaque identifier, linked to the finding review. |
| Finding references | The campaign ID, scenario ID, finding ID and artifact SHA-256 from the review. |
| Customer-stated change | The customer's own summary of what changed, in their words. It is not assessed. |
| New target identity | Source revision and ELF SHA-256 of the remediated program. |
| Scope check | Whether the stated change addresses the finding's property and preconditions. The reviewer notes any mismatch. |
| Disposition | `Accepted for retest`, `Returned: insufficient information` or `Out of scope`. |
| Reviewer | Role, date and the record revision reviewed. |

An accepted remediation does not authorize a retest.

## Retest authorization

Before any retest, a staff reviewer approves a new or amended
[scope record](assessment-methodology.md#scope-record-template) that names:

- the remediated revision and its ELF SHA-256,
- the findings and scenarios to retest, and any regression or control set,
- whether further exploration with other seeds or inputs is permitted,
- the environment and time window, and the stop conditions.

The permitted activities stay within the original environment limits. Anything
not listed is prohibited.

## Comparable evidence

Two runs are comparable only when these hold. Record each.

| Condition | Why it matters |
| --- | --- |
| Same property | The same invariant ID and documented text. Where both runs were recorded with a declaration, the same definition version too. Otherwise record the version as unknown, and say the comparison cannot establish it. |
| Declaration identity, where one was used | Both digests and binding states. A declaration names the program digest and build lock, so a remediated binary needs a new declaration. Record what changed between the two. An `unestablished` or `mismatched` binding cannot support closure. |
| Same scenario | The same scenario ID and seed. The ID derives from the scenario's content. |
| Known target identity on both sides | Each run's program ELF SHA-256 from its provenance. |
| Same tool and runtime, or a recorded difference | The product revision and the pinned runtime. A difference is stated, not hidden. |
| Setup passed and the property applied | Run outcome is not `setup_error`, and `has_applicable_verdicts` is `true`. |

**Identifiers do not identify the evidence.** The campaign ID and the scenario
IDs derive from the target name, the seed and the scenarios. They stay the same
when the program bytes change. Identify each side by the artifact SHA-256 and the
ELF SHA-256 in its provenance. Never write "campaign X, before and after" without
both digests.

### What the comparison tool does

`tokenscope replay <scenario> --against <campaign.json>` compares a replay with a
saved campaign. It does not call a changed build equivalent:

| Situation | Result |
| --- | --- |
| Same build, same inputs | `replay evidence matches`. Exit `1` when the violation reproduces, `0` when there is none. |
| Different program bytes | `error: execution provenance differs from the saved campaign`. Exit `4`. |
| Scenario missing from the campaign | An error that the campaign does not contain the scenario. |

Exit `4` after a fix is expected. It records that the identity changed. It is
neither a failure of the remediation nor a confirmation of it. The reviewer
compares the outcomes.

### Reproducible evidence and the retest record

Keep the evidence of each side in its own directory and pin it: `python3 scripts/check-evidence-bundle.py create DIR --revision <40-character commit>` lists
every file by SHA-256. `verify DIR` refuses a missing, extra or changed file. `compare BEFORE AFTER` lists each item as unchanged, changed, added or **not compared**;
an item that only exists before the change is never shown as fixed. `digest DIR` prints the manifest hash for the retest record. Then
`python3 scripts/check-engagement-records.py retest FILE.json` (`--example retest`) checks the record: written authorization, a person's approval, two different pinned
revisions, two different evidence manifests, a reviewer who is not the assessor, a stated limitation, and no `fixed` without fix evidence and a complete retest. Unknown is
`not-compared`. The tools approve nothing; a person decides whether a finding is fixed.

## Retest procedure

1. Confirm the authorization and record the new target identity.
2. Where the original build is still available, replay the original scenario
   against its saved campaign first. A match shows this environment reproduces the
   original evidence. If it does not match, stop. The finding returns to review.
3. Run the authorized scenarios against the remediated revision with the same
   configuration and seed, and save the campaign.
4. Compare scenario by scenario using the table below. Record the old and new
   outcomes, the findings on each side and whether each run applied.
5. Treat any new finding as a new finding. Review it under the
   [finding review](finding-review.md).
6. Run extra exploration only where the authorization allows it, and record what
   was run.

| Scenario ID | Property | Old outcome | New outcome | Findings old and new | Applicable | Notes |
| --- | --- | --- | --- | --- | --- | --- |

## Closure

One disposition per finding. None is a clean bill for the program.

| Disposition | Requires | May be said |
| --- | --- | --- |
| Resolved for the revision and properties tested | A comparable retest where the property applied, setup passed and the scenarios no longer produce the finding. | The property held for the listed scenarios on the named revision. |
| Not reproduced | The original finding did not reproduce on the original build in the retest environment, so no comparison is possible. | Nothing about the fix. Return the finding to review. |
| Unresolved | The finding still reproduces on the remediated revision, or the new run is not comparable. | The finding persists, or cannot yet be judged. |
| Not retested | The scenario was outside the authorization or was not run. | Nothing. State why. |

Record the closure with the finding reference, the old and new identities, the
comparison table, the scope of what was and was not tested, and the reviewer.

## Synthetic example

The follow-up to the review example `SYNTH-0001`, on 2026-12-15 at product base
`dd26cbe`. The fix is simulated: the corrected fixture's program bytes were placed
under the vulnerable target's name in a temporary directory. The engagement is
fictional.

| Field | Entry |
| --- | --- |
| Remediation | `SYNTH-0001-R1`. Customer-stated change (synthetic): the escrow now accounts for the transfer fee. Accepted for retest. |
| Retest authorization | `SYNTH-ENG` v2. The same 14 scenarios, core invariants, the original seed and the local harness. No extra exploration. |
| Original identity | Campaign `cp_4a53c304846205fa`, `campaign.json` SHA-256 `7ef81f265b295674b4d124c075cb3b1220dff257816f110d649d3bdef74b12b9`, ELF SHA-256 `fe49e4303bd0ca67f3622f7627e23c435c1d59a638fe62a0e50c913341a2129d`. |
| Retest identity | Campaign `cp_4a53c304846205fa`, the **same ID**. `campaign.json` SHA-256 `fded045acef8a7fb8d8eb7810be0b39e6e48bf994cd6c8bc3b3891dd83a0cca1`. ELF SHA-256 `ab852f66af893c8b201d1f6b20298d782e46fb84fe7a6e72068743131df1e71d`. |
| Comparison | Same 14 scenario IDs. Eight scenarios had violations, 16 findings in all, of `INV-ACCT-001` and `INV-SOLV-001`. All eight now pass. Four passes are unchanged. Two execution failures, expected rejections, are unchanged. No setup errors. Every run applied. Findings went from 16 to 0. |
| Comparison tool | Plain replay of `large-amount` on the new bytes passed with its applicable checks held. With `--against` it exited `4` with `execution provenance differs from the saved campaign`, as expected. |
| Closure | Findings `fd_145e79957c41e1ec` and `fd_793d425825c1327f`: **Resolved for the revision and properties tested.** The revision is the ELF `ab852f66…`. The properties are `INV-ACCT-001` and `INV-SOLV-001`. The inputs are the 14 scenarios of the campaign. |
| Not covered | The extended invariant set, other seeds and inputs, other revisions, later upgrades and any behavior outside the harness. |
| Reviewer | `reviewer (synthetic)`, 2026-12-15. |

Both campaigns carry the same ID. Only the two digests tell them apart.

## What this does not do

- It does not prove a program is secure after a fix.
- It does not review or recommend the fix.
- It does not approve or deliver a report. That is a separate task that waits for
  its owner prerequisites.
- It does not retest without a separate authorization.

## POLICY-1 handoff

Producer `tokenscope:O06` supplies this process to `tokenscope:S16` and
`tokenscope-web:WEB18`. Owner acceptance is pending. Real records stay in the
approved private system.

## Assessment, remediation and retest workflow (S16)

**Prepared; no engagement has run it.**

| Stage | Gate to enter | Output |
| --- | --- | --- |
| 1 Scope | [Intake](engagement-intake.md) accepted, terms signed | Signed scope record |
| 2 Assess | Scope window open | Reviewed findings and limitations |
| 3 Report | [Reviewer approval](report-approval.md) by someone other than the assessor | Approved, signed report delivered |
| 4 Remediate | Customer receives the report | Customer's fix revision and statement per finding |
| 5 Authorize retest | New authorization naming the fix revision and digest | Retest scope |
| 6 Retest | Comparable inputs, as above | Per finding: fixed, not fixed, not comparable or not retested |
| 7 Close | Reviewer approves the retest result | New report version; retention date set |

A finding is closed only on comparable evidence at the new revision. A customer's statement alone
closes nothing.
