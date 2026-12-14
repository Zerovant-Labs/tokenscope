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

Changes that older readers cannot parse require a new `schema_version`.
Readers reject versions they do not know. Optional v1 fields documented above
may be absent from older artifacts.
