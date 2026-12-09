# Persisted formats

All TokenScope documents are UTF-8 JSON with a top-level `schema_version` (currently **1**).
Readers must reject unknown versions with a structured error (`ModelError::UnsupportedSchema`).

## Scenario (`schema_version` 1)

| Field | Type | Notes |
|---|---|---|
| `schema_version` | u32 | must be 1 |
| `name` | string | 1..=128 bytes |
| `seed` | u64 | seed that generated it; 0 if hand-written |
| `target` | string | adapter id, e.g. `demo-escrow-vulnerable` |
| `mint.decimals` | u8 | |
| `mint.transfer_fee` | null or `{basis_points: u16 (<=10000), maximum_fee: u64}` | |
| `initial_balance` | u64 | minted to the depositor before the first action |
| `extensions` | array (0..=8), omitted when empty | `{"kind":"default_account_state","frozen":bool}`, `{"kind":"pausable"}`, `{"kind":"permanent_delegate"}`, `{"kind":"transfer_hook"}` |
| `actions` | array (1..=64) | one of: `deposit{amount}`, `withdraw`, `freeze_depositor`, `thaw_depositor`, `unauthorized_withdraw`, `pause`, `resume`, `enable_cpi_guard`, `disable_cpi_guard`, `thaw_vault`, `approve_delegate{amount}`, `revoke_delegate`, `delegate_transfer{amount}`, `permanent_delegate_drain{amount}`, `mismatched_deposit{mismatch,amount}`, `mismatched_withdraw{mismatch}`, `reinit_escrow`, or target-agnostic `generic{slot, amount?, expects_rejection?}` (each as `{"kind":...}`); `mismatch` is `wrong_mint \| wrong_vault \| wrong_token_program \| wrong_authority`; unknown kinds are rejected |

Scenario ID = `sc_` + first 8 bytes (hex) of SHA-256 over the compact JSON serialization.

## Finding (`schema_version` 1)

Fields: `id`, `target`, `scenario_id`, `seed`, `invariant_id`, `class`, `expected`, `observed`,
`deltas[]` (`label`, `account`, `before`, `after`), `logs[]`, `severity`, `severity_rationale`,
`reproduction` (`command`, `scenario`), `minimized` (scenario or null).

* `class`: `setup_error | execution_failure | invariant_violation | suspected_vulnerability`
  (`pass` is never persisted as a finding).
* `severity`: `info | low | medium | high`.
* Finding ID = `fd_` + first 8 bytes (hex) of SHA-256 over `target|scenario_id|invariant_id`.
  Loaders recompute and reject mismatches.

Later milestones extend this file with campaign, report and corpus formats.

## Execution trace (`schema_version` 1, embedded in campaigns)

`scenario_id`, `target`, `initial` and each step's `before`/`after` are *snapshots*:
`{vault_amount, vault_withheld (u64|null), escrow_recorded, depositor_balance, destination_balance,
depositor_frozen (bool), attacker_balance, vault_frozen (bool), mint_paused (bool|null),
source_cpi_guard (bool), delegate_allowance, hook_invocations (u64|null), issuer_balance}`. The last six fields
are optional on read (`serde(default)`) so older traces still load.
Steps: `{index, action, before, after, status, logs[], compute_units, raw_before?, raw_after?, observation?}` where `status` is
`{"status":"ok"}` or `{"status":"failed","error":string}`. `accounts[]` is `{label, address}`.
Traces also carry optional `raw_initial` and `observation_model` (`"escrow"` default, omitted when escrow; `"generic"` for target-agnostic traces whose authoritative state lives in `raw_before`/`raw_after` and `observation` `{value_flows[], state_deltas[], privilege_changes[], instruction_count?, invocations[]?, privilege_violations[]?}`).

Campaign traces may include `has_applicable_verdicts`. `true` means at least one
invariant verdict was held or violated. `false` means no verdict applied. Its
absence leaves applicability unknown, including for older campaign files.

Escrow and generic adapter traces may include `provenance` with `program_elf_sha256` (a map keyed
by base58 program ID), `scenario_config_sha256`, and
`runtime_dependency_lock_sha256`. These identify loaded ELF bytes, serialized
scenario configuration, and the workspace lockfile embedded in the producer.
Generic traces may also record `adapter_config_sha256` for effective provisioning
and resolved calls. Fingerprints cover identified target, companion, and
Token-2022 ELF inputs. Other bundled programs may be absent.
The lockfile hash does not describe all compile-time features or runtime settings.
Older traces omit this field. Campaign, scenario, and finding IDs are unchanged.

