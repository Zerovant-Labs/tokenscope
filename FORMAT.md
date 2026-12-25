# Persisted formats

The versioned TokenScope records below use UTF-8 JSON with a top-level
`schema_version` of **1**. Readers reject unsupported versions. Text,
Markdown, JUnit XML, and SARIF are report projections described below.

## Scenario (`schema_version` 1)

| Field | Type | Notes |
|---|---|---|
| `schema_version` | u32 | must be 1 |
| `name` | string | 1..=128 bytes |
| `seed` | u64 | seed that generated it; 0 if hand-written |
| `target` | nonempty string | Built-in or registered adapter ID, such as `demo-escrow-vulnerable` |
| `mint.decimals` | u8 | |
| `mint.transfer_fee` | null or `{basis_points: u16 (<=10000), maximum_fee: u64}` | |
| `initial_balance` | u64 | Amount minted to the depositor for escrow scenarios |
| `extensions` | array (0..=8), omitted when empty | `{"kind":"default_account_state","frozen":bool}`, `{"kind":"pausable"}`, `{"kind":"permanent_delegate"}`, `{"kind":"transfer_hook"}` |
| `actions` | array (1..=64) | one of: `deposit{amount}`, `withdraw`, `freeze_depositor`, `thaw_depositor`, `unauthorized_withdraw`, `pause`, `resume`, `enable_cpi_guard`, `disable_cpi_guard`, `thaw_vault`, `approve_delegate{amount}`, `revoke_delegate`, `delegate_transfer{amount}`, `permanent_delegate_drain{amount}`, `mismatched_deposit{mismatch,amount}`, `mismatched_withdraw{mismatch}`, `reinit_escrow`, or target-agnostic `generic{slot, amount?, expects_rejection?}` (each as `{"kind":...}`); `mismatch` is `wrong_mint \| wrong_vault \| wrong_token_program \| wrong_authority`; unknown kinds are rejected |

The scenario ID is `sc_` plus the first 8 bytes of SHA-256 in lowercase hex.
TokenScope hashes compact JSON serialized from the parsed scenario.

## Finding (`schema_version` 1)

Finding fields include `schema_version`, `id`, `target`, `scenario_id`, `seed`, `invariant_id`, `class`, `expected`, `observed`,
`deltas[]` (`label`, `account`, `before`, `after`), `logs[]`, `severity`, `severity_rationale`,
`reproduction` (`command`, `scenario`), `minimized` (scenario or null).

* `class`: `setup_error | execution_failure | invariant_violation | suspected_vulnerability`
  (`pass` is never persisted as a finding).
* `severity`: `info | low | medium | high`.
* Finding ID = `fd_` + first 8 bytes (hex) of SHA-256 over `target|scenario_id|invariant_id`.
  Loaders recompute and reject mismatches.

The engine records a finding when an invariant is violated. A severity bucket
and its rationale accompany the observed evidence. `suspected_vulnerability`
requires human judgment. [Invariant reference](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md)

## Execution trace (`schema_version` 1, embedded in campaigns)

The trace contains `schema_version`, `scenario_id`, `target`, `accounts[]`,
`initial`, and `steps[]`. The `initial` field and each step's `before` and
`after` fields have the escrow snapshot shape
`{vault_amount, vault_withheld (u64|null), escrow_recorded, depositor_balance, destination_balance,
depositor_frozen (bool), attacker_balance, vault_frozen (bool), mint_paused (bool|null),
source_cpi_guard (bool), delegate_allowance, hook_invocations (u64|null), issuer_balance}`. The last six fields
are optional on read (`serde(default)`) so older traces still load.

Each account reference is `{label, address}`. A step contains
`{index, action, before, after, status, logs[], compute_units, raw_before?, raw_after?, observation?}`.
Its `status` object is `{"status":"ok"}` or `{"status":"failed","error":string}`.

