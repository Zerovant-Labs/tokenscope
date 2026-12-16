# Required-property evidence in product runs

**Status: implemented as designed, awaiting review.** The owner authorized the implementation
after M04-4B was accepted at `498c4b26fad89f7c061cd6cb7bd96d7b563818f2`. V08 stays PARTIAL until
composed parity is verified. [Implementation record](../development-status.md#checked-recording).

Planning revision TS-R2-7CB93BB6-P01. The sections from *Problem* to *Verification* describe the
design as written against product `7fc635ca792751f7b9f28d3754e4c5583e6987b6` and Framework
`df4d6e09471a72a64b0621bd55d1bf4a126cff58`. [Implementation handoff](#implementation-handoff)
records the current state and governs where they differ.

| Merged change | Pull request | Merge commit |
| --- | --- | --- |
| Strict JUnit policy, declarations, dashboard correction | #49 | `5d3a50daf72861dc0b7825937ef88e14319d76eb` |
| Unbound declarations cannot pass | #51 | `e23e36939278a274eac296463ec88e9b7c300bba` |
| Read-only scenario inventory | #52 | `7fc635ca792751f7b9f28d3754e4c5583e6987b6` |

## Problem

`tokenscope run` records no required-property ledger, so a campaign the product ran itself cannot
pass [`require-complete-evidence`](../../FORMAT.md#junit-evidence-policy). The Framework records
one when the engine is given requirements
(`Engine::with_property_requirements(PropertyRequirements::from_profile(..))`). The product never
calls it.

## Owner decisions

| # | Decision |
| --- | --- |
| 1 | Record evidence for existing authorized local controls. A declaration alters no scenario generation, target selection, execution behavior, invariant configuration or recorded outcome, and adds no capability. |
| 2 | Modified option B: required-property satisfaction and campaign acceptance are separate results. |
| 3 | Reject a known program or build-lock mismatch **before** execution. Claim no binding when identity cannot be established. Validate again at report time. A notice is not enough. |
| 4 | The declaration digest is persisted with the Framework-owned evidence. A report-only digest is insufficient. Historical artifacts without it are unavailable for claims that need it. |
| 5 | A read-only inventory of existing predefined local scenarios and their identities. |

## Declaration and observation

| | Declared requirements | Recorded observations |
| --- | --- | --- |
| What | A reviewed PROFILE-1 campaign file | The ledger in a trace, plus steps and provenance |
| When | Before the run | During the run, by the engine |
| Says | Which properties, at which step positions, for which scenarios, program and lock | What the registry's verdict was at each position, and which declaration governed it |
| Never | Is evidence or supplies a verdict | Adds, removes or relaxes a requirement |

A position stays `missing` until a verdict is recorded. Nothing fills a ledger after a run, and
saved evidence is never rewritten. A declaration does not enable `--extended`: a property the
configured registry does not contain stays `missing`.

## Proposed interface

```sh
tokenscope run --target <target> --declaration <profile.json> ...
tokenscope report <campaign-id> --format junit \
  --junit-policy require-complete-evidence --declaration <profile.json>
```

Refused with exit `2` before anything runs: an invalid or batch-scope declaration, a `target_id`
other than the one `--target` (so `demo-escrow`, which runs two targets, is refused), or a known
identity mismatch.

## Two results, reported separately

**Declared scope** is `satisfied` only when every declared scenario has a run whose ledger:
is bound to this declaration's digest, reads against its trace, accounts for every declared
position (`held`, `violated`, or `inapplicable` with a reason and permission), has no violation
and has at least one applicable held verdict. Program, lock and validity window must match.

**Campaign disposition** is `accepted` only when the declared scope is satisfied and, across
**all** runs, declared or not, there is no unexpected rejection, setup error or recorded
violation, and no declared scenario is missing.

| Run | Declared scenario | Undeclared scenario |
| --- | --- | --- |
| Ledger | Required | Not required |
| Outcome shown | Yes | Yes |
| Violation or setup error | Fails | Fails |
| Unexpected rejection (`execution_failure`) | Fails | Fails |
| Expected rejection | Already a `pass` under the scenario's own expectation. Its required positions still need evidence, or a permitted, reasoned exclusion | Already a `pass` |
| Pass with no applicable check | Fails | Does not fail |

Nothing is reclassified: an expected rejection is only one the scenario action already declares.

The report would carry `declared_scope` and `campaign_disposition` as separate properties and test
cases. Exit codes: `0` accepted, `1` not accepted, `3` a setup error, `2` invalid input. `run`
keeps its exit codes and does not judge evidence.

The Framework's strict renderer fails every pass without a ledger, so with a declaration Master
would render the historical test cases and add the two results. Without a declaration, strict
reporting stays exactly as it is today.

## Required Framework amendment (dependency request)

To be accepted in the Framework and adopted here before any Master recording work. This section is
the request. No Framework change has been made and no Framework issue has been filed.

### A. Declaration digest in the evidence

- `RequiredPropertyEvidence` gains an optional `declaration_sha256`: SHA-256 of the exact
  declaration bytes.
- The Framework computes it from those bytes when building requirements, so a caller cannot
  supply a digest of something else.
- Assessment treats a missing or different digest as evidence `unavailable` whenever the claim
  is about a specific declaration. VIEW-1 and the property catalog expose it, and the redaction
  rule for it is stated.
- Additive in schema v1. The current ledger type accepts unknown fields, so earlier readers still
  load such files, but they ignore the digest and drop it if they rewrite the file.
- The observation digest does not cover the ledger. The declaration digest identifies the
  declaration. It does not make a saved file tamper-proof.

### B. Identity binding before execution

The escrow adapter reads each program from disk inside `run`, and no interface reports its
identity first. A Master-side hash would copy the adapter's path logic and could hash different
bytes from those executed. So the Framework must:

- load the program bytes, compare them and the build lock with the requirements, and execute
  those same bytes;
- refuse a **mismatch** before any instruction, for the whole campaign, so nothing runs;
- report **unestablished** identity (for example a lock recorded as `unavailable`) distinctly,
  and never mark such a ledger as bound;
- record the binding state with the ledger.

### C. Reviewed samples

Synthetic, checksummed samples under HANDOFF-1: a bound passing campaign, a different
declaration digest, an unestablished identity and a historical ledger without the digest.

### Acceptance

Mismatched program and mismatched lock execute nothing. An edited declaration with an unchanged
version is detected. Historical files load unchanged. Serial and parallel runs stay identical.
Without requirements, output is byte-identical to before.

## Historical compatibility

- Without `--declaration`, `run` writes what it writes today.
- Existing campaigns keep their meaning. None gains a ledger or a digest.
- A ledger without a digest, or with an unestablished identity, is `unavailable` for any claim
  about a declaration. It stays readable.
- `report` stays `legacy` by default.

**Reporting today (#51).** `report --declaration` states
`tokenscope.declaration.binding=unavailable` and fails the gate, so no declaration result can
pass. It reports separately, as `tokenscope.declaration.consistency`, whether the evidence agrees
with the supplied file, and leaves each run's recorded states unchanged. The two results in this
design replace that once amendment A is adopted.

## Scenario inventory (decision 5)

**Implemented and merged in #52.**

```sh
tokenscope scenarios [--target demo-escrow|demo-escrow-vulnerable|demo-escrow-corrected]
                     [--suite core|extensions|profiles|all|full|corpus] [--format text|json]
```

Lists each predefined scenario's ID, name, target, suite membership, step actions, which actions
expect rejection, and the recorded expectation of the two checked-in corpus cases: 60 scenarios
across both targets. It builds the fixed suites in memory and reads only those two cases, by ID.
It runs nothing, loads no program, generates no seeded or guided scenario, takes no spec or
external target and writes nothing. [Format](../../FORMAT.md#scenario-inventory)

It gives the scenario IDs a declaration must name before a run.

## Verification

Owned built-in escrow fixtures, checked-in corpus cases and reviewed saved samples only.

### Negative results kept as regression evidence

On the corrected escrow core suite (14 runs, step position 0), with the current strict gate:

| Required | JUnit failures | Skipped (unexpected rejection) | Fail the gate |
| --- | --- | --- | --- |
| `INV-ACCT-001` | 2 | 2 | 4 |
| `INV-SOLV-001` | 0 | 2 | 2 |
| `INV-SOLV-001` and `INV-CUST-001`, exclusions allowed | 1 | 2 | 3 |

These came from a local probe that was not committed. The implementation adds them as tests.

**The corrected suites are not expected to be accepted, and the gate is not to be weakened to
make them.** Each predefined suite on this target contains unexpected rejections: core 2 of 14
(`failure-insufficient-funds`, `frozen-source-deposit-rejected`), extensions 5 of 10 plus one
violation, profiles 3 of 5 plus one violation. The names suggest some rejections are intended, but
the scenarios declare no such expectation. Changing that would be a separate, reviewed change to
the scenarios.

The generic share-ledger control has no applicable built-in check and no evaluator for its batch
checks, so it is a negative control only.

### Expected results after implementation

| Control | Declared scope | Disposition |
| --- | --- | --- |
| Corrected core, declared over scenarios where the property holds | satisfied | **not accepted**: unexpected rejections |
| Vulnerable escrow with its own declaration | not satisfied | not accepted |
| Violation only in an undeclared scenario | satisfied | not accepted |
| A declared scenario the run does not contain | not satisfied | not accepted |
| Position beyond the trace, or wrong definition version | not satisfied | not accepted |
| Edited declaration, same version | unavailable | not accepted |
| Mismatched program or lock | nothing runs, exit `2` | none |
| Unestablished identity | unavailable | not accepted |
| Historical ledger | unavailable | not accepted |
| Reviewed bound passing sample (amendment C) | satisfied | **accepted** |
| No declaration | unchanged from today | unchanged |

The only end-to-end `accepted` result available is a reviewed saved sample: `run` cannot run one
chosen scenario, and no predefined suite is free of unexpected rejections. A clean owned control
would be a new reviewed fixture, which this proposal does not add.

## Exact file claims

### Inventory (done, #52)

Used `crates/tokenscope-cli/src/{lib.rs,commands.rs}`, `crates/tokenscope-cli/tests/cli.rs` and
`FORMAT.md`, as claimed. No further claim.

### Recording (only after the amendment is adopted)

| File | Change |
| --- | --- |
| `crates/tokenscope-cli/src/lib.rs` | `run --declaration` |
| `crates/tokenscope-cli/src/commands.rs` | Validate, preflight identity, pass requirements, two-result report |
| `crates/tokenscope-cli/tests/cli.rs` | The controls above |
| `FORMAT.md`, `docs/development-status.md` | Format and V08 record |

Adoption of the Framework revision is a separate M04 change to the component pins, `Cargo.lock`,
the integration manifest and export approval, none authorized here.

Not claimed: `run --config`, the terminal UI and its runner, `replay`, `minimize`, `corpus`,
`sbf-run`, `scan`, the HTTP provider and Web.

## Implementation handoff

Product base: M04-4A `c8b6705c1830acd0167e3a19e7e04b6221bb645d` or later, with Framework
`719fa6d2c9833cafa20599239832b84eb4751bc5`.

### Amendment reconciliation

| Request | Delivered by | State |
| --- | --- | --- |
| A. Declaration digest in the evidence | Framework [#30](https://github.com/Zerovant-Labs/tokenscope-framework/pull/30), completed by [#31](https://github.com/Zerovant-Labs/tokenscope-framework/pull/31) (`2f14789`) | Accepted, adopted in M04-3 |
| B. Identity binding before execution | Framework [#32](https://github.com/Zerovant-Labs/tokenscope-framework/pull/32) (`719fa6d`) | Accepted, adopted in M04-4A |
| C. Reviewed samples | #30 submitted them, #31 reviewed them: `fixtures/declaration-identity/`, manifest SHA-256 `b42d7ec9218f7725d3098a4d8ed284514f939a5b5a54e546f4c21e74bfd24f9d` | Accepted, adopted in M04-3 |

All producer dependencies are accepted. The blockers *Framework amendment* and *M04 adoption* are
cleared. The contract is Framework's
[checked campaign execution](https://github.com/Zerovant-Labs/tokenscope-framework/blob/719fa6d2c9833cafa20599239832b84eb4751bc5/docs/specifications/declaration-identity.md#checked-campaign-execution).

### `run --declaration`

1. Read the file once. `CompatibilityProfile::from_json` takes those original bytes. Never
   re-serialize before parsing or hashing.
2. Refuse before anything runs, exit `2`: an invalid or batch-scope declaration, or a `--target`
   whose single target differs from `target_id`. `demo-escrow` runs two targets and is refused.
3. The CLI already registers the build lock with `set_runtime_dependency_lock_sha256`. Keep that.
   The digest a declaration must name is `cargo_lock_sha256` in `integration/components.toml` for
   the build in use. A declaration written for an earlier composition is refused.
4. Attach `PropertyRequirements::from_profile(&profile)` with
   `Engine::with_property_requirements`, then call `Engine::run_campaign_checked`, only for a
   declared run. Without `--declaration` keep `run_campaign_parallel` and identical output.
5. Map the results:

| Result | CLI behavior |
| --- | --- |
| `IdentityMismatch { field, expected, actual }` | Name all three, write no artifact, exit `2` |
| `UnsupportedTarget` | Write no artifact, exit `2` |
| `Preparation` | Setup error, write no artifact, exit `3` |
| `Ok(None)` | Existing cancellation behavior, no partial artifact |
| `Ok(Some(campaign))` | Write artifacts with the ledgers as produced. `run` keeps its exit codes and judges no evidence |

A field the host cannot establish does not refuse the run. Its ledger records `unestablished`.
Never fill, repair or add a ledger or digest afterward.

### Report

`report --declaration` currently always adds *binding is unavailable*. Replace that with two
separate results, each a JUnit property and test case:

- `declared_scope`: satisfied only as defined in
  [Two results](#two-results-reported-separately). Use Framework's
  `Campaign::assess_compatibility_profile` evidence result and recorded ledger binding. Do not
  reimplement its rules. Master observes no runtime, issuer or target context, so it keeps passing
  those as unavailable and claims **no compatibility disposition**.
- `campaign_disposition`: accepted only when declared scope is satisfied and, over **all** runs,
  there is no unexpected rejection, setup error or recorded violation and no declared scenario is
  missing. Framework does not apply this gate.

Exit: `0` accepted, `1` not accepted, `3` setup error, `2` invalid input. Strict reporting without
a declaration and `legacy` reporting stay as they are. Check the validity window at report time.

### Controls

Keep every row of [Expected results](#expected-results-after-implementation) as a test, with the
[negative results](#negative-results-kept-as-regression-evidence). Positive sample:
`campaign-bound-v1.json` with `declaration-v1.json`. Its lock digest is synthetic, so it tests
saved-report acceptance only. Using it with `run` must be refused as a mismatch. Also cover:
`campaign-unbound-v1.json`, `campaign-mismatched-v1.json`, `declaration-edited-v1.json`,
historical `campaign-v1.json`, serial and parallel equality, cancellation, and unchanged bytes
without a declaration. The existing test that expects `binding=unavailable` changes with this
work.

### Claims and exclusions

[Exact file claims](#exact-file-claims) are unchanged: `crates/tokenscope-cli/src/lib.rs`,
`src/commands.rs`, `tests/cli.rs`, `FORMAT.md` and `docs/development-status.md`. Not claimed:
`run --config`, the terminal UI and its runner, `replay`, `minimize`, `corpus`, `sbf-run`, `scan`,
the HTTP provider and Web. No new scenario, target or execution capability.

### As implemented

Claims were the five files above and this document. Differences from the plan:

- An end-to-end `accepted` result does not need a new control. Generated scenarios without
  rejections, declared over those with an applicable verdict, are accepted from `run`.
- Framework attaches declaration identity to declared scenarios only.
- `--declaration` also refuses `--spec`.
- Master tests cancellation before and at the checked call. Discarding partial results
  mid-campaign is Framework behavior, covered by its own tests.

Open: composed CLI, TUI, JUnit and Web parity under V08.