To compare a scenario replay with an earlier campaign, use
`tokenscope replay <scenario.json> --against <campaign.json>` and supply the
same target spec and invariant options where applicable. This compares
the first matching scenario's recorded provenance, outcome and invariant IDs.
A mismatch or missing provenance exits 4. Ordinary replay still accepts older
artifacts. Runtime setup failures retain exit 3.


## Campaign (`campaign.json`, `schema_version` 1)

`{schema_version, id, target, seed, runs[]}`; each run is
`{scenario, scenario_id, outcome, setup_error, trace, findings[]}`. `outcome` is one of
`pass | setup_error | execution_failure | invariant_violation | suspected_vulnerability`.
Campaign ID = `cp_` + first 8 bytes (hex) of SHA-256 over `target|seed` followed by `|<scenario_id>`
for each run. Campaigns contain no timestamps, so identical inputs give identical files.

## Report (`report.json`, `schema_version` 1)

`{schema_version, tokenscope_version, campaign_id, target, seed, totals, runs[], findings[]}`;
`totals` = `{executed, passed, execution_failures, invariant_violations, setup_errors, findings}`;
`runs[]` = `{scenario_id, name, outcome, setup_error, finding_ids[], provenance?, has_applicable_verdicts?, expected_rejections?}`.
`expected_rejections` counts recorded failed steps whose actions expected rejection
and is absent when the run has no trace. `passed` retains its meaning as a count of
legacy `pass` outcomes. Read the applicability field to determine whether checks ran.
Findings are the full `Finding` documents above. `report.txt` is the human-readable rendering of the same data;
`report.md` is the Markdown audit report; `report.sarif` is the SARIF 2.1.0 report for CI and
code-scanning integrations. `report.junit.xml` provides one JUnit test case per run and is
also available with `tokenscope report <campaign-id> --format junit`. Setup
errors are JUnit errors, violated invariants are failures, and unexpected execution
rejections without an invariant violation are skipped. Passing JUnit cases carry
the applicability detail in `system-out`. Reports use schema 1.


## Corpus case (`fixtures/corpus/<id>.json`, `schema_version` 1)

`{schema_version, id, description, scenario, expect}` with `expect = {outcome, violated[]}`
(sorted invariant IDs). ID = `rc_` + the scenario's content hash. Loaders recompute and reject
mismatches. `tokenscope corpus replay` compares the actual run to `expect`.

Optional `extended: true` enables extended invariants during replay. Optional
`target_spec` identifies a local generic SBF batch spec. Corpus add records its
absolute path. A matching explicit `--spec` takes precedence on replay, which
allows cases to move between machines. Replay trusted corpus files because their
specs refer to local files. Both fields are omitted when unset and do not affect
the case ID.

For a generic campaign, pass `tokenscope run --target <id> --spec <path>`. The
spec supplies the baseline scenario, whose target must match the spec's target ID.
With `--strategy guided`, `--seed` selects the order of action prefixes and
`--count` caps the number of additional scenarios. Matching corpus scenarios
take priority and must use the same provisioning and already declared generic
actions. Prefixes retain action order and never add new calls.

The [generic target guide](docs/guides/generic-targets.md) walks through a local
spec, a declared batch check, saved-campaign replay, and corpus spec relocation.

## Run configuration (`tokenscope run --config`)

```json
{"schema_version": 1, "target": "demo-escrow", "seed": 7, "generated": 10, "builtin_suite": true}
```

`seed` (default 0), `generated` (default 0, max 10,000), `builtin_suite` (default true, meaning the core suite),
`suite` (`none | core | extensions | profiles | all | full`, overrides `builtin_suite`), `strategy`
(`random | extended | guided | stateful`, default `random`), and `extended` (bool, default `false`,
enabling all 13 invariants), and `jobs` (integer 1–16, default 1) are optional.
Unknown keys are rejected. The CLI equivalent is `tokenscope run --jobs <n>`.
Worker count does not change the order or ID of a completed campaign.

## Limits

JSON documents larger than 32 MiB are rejected before parsing; nesting is limited by serde_json (128 levels);
scenarios allow at most 64 actions, 8 extensions and a 128-byte name. See `docs/dependency-review.md`.

## Artifact directory layout

`<out>/<campaign-id>/campaign.json`, `report.json`, `report.txt`, `report.md`, `report.sarif`,
`findings/<finding-id>.json` (input for `minimize`), `scenarios/<scenario-id>.json` (input for `replay`).

## Compatibility policy

Any change to a persisted format that older readers cannot parse bumps `schema_version`; readers
reject versions they do not know.
