# Finding triage and review

Triage and review for master-12 / O04 under planning revision
TS-R2-7CB93BB6-P01. It turns the review steps in the
[assessment methodology](assessment-methodology.md#5-triage-and-review) into a
record: the reviewer's disposition, a severity rationale, the applicability
check and the evidence references. The worked example uses only the project's
own deliberately faulty fixture. **No customer, engagement or third-party data
appears here.** The process is a template and authorizes no engagement.

## What a review starts from

TokenScope records these fields for a finding and its run. See
[FORMAT.md](../../FORMAT.md) for the schema.

| Field | Meaning for a reviewer |
| --- | --- |
| `id`, `scenario_id`, `invariant_id`, `target`, `seed` | Which property failed, on which inputs, against which target. The finding ID is derived from the target, scenario and invariant. |
| `class` | `setup_error`, `execution_failure`, `invariant_violation` or `suspected_vulnerability`. Only a violation or a suspected vulnerability is a candidate finding. |
| `expected`, `observed`, `deltas` | The property's statement and the recorded state changes. Quantities appear as raw integers. |
| `severity`, `severity_rationale` | A tool bucket (`info`, `low`, `medium`, `high`) with the tool's reason. It is an input. |
| `reproduction`, `minimized` | The replay command and, when produced, a shorter case with the same finding. |
| Run `outcome`, `setup_error` | Whether execution reached the checks. |
| Trace `has_applicable_verdicts` | `true`: at least one applicable verdict. `false`: none. Absent: unknown. |
| Trace provenance | The program ELF SHA-256, the scenario configuration digest and the dependency lock digest the run used. |

The tool says every violation is not proof of exploitability. Keep that
statement in the review.

## The review record

One record per finding. Hold it in the approved private system. Do not commit a
completed record to this repository.

| Field | Entry |
| --- | --- |
| Review reference | An opaque identifier. |
| Scope record | The engagement reference and the version of the approved scope. |
| Finding reference | Campaign ID, scenario ID, finding ID and the SHA-256 of the saved artifact. |
| Target identity | Program ID, source revision and ELF SHA-256 from the run's provenance. |
| Tool identity | Product revision and the pinned runtime. |
| Applicability | The property and its recorded applicability. See the checks below. |
| Reproduction | The replay command, its exit code and its comparison result. |
| Cause | Target defect, over-strict property, or fixture and provisioning problem. Give the evidence. |
| Severity rationale | The tool's bucket, then the reviewer's own statement. |
| Exploitability | Established or not established, and the separate evidence if established. |
| Limits | Inputs and states not explored, and what the result does not cover. |
| Disposition | One of the dispositions below. |
| Reviewer | Role, date and the revision of the record reviewed. |

## Checks, in order

Stop at the first check that fails and record why.

1. **Setup.** The run's outcome is not `setup_error` and no `setup_error` text is
   present. A setup failure is a harness result, not a property result.
2. **Applicability.** Read `has_applicable_verdicts`. A finding is itself an
   applicable verdict. Record the property by its invariant ID and its documented
   text. When the run was recorded with a declaration, also record the
   definition version, declaration digest and binding state that `view` shows.
   Otherwise record the version as unknown. `false` means execution evidence only. Absent
   means unknown history.
3. **Reproduction.** Replay the scenario against the saved campaign. A match
   returns `replay evidence matches`. Record the exit code. A different binary or
   configuration is reported as a provenance difference, not as a match.
4. **Cause.** Decide whether the property fits the target. Compare the control
   case, the property's preconditions and its declared exceptions. Name the
   evidence that separates a target defect from an over-strict property or a
   fixture problem.
5. **Severity.** Write the rationale below. Never state more than the evidence
   shows.
6. **Evidence references.** Record each artifact by kind, ID and SHA-256. Keep the
   artifacts in the private system.

## Severity rationale

Start from the tool's bucket and its reason. The reviewer may keep, raise or
lower it, with a written reason. A rationale states:

- **Impact:** what state or value is wrong, in the recorded units.
- **Precondition:** what must be true for it to occur, taken from the scenario.
- **Scope:** which program revision, accounts and paths it covers.
- **Exploitability:** whether it is established. A violation alone does not
  establish it. State what separate evidence would.
- **Confidence and limits:** what was not explored.

Do not use words such as secure, safe, audited, guaranteed or exploitable without
the evidence behind them.

## Dispositions

| Disposition | Requires | May be said |
| --- | --- | --- |
| Confirmed | Setup passed, the property applied, the case reproduced and the cause is a target defect. | The property was violated on the named revision under the recorded inputs. |
| Confirmed with qualification | As above, but scope, preconditions or impact are narrower than the tool's text. | The same, plus the stated limits. |
| Not confirmed | The case did not reproduce, or applicability is unknown. | Nothing about the target. Record why. |
| Rejected: property or fixture | The cause is an over-strict property or a harness problem. | The finding does not describe a target defect. Record the evidence. |
| Needs more evidence | A required check could not be completed. | Nothing yet. Record what is missing and who supplies it. |

These are finding dispositions. The engagement dispositions in the
[scope record](assessment-methodology.md#reviewer-disposition) are separate.

## Synthetic example

A local run on 2026-12-15 at product base `dd26cbe` against the project's own
`demo-escrow-vulnerable` fixture. The identifiers and digests belong to that run
and will differ on another build. The engagement is fictional.

| Field | Entry |
| --- | --- |
| Review reference | `SYNTH-0001` |
| Scope record | `SYNTH-ENG` v1. The environment is the local harness. No live cluster. |
| Finding reference | Campaign `cp_4a53c304846205fa`, scenario `sc_9b088a08852d7788` (`large-amount`), finding `fd_145e79957c41e1ec`. `campaign.json` SHA-256 `7ef81f265b295674b4d124c075cb3b1220dff257816f110d649d3bdef74b12b9`. Finding file SHA-256 `a158c5d63540d655a41c7f58bf7a57c3e66e154424e95577bd920c4c2205c4f4`. |
| Target identity | `demo-escrow-vulnerable`. ELF SHA-256 `fe49e4303bd0ca67f3622f7627e23c435c1d59a638fe62a0e50c913341a2129d`. |
| Check 1, setup | Run outcome `invariant_violation`. No setup error. Passed. |
| Check 2, applicability | `INV-SOLV-001`, "Recorded liability does not exceed vault assets". `has_applicable_verdicts` is `true`. Property definition version unknown. |
| Check 3, reproduction | `tokenscope replay sc_9b088a08852d7788.json --against campaign.json` printed `replay evidence matches` and exited `1`, which is a reproduced violation. |
| Check 4, cause | The fixture is deliberately faulty. Replaying the same scenario with the corrected fixture's program bytes passed with its applicable checks held. Cause: target defect in the fixture. |
| Severity rationale | Tool bucket `high`. Impact: the escrow records `1000000000000000` owed while the vault holds `995000000000000`, a shortfall of `5000000000000` raw units. Precondition: a 50 basis-point transfer fee on the mint and a deposit of `1000000000000000` raw units. Scope: this fixture build only. Exploitability: not established. The tool states this. Limits: one scenario of the run's fourteen. |
| Disposition | Confirmed. |
| Reviewer | `reviewer (synthetic)`, 2026-12-15. |

The same scenario also produced `INV-ACCT-001`, a medium finding, which would get its own record. One
record covers one finding.

## What a review does not do

- It does not decide that a program is safe. A run with no finding means no
  declared check failed on the explored inputs.
- It does not establish exploitability, and it does not recommend a fix.
- It does not deliver or approve a report. Report approval and secure delivery
  are a separate task that waits for its owner prerequisites. No such procedure
  exists yet.
- It does not treat recorded property evidence as a verdict of the review. A
  `held` position, a satisfied declared scope or a `bound` declaration is an
  input. The product writes no per-property evidence catalog.

## POLICY-1 handoff

Producer `tokenscope:O04` supplies this process to `tokenscope:S16`,
`tokenscope:O05`, `tokenscope:O06` and `tokenscope-web:WEB18`. Owner acceptance
is pending. The record is a template. Real records stay in the approved private
system.