The optional `observation_model` defaults to `"escrow"` when absent. For
`"generic"` traces, read `raw_initial`, `raw_before`, `raw_after`, and
`observation` for target evidence. A raw snapshot contains `total_lamports`
and `accounts[]` with `{address, owner, lamports, executable, data_hex, data_len}`.
An observation can contain `value_flows[]`, `state_deltas[]`,
`privilege_changes[]`, `invocations[]`, and `privilege_violations[]`. Empty
lists are omitted. `instruction_count` defaults to 1 when omitted. Value flow
quantities and deltas are signed `i128` JSON integers and may require a
lossless parser. [Generic observation requirements](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md#generic-campaign-observations)

Campaign traces may include `has_applicable_verdicts`. `true` means at least one
invariant verdict was held or violated. `false` means no verdict applied. Its
absence leaves applicability unknown, including for older campaign files.

Escrow and generic adapter traces may include `provenance` with `program_elf_sha256` (a map keyed
by base58 program ID), `scenario_config_sha256`, and
`runtime_dependency_lock_sha256`. These identify loaded ELF bytes, serialized
scenario configuration, and the composed producer's build-time Cargo lockfile.
Generic traces may also record `adapter_config_sha256` for effective provisioning
and resolved calls. Fingerprints cover identified target, companion, and
Token-2022 ELF inputs. Other bundled programs may be absent.
The CLI embeds its product lockfile's SHA-256 at build time. The
[component manifest](integration/components.toml) records that digest and
the Framework, Scan, Web, and fixture revisions. A standalone Framework
consumer can register its own build lock identity. An unconfigured
consumer records `unavailable`. Compare compiler features and runtime
settings separately. Provenance is
optional on read and is independent of campaign, scenario, and finding IDs.

A trace may also include these optional v1 fields. Each is absent from older
artifacts and leaves its subject unknown when absent. The Framework owns their
meaning. This file names only the persisted fields.

- `environment`: PROVENANCE-1 v1 identity of the producing adapter, runtime and
  host, with explicit availability for fields the producer could not establish.
  [Type](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/crates/tokenscope-model/src/trace.rs)
- `resources`: observed wall time, CPU time, peak memory and output size, each with an
  availability state. It is a measurement record, not a limit or a verdict.
  [Type](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/crates/tokenscope-model/src/trace.rs)
- `instruction_coverage`: OBSERVATION-1 v1 executed instruction locations per program and ELF
  SHA-256, with the retention limit and a truncation flag. It has no total, so it supports no
  percentage. An absent record means unavailable, not zero.
  [Type](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/crates/tokenscope-model/src/trace.rs)
- `required_property_evidence`: PROPERTY-1 v1 record of the properties a
  versioned declaration required for this trace. It carries `producer_namespace`,
  `profile_id`, `profile_version`, `observation_sha256` and `properties[]`.
  [Declaration identity v1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/declaration-identity.md)
  adds optional `declaration_sha256` (exact UTF-8 file bytes) and `identity`
  (`bound`, `mismatched` or `unestablished`). The binding covers the primary
  program, its ELF and the recorded build lock. Mismatched or unestablished
  identity prevents a positive result. Recorded positions and violations remain
  visible. Historical ledgers without either field keep their original meaning.
  Each required position is a zero-based index into `steps[]`, even when a step's own
  `index` differs. An absent record leaves required-property history unknown. It does
  not change the meaning of `has_applicable_verdicts`.
  [Specification](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/property-evidence.md)

To compare a scenario replay with an earlier campaign, use
`tokenscope replay <scenario.json> --against <campaign.json>` and supply the
same target spec and invariant options where applicable. This compares
the first matching scenario's recorded provenance, outcome and set of violated
invariant IDs. Builds with changed provenance can still produce the same
outcome and invariant IDs. Ordinary replay accepts older scenarios. See the
[exit codes](#campaign-and-corpus-exit-codes) for comparison errors.


## Campaign (`campaign.json`, `schema_version` 1)

The campaign contains `{schema_version, id, target, seed, runs[]}`. Each run is
`{scenario, scenario_id, outcome, setup_error, trace, findings[]}`. `outcome` is one of
`pass | setup_error | execution_failure | invariant_violation | suspected_vulnerability`.
Setup failures have a `null` trace. The campaign ID is `cp_` plus the first 8
bytes of SHA-256 in lowercase hex over `target|seed` followed by `|<scenario_id>`
for each run in order. Campaigns omit timestamps. Compare provenance and
outcomes when checking reproducibility of an execution.

Saved summaries and findings keep the meaning they had when written. A
run's classification says how the run ended. It is independent of whether a
declared property set was fully evidenced. Completeness is scoped to a
versioned requirement declaration and counts its positions as `required`,
`observed`, `held`, `violated`, `inapplicable`, `excluded`, `missing` and
`unknown`. Do not merge these states into one pass or fail. A campaign with no
declaration, or only findings, supplies no required-property numerator or
denominator.

## Report (`report.json`, `schema_version` 1)

The JSON report contains `{schema_version, tokenscope_version, campaign_id, target, seed, totals, runs[], findings[]}`.
`totals` = `{executed, passed, execution_failures, invariant_violations, setup_errors, findings}`;
`runs[]` = `{scenario_id, name, outcome, setup_error, finding_ids[], provenance?, has_applicable_verdicts?, expected_rejections?}`.
`expected_rejections` counts recorded failed steps whose actions expected rejection
and is absent when the run has no trace. `passed` counts `pass` outcomes,
including runs without an applicable verdict. Read `has_applicable_verdicts`
to distinguish held checks from missing or inapplicable evidence.
Findings are the full `Finding` documents above. `report.txt` is the human-readable rendering of the same data;
`report.md` is the Markdown audit report; `report.sarif` is the SARIF 2.1.0 report for CI and
code-scanning integrations. `report.junit.xml` provides one JUnit test case per run and is
also available with `tokenscope report <campaign-id> --format junit`. Setup
errors are JUnit errors, violated invariants are failures, and unexpected execution
rejections without an invariant violation are skipped. Passing JUnit cases carry
the applicability detail in `system-out`.


## Producer and product versions

`tokenscope_version` in saved artifacts, and `Tool Version` in reports, name the **Framework
producer** that built the artifact: the version of its report crate, `0.1.0` at the pinned
revision. It is not the product version. `tokenscope --version`, the archive and `/health` give the
product version, `0.2.0`. The two move independently, and the product does not rewrite the
producer's value. Identify a build by its revision and lock digest.

## JUnit evidence policy

`tokenscope report <campaign-id> --format junit` takes `--junit-policy`:

- `legacy`, the default, is the output described above, byte for byte. It is also what `run`
  writes to `report.junit.xml`. A passing run stays passing even when no check applied or its
  required evidence is incomplete. **It is not a property gate.**
- `require-complete-evidence` uses the Framework's `RequireCompleteEvidence` report. A passing
  run is a failure unless every recorded required property is complete and held, with an
  applicable verdict. A missing or unreadable ledger, such as a stale observation digest, is a
  failure.

The strict report ends with a `tokenscope.required-evidence` test suite. Its properties record
`tokenscope.junit_policy` and, for each run by position, `completeness` (`complete`,
`incomplete`, `unavailable` or `undeclared`) and, separately, `satisfaction` (`held`,
`violated` or `not established`). Its one test case gates the campaign: it fails for a failed
or unestablished run, a rejected run (which JUnit would only mark skipped), a setup error or a
campaign with no runs. The strict command exits `0` when the gate passes, `1` when it does not
and `3` when a run had a setup error. With `--declaration` the report differs, as
[below](#required-property-declarations).

### Required-property declarations

A declaration is a PROFILE-1 `compatibility_profile` v1 file with campaign scope, as the
Framework specifies it. `tokenscope declaration <file>` validates and prints one. A declaration
is requirements, never evidence. Its identity is the SHA-256 of its exact bytes.

#### Recording: `run --declaration`

`run --target <target> --declaration <file>` records required-property evidence as the campaign
executes. The target must be the one built-in escrow the declaration names:
`demo-escrow-vulnerable` or `demo-escrow-corrected`. It cannot be combined with `--config` or `--spec`.
`runtime.dependency_lock_sha256` must name this build's product lock, `cargo_lock_sha256` in the
[component manifest](integration/components.toml). The declaration changes no scenario,
invariant or outcome.

The Framework checks the whole scenario set before anything runs and executes the bytes it
checked.

| Refusal or result | Exit | Artifact |
| --- | --- | --- |
| Invalid or batch-scope declaration, unsupported or different target | `2` | none |
| Known target, program, ELF or lock mismatch, naming the field, expected and actual values | `2` | none |
| Programs or scenarios cannot be prepared | `3` | none |
| Cancelled | as for any cancelled run | none for the stopped campaign |
| Completed | as without a declaration | the campaign with the Framework's ledgers |

`run` judges no evidence. Declaration identity is attached for declared scenarios only, and
identity that cannot be established is recorded as `unestablished`. Without `--declaration`, `run`
behaves and writes as before. Nothing adds a ledger or digest to a saved campaign.

#### Report

`report <id> --format junit --junit-policy require-complete-evidence --declaration <file>`
renders the historical test cases and adds two separate results.

- `tokenscope.declared_scope` is the Framework's saved-campaign evidence result: `satisfied`,
  `violated`, `incomplete`, `no_applicable_verdicts`, `missing` or `unavailable`. Outside the
  validity window at `--assessed-at <unix seconds>` or now, it is `outside_validity_window`.
  `satisfied` needs a ledger bound to these bytes for every declared scenario, complete, without
  a violation and with an applicable held verdict.
- `tokenscope.campaign_disposition` is `accepted` or `not_accepted`. It is `accepted` only when
  the declared scope is satisfied and **no run**, declared or not, has a setup error, an
  unexpected rejection or a recorded violation.

Exit `0` is accepted, `1` not accepted, `3` a setup error in any run and `2` invalid input.
A ledger without a digest, or with a mismatched or unestablished identity, cannot satisfy a
declaration. Runtime name and version, issuer policy and exclusions are **not** verified, the
target context is not observed, and no compatibility disposition is produced. Without a
declaration, strict reporting applies only what the campaign itself recorded.

## Scenario inventory

`tokenscope scenarios` lists the predefined local control scenarios of the built-in escrow
targets. It runs nothing, loads no program, generates no seeded or guided scenario and writes
nothing. `--target` takes `demo-escrow-vulnerable`, `demo-escrow-corrected` or `demo-escrow`,
the default, for both. `--suite` takes `core`, `extensions`, `profiles`, `all`, `full` or
`corpus`; without it every one is listed. Invalid input exits `2`.

`--format json` writes `{schema_version: 1, kind: "scenario_inventory", scenarios[],
corpus_cases_not_installed[]}`. Each scenario is `{scenario_id, name, target, suites[],
actions[], corpus_case}`:

- `scenario_id` is the content identity a campaign records. A scenario listed by several suites
  appears once, with each in `suites`.
- `actions[]` are `{action, expects_rejection}`. The flag is the scenario's own expectation. A
  name that suggests failure records none.
- `corpus_case` is `{case_id, expected_outcome, expected_violations[]}` for a checked-in corpus
  case, else `null`. Suite scenarios record no outcome expectation.

Only the checked-in cases are read, by ID, from `fixtures/corpus` under the working directory.
Those not found there are listed in `corpus_cases_not_installed`.

## Framework-defined artifacts and projections

The product writes only the artifacts above, at `schema_version` 1. The following
are defined and versioned by the Framework at the revision in the
[component manifest](integration/components.toml). The product does not write them.
Each is a separate document or a derived view. None changes a v1 artifact above, and
none needs a migration of one. Keep the original bytes to read an artifact with its
original reader.

| Name | Persisted shape | Reader checks | Specification |
| --- | --- | --- | --- |
| Campaign property catalog | `kind: "campaign_property_catalog"`, `schema_version` 1, `source_campaign_sha256` | its own kind and version | [PROPERTY-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/property-evidence.md) |
| Redacted campaign report | `kind: "redacted_campaign_report"`, `schema_version` 1, `source_campaign_sha256` | its own kind and version. Unknown fields are rejected. | [Q22](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/evidence-redaction.md) |
| Portable evidence package | `kind: "portable_evidence"`, `schema_version` 1 | the trusted archive digest, kind, version, audience, size and every member digest before any member is read | [PROVENANCE-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/portable-evidence.md) |
| Compatibility profile and assessment | PROFILE-1 v1 declaration. The product reads one, as above, and writes no assessment. | scope, provenance and completeness | [PROFILE-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/compatibility-profile.md) |
| Saved-evidence projection | none. VIEW-1 v1 is derived display data. | the saved artifact's kind, `schema_version` and 32 MiB size before decoding | [Samples](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/fixtures/saved-evidence/manifest.json) |
| Saved comparison | none. Derived from two saved sources. | both sources' versions and identity | [PROVENANCE-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/saved-comparison.md) |

A VIEW-1 projection is computed from the saved bytes and never replaces them. It
names the source by SHA-256 and positions by zero-based source index. It keeps
`observed`, `absent`, `missing`, `unknown`, `redacted` and `unavailable` apart and
writes quantities as exact signed base-10 strings with their unit and scale, never as
floating point. A reader must not treat a field it cannot resolve as zero or false. The
VIEW-1 version is independent of the artifact `schema_version`.

Reading or projecting a saved artifact is read-only. It starts no scenario, worker,
RPC call or replay and writes no file.

`tokenscope runtime` reads EXEC-1 (`tokenscope.execution.v2`, `schema_version` 2) envelopes of at
most 1 MiB. Its JSON views are derived and are not inputs. [Guide](docs/r3/b2.md)

[Scan](https://github.com/Zerovant-Labs/tokenscope-scan/blob/67fa1ef823a8632b72737a6acc486c8cb65b13ed/docs/scanner.md)
responses keep the SCAN-V1 shape. Each AutoScan check has one `outcome`:

| Outcome | Meaning | Counts toward a score |
| --- | --- | --- |
| `ok` | At least one amount was compared, with no new mismatch finding. It does not mean every amount was. | Yes |
| `mismatch` | Accounting differed under the fee configuration. | Yes |
| `reverted` | The fee replay failed. Read the associated finding when present. | Yes |
| `rejected` | The program refused the fee mint. | No |
| `prefix-reverted` | An earlier step failed, so this instruction's result is inconclusive. | No |
| `not-compared` | The replay succeeded but no amount could be compared. | No |

`score` is null unless at least one check counts. Consumers must treat an unknown outcome as not
counted. A saved report keeps its original outcomes: an `ok` recorded before Scan `e1f3606` does
not by itself show that an amount was compared. The library also checks saved evidence against a
compatibility profile and writes no product artifact.

## Reading saved and local input

These commands run nothing and write nothing.

| Command | Reads | Shows |
| --- | --- | --- |
| `view <file> --kind <kind>` | `campaign`, `trace`, `report`, `redacted-report` or `batch`, at most 32 MiB | The saved-evidence projection as text or VIEW-1 JSON, including the recorded declaration binding and digest |
| `tui --import <campaign.json>` | A saved campaign | The same evidence on the terminal screens. The Execution screen shows recorded instruction coverage |
| `tui --import <a> --compare <b>` | Two saved campaigns | Differences, after eligibility. Sources that cannot be compared show none |
| `tui --spec <spec.json>` | A local generic SBF spec and the programs it names | A preview of identity, paths, digests, accounts, calls and limits |

Instruction coverage shows `not recorded` when a run has no record, and marks a record that fails
Framework validation, truncation and a program identity that differs from the run's own
fingerprints. It is not evidence of any property.

**The preview is not execution readiness or certification.** It validates the spec with
Framework's strict reader and limits programs to 16 MiB each and 64 MiB together. It does not
check deployment limits or that a program loads. Running a generic spec in the terminal UI is
disabled; `run --spec` and `sbf-run` execute a spec's programs in-process with no memory limit,
deadline or sandbox. [Design and behavior](docs/decisions/local-generic-configuration.md#read-only-preview-as-implemented)

Text output shows control and direction characters from input files as visible escapes. JSON
keeps values as recorded. Legacy JUnit and text reports are not property gates.

## Product lock identity

A campaign records `runtime_dependency_lock_sha256`, the SHA-256 of the producing build's
`Cargo.lock`. A declaration must name the lock of the build that runs it: `cargo_lock_sha256` in
the [component manifest](integration/components.toml). **Any change to the product lock changes
this value**, and a declaration naming an earlier one is refused until it is updated. Saved
campaigns keep the value they recorded.

## Corpus case (`fixtures/corpus/<id>.json`, `schema_version` 1)

`{schema_version, id, description, scenario, expect}` with `expect = {outcome, violated[]}`
(sorted invariant IDs). ID = `rc_` + the scenario's content hash. Loaders recompute and reject
mismatches. `tokenscope corpus replay` compares the actual run to `expect`.

Optional `extended: true` enables extended invariants during replay. Optional
`target_spec` identifies a local generic SBF batch spec. `corpus add` records its
absolute path. A matching explicit `--spec` takes precedence on replay, which
allows cases to move between machines. Replay trusted corpus files because their
specs refer to local files. `target_spec` must contain non-whitespace text,
be at most 512 bytes,
and contain no NUL. Both optional fields are omitted when unset and are outside
the case ID hash.

For a generic campaign, pass `tokenscope run --target <id> --spec <path>`. The
spec supplies the baseline scenario, whose target must match the spec's target ID.
With `--strategy guided`, `--seed` selects the order of action prefixes and
`--count` caps the number of additional scenarios. Matching corpus scenarios
take priority and must use the same provisioning and already declared generic
actions. Prefixes retain action order and never add new calls.

The [generic target guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md) walks through a local
spec, a declared batch check, saved-campaign replay, and corpus spec relocation.

## Run configuration (`tokenscope run --config`)

```json
{"schema_version": 1, "target": "demo-escrow", "seed": 7, "generated": 10, "builtin_suite": true}
```

Only `schema_version` and `target` are required. The reader rejects unknown keys.

| Optional field | Default | Values and behavior |
| --- | --- | --- |
| `seed` | `0` | Unsigned 64-bit seed. |
| `generated` | `0` | Number of generated scenarios, up to 10,000. |
| `builtin_suite` | `true` | Whether to include the core suite when `suite` is absent. |
| `suite` | Selected by `builtin_suite` | `none`, `core`, `extensions`, `profiles`, `all`, or `full`. Overrides `builtin_suite`. |
| `strategy` | `random` | `random`, `extended`, `guided`, or `stateful`. |
| `extended` | `false` | Enables the 13-invariant catalog. `--extended` also enables it when using a config file. |
| `jobs` | `1` | Worker count from 1 through 16. Completed campaigns keep the same run order and ID across worker counts. |

Use the `jobs` field with `--config` and `--jobs` for an argument-driven run.
Use `--target` and `--spec` without `--config` to register generic targets.

## Campaign and corpus exit codes

| Exit | `run` and `replay` | `corpus replay` |
| --- | --- | --- |
| `0` | No setup errors or invariant violations. Read the run outcome for unexpected execution rejections and the applicability field for invariant evidence. | All executed cases match their expectations. |
| `1` | At least one invariant violation and no setup errors. A matching saved-campaign replay can also return `1`. | — |
| `2` | Invalid input, including an `--against` campaign without the requested scenario. | Invalid input, including an empty case selection. |
| `3` | Setup failure, which takes precedence over a violation or replay comparison. | At least one setup failure. |
| `4` | `replay --against` found changed or missing provenance, a changed outcome, or different violated invariant IDs. | A case outcome or violated-ID list differs from its expectation, with no setup error. |

A corpus case that reproduces an expected violation counts as a match.

Local jobs have their own exit codes: see [`tokenscope jobs`](docs/r3/m03.md#output-and-exit-codes).

## Limits

Local CLI and corpus document readers reject JSON larger than 32 MiB before
parsing. Serde JSON limits nesting to 128 levels. Scenarios allow at most 64
actions, eight extensions, and a 128-byte name. [Resource limits](docs/dependency-review.md#resource-limits-and-malformed-input)

## Artifact directory layout

`<out>/<campaign-id>/` contains `campaign.json`, `report.json`, `report.txt`,
`report.md`, `report.sarif`, and `report.junit.xml`. `findings/<finding-id>.json`
is the input to `minimize`. `scenarios/<scenario-id>.json` contains the replay
input for each distinct scenario associated with a finding.

## Compatibility policy

The [product support and update policy](docs/component-updates.md#product-support-and-update-policy)
states the support window, compatibility and breaking-change rules that apply from the first
release. No release exists yet.

Changes that older readers cannot parse require a new `schema_version`.
Readers reject versions they do not know. Optional v1 fields documented above
may be absent from older artifacts.
A reader also rejects a document whose declared `kind` differs from the reader's,
and a document that omits `schema_version`. Only legacy generic batch output has
no version. A newer Framework contract, such as PROPERTY-1, PROFILE-1 or VIEW-1,
adds optional fields or separate documents instead of changing `schema_version`.
The product pins one Framework revision, so an artifact written at an earlier pin
stays readable and its fields are never rewritten. The product's
[compatibility tests](crates/tokenscope-cli/tests/cli.rs) read the reviewed
Framework samples with and without the optional evidence.
