# Required-property evidence in product runs

**Status: proposal for separate review. Nothing here is implemented and no execution path is
changed.** V08 stays PARTIAL until this and its other open gaps are closed.

Planning revision TS-R2-7CB93BB6-P01. Framework `df4d6e09471a72a64b0621bd55d1bf4a126cff58`. It
builds on the strict JUnit policy and declaration commands of
[PR #49](https://github.com/Zerovant-Labs/tokenscope/pull/49).

## Problem

`tokenscope run` records no required-property ledger, so a campaign the product ran itself can
never pass `require-complete-evidence`. The Framework already records one when the engine is given
requirements: `Engine::with_property_requirements(PropertyRequirements::from_profile(..))`. The
product never calls it.

## Declaration and observation

| | Declared requirements | Recorded observations |
| --- | --- | --- |
| What | A PROFILE-1 campaign file written and reviewed by a person | The `required_property_evidence` ledger in a trace, plus steps and provenance |
| When | Before the run | During the run, by the engine |
| Says | Which properties, at which step positions, for which scenarios, binary and lock | What the registry's verdict was at each of those positions |
| Never | Is evidence, or supplies a verdict | Adds, removes or relaxes a requirement |

The ledger copies the declared identities and positions so that it can be read on its own. A
position stays `missing` until a verdict is recorded for it. Nothing fills a ledger after a run,
and saved evidence is never rewritten.

## Proposed change

One optional argument, with the gate left where it is:

```sh
tokenscope run --target <target> --declaration <profile.json> ...
tokenscope report <campaign-id> --format junit \
  --junit-policy require-complete-evidence --declaration <profile.json>
```

`run --declaration` reads and validates the file with the existing reader, then passes the
requirements to the engine. It changes what is **recorded**. It does not change which scenarios are
generated, which targets exist, what is executed or how a run is classified.

Refused with exit `2` before anything runs: an invalid or batch-scope declaration, or one whose
`target_id` is not the `--target` (so `demo-escrow`, which runs two targets, is refused).

## Version and identity binding

| Bound item | Where recorded | Checked by | When |
| --- | --- | --- | --- |
| Declaration ID and version | Ledger and `environment.profile` | Framework assessment | Report |
| Target ID and observation model | Trace | Engine (to record), assessment | Run and report |
| Scenario IDs | Ledger presence | Engine, assessment | Run and report |
| Property namespace, ID, definition version | Ledger | Registry resolution, assessment | Run and report |
| Program ELF SHA-256, build lock | Trace provenance | Assessment | **Report only** |
| Declaration file SHA-256 | **The strict report only** | Not checked against the run | Report |
| Observed trace | `observation_sha256` | Framework readers | Every read |
| Validity window | Declaration | Strict report | Report |

Two limits follow, and both need a decision:

1. The engine records a ledger even if the loaded binary or lock differs from the declaration. The
   mismatch is caught at report time, where the declaration's evidence reads `unavailable`. The
   proposal adds no pre-execution check. `run` would print a notice when the recorded digests
   differ.
2. The ledger does not store the declaration's digest. A file edited without a new version, in a
   field the assessment does not compare (exclusions, validity, issuer policy), is not detectable
   from the campaign. Storing the digest needs a Framework format change. **Proposed:** require a
   new version for every edit, as PROFILE-1 already does, and record the digest in the report.

## Validity and completeness

A declared property is established for a run only when all of these hold:

1. The ledger's observation digest matches its trace.
2. Every declared position has a `held` or `violated` verdict, or an `inapplicable` verdict with a
   reason and permission to exclude.
3. No position is violated, and at least one applicable verdict held.

And for the declaration as a whole: every declared scenario has a matching run, the binary and
lock match, and the assessment time is inside the validity window.

## Handling each case

| Case | How it arises | Recorded as | Strict result |
| --- | --- | --- | --- |
| Missing | The trace is shorter than a declared position, or the definition version matches no registered check | `missing` | Fail, `1` |
| Unsupported definition | A check that declares no definition version | `unknown` (`definition_version_unknown`) | Fail, `1` |
| Ambiguous definition | Two checks answer one identity | `unknown` (`definition_ambiguous`) | Fail, `1` |
| Unsupported or untested scope | PROFILE-1 producer records. The engine does not emit them | Nothing | Fail, `1`, as no ledger or evidence |
| Stale | The trace changed after recording | Ledger unreadable | Fail, `1` |
| Violated | A required check did not hold | `violated`, plus the usual finding | Fail, `1` |
| Inconclusive | Inapplicable without permission, or nothing applicable | `inapplicable` | Fail, `1` |
| Out-of-scope run | A scenario the declaration does not name | No ledger | Fail, `1` |
| Setup error | The run never reached its checks | No trace | Fail, `3` |
| Rejected run | Unexpected execution rejection | Ledger may be partial | Fail, `1` |

Built-in invariants have the definition versions `tokenscope-framework/escrow/v1` and
`tokenscope-framework/generic/v1`. Generic batch checks use the `batch_check` namespace, which has
no evaluator, and stay out of scope.

## Measured: recording alone is not enough

A local, uncommitted probe recorded requirements through the Framework path on the 14 scenarios
of the corrected escrow core suite and applied the strict renderer (step position 0).

| Required | Runs with a JUnit failure | Runs skipped (unexpected rejection) | Fail the product gate |
| --- | --- | --- | --- |
| `INV-ACCT-001` | 2 | 2 | 4 of 14 |
| `INV-SOLV-001` | 0 | 2 | 2 of 14 |
| `INV-SOLV-001` and `INV-CUST-001`, exclusions allowed | 1 | 2 | 3 of 14 |

**No declaration tried lets this campaign pass**, because the PR #49 gate fails every rejected
run. Two related limits: a PROFILE-1 declaration applies the same step positions to every scoped
scenario, while these scenarios have one to three steps, and `run` cannot run one chosen
scenario. The generic share-ledger control cannot serve as a positive control either: no built-in
invariant applies to it, and its batch checks have no evaluator.

## Gate scope under a declaration (decision needed)

| Option | Rule when `--declaration` is given | Effect |
| --- | --- | --- |
| A. Every run must be established (today's gate) | As the table above | Suites containing negative or rejected scenarios can never pass |
| **B. Declared scope must be established (proposed)** | Declared scenarios need complete, satisfied evidence. Undeclared runs need none. A violation, setup error or missing declared scenario anywhere still fails. Undeclared rejected runs are listed and do not fail | A reviewed declaration can pass. Behavior outside it stays visible and violations still fail |

B changes what PR #49 does when a declaration is given. Without a declaration, strict reporting
stays as PR #49 has it. B would not use the Framework's strict renderer for undeclared runs, so it
needs its own tests that no violation can pass.

## Compatibility without a declaration

- `run` without `--declaration` writes what it writes today. `environment.profile` stays `absent`
  and no ledger appears.
- Existing campaigns keep their meaning. None gains a ledger, and none is treated as verified.
- The fields are optional in schema v1, so earlier readers keep working.
- `report` stays `legacy` by default, byte for byte.

## Strict reporting and exit codes

`run` keeps its exit codes (`0`, `1`, `3`, `4`) and does **not** gate on evidence: recording and
judging stay separate. `report --junit-policy require-complete-evidence` keeps the meaning from
PR #49: `0` the gate passes, `1` it does not, `3` a run had a setup error, `2` invalid input.

## Verification with existing owned controls

Only the built-in escrow fixtures, the checked-in corpus cases and the reviewed saved samples.

| Control | Expected |
| --- | --- |
| Corrected escrow core suite, declaration scoped to the scenarios where the property holds | Ledgers recorded. Under B, strict `0`. Under A, `1` |
| Vulnerable escrow with its own declaration | `violated`, findings unchanged, strict `1` |
| The same vulnerable run with the violating scenarios left undeclared | Still `1` under both options |
| A declared position beyond the trace | `missing`, strict `1` |
| A wrong definition version | `missing`, strict `1` |
| A declaration with another ELF or lock digest | Ledger recorded, declaration evidence `unavailable`, strict `1` |
| Generic share-ledger control with a built-in property | `inapplicable`, strict `1` |
| Missing programs | Setup error, strict `3` |
| Declaration for another target, batch scope, invalid file | Exit `2`, no artifacts |
| `jobs` 1 and more than 1 | Byte-identical campaigns |
| No declaration | Campaign and report bytes unchanged from before the change |
| Replay and minimize of a declared finding | Outcomes and invariant IDs unchanged |

## Affected interfaces and file claims

| Interface | Change | File |
| --- | --- | --- |
| `run` arguments | Add optional `--declaration` | `crates/tokenscope-cli/src/lib.rs` |
| Run dispatch and engine construction | Validate, then `with_property_requirements` | `crates/tokenscope-cli/src/commands.rs` |
| Strict gate under a declaration (option B only) | Judge declared scope, keep violations failing | `crates/tokenscope-cli/src/commands.rs` |
| Persisted campaign | Optional ledger and profile now populated | None. Fields already exist in schema v1 |
| Behavior and controls | Tests above | `crates/tokenscope-cli/tests/cli.rs` |
| Format and record | Describe recording, update V08 | `FORMAT.md`, `docs/development-status.md` |

Not affected and not claimed: the Framework, `run --config` (its schema refuses new fields), the
terminal UI and its runner, `replay`, `minimize`, `corpus`, `sbf-run`, `scan`, the HTTP provider,
Web, component pins and `Cargo.lock`.

## Open decisions

1. Approve the execution-path change: passing requirements to the engine in `run`.
2. Gate scope under a declaration: option B (proposed) or A.
3. Accept report-time detection of binary and lock mismatches, with a notice at run time.
4. Accept that the declaration digest is recorded in the report only, or request the Framework
   field.
5. Scenario IDs must be written into the declaration before the run. The product has no command
   that lists them without running, so decide whether one is needed. It is not proposed here.
