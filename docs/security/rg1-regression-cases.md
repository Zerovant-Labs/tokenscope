# RG-1 scope and regression cases

Planning revision TS-R2-7CB93BB6-P01. For the replacement `0.2.0` candidate under
[RG-1](assessment-methodology.md#regression-governance-developer-releases) 1.0. The designated release approver is
**Ayush Verma**. **Proposed: nothing here is approved.**

## Frozen required-property scope

Recorded before the replacement candidate is evaluated. The owner directed that it is neither
narrowed nor excepted.

| Item | Value |
| --- | --- |
| Target | `demo-escrow-corrected`, core suite, no generated scenarios |
| Fixture | `demo_escrow_corrected.so`, SHA-256 `ab852f66af893c8b201d1f6b20298d782e46fb84fe7a6e72068743131df1e71d` |
| Properties | `INV-ACCT-001`, `INV-SOLV-001`, `INV-ATOM-001`, `INV-CONS-001`, `INV-AUTH-001`, `INV-CUST-001` |
| Producer and definition | `campaign_registry`, `tokenscope-framework/escrow/v1` |
| Positions | Every step of every scenario below |
| Inapplicable | Allowed, and each needs a recorded reason |

| Steps per scenario | Scenarios |
| --- | --- |
| 1 | `sc_f27bec5382497841`, `sc_c75be8bcf57cb010`, `sc_51293a5a6c471d87`, `sc_d89c5bfb0bd80535`, `sc_6e148cfdf4fb8e25`, `sc_f2092ef13f9b2ade`, `sc_d23aac4034b15891`, `sc_e99524a2d85aa6bc`, `sc_b60819a8cafbb762` |
| 2 | `sc_f82a137d16b7a9ec`, `sc_e4332daca7b5012b`, `sc_1666d09bddca0d0d`, `sc_e887f80df0044f13` |
| 3 | `sc_8740ecbb21c43853` |

The replacement candidate has a new lock, so its declarations differ in
`runtime.dependency_lock_sha256` and therefore in digest. **Any other difference from the table
above, including a changed fixture digest, scenario identity or definition version, stops the
evaluation and returns to the owner.**

## How the corrected control is judged

Owner decision, TS-R2-7CB93BB6-P01. RG-1 judges the corrected control by its **declared scope**,
which must be `satisfied`. Two core-suite scenarios are expected negative controls: the program
must reject them.

| Scenario | ID | Expected |
| --- | --- | --- |
| `failure-insufficient-funds` | `sc_e99524a2d85aa6bc` | `execution_failure` |
| `frozen-source-deposit-rejected` | `sc_1666d09bddca0d0d` | `execution_failure` |

Neither records an expected rejection, so the strict report gives `campaign_disposition`
`not_accepted` and exits `1` for the corrected control as well. **The exit code alone does not
separate a good build from a bad one.** Read `declared_scope`, and confirm that these two are the
only runs that did not pass. Any other such run, or a different result for these, blocks.

The owner accepts Framework
[#39](https://github.com/Zerovant-Labs/tokenscope-framework/pull/39), the fail-closed follow-up to
#38.

## Cases

A case is **saved** only when its artifact exists and states an expected result.

| Case | Kind | Expected | Artifact and identity | State |
| --- | --- | --- | --- | --- |
| `rc_57eb493188fffb5c`, vulnerable escrow fee rounding | Positive control | `invariant_violation`: `INV-ACCT-001`, `INV-SOLV-001` | Framework `50425c1`, `fixtures/corpus/`, SHA-256 `73f8e4788034a92016da6aa4353268b98811b98bf4f97ce4488368cf1ac30109` | **Saved.** Passed on candidate `b3df807`. |
| `rc_887f80cfe420065b`, same scenario, corrected escrow | Negative control | `pass`, no violation | Same directory, SHA-256 `c09e8d127b9dc6cfad66224b9d4d351a8f1fd98d7dd9dae97fe3601d2b7f1366` | **Saved.** Passed on candidate `b3df807`. |
| SC02: replay with no recorded amount | Defect regression | Not a scored comparison | Scan `e1f3606`, `crates/tokenscope-scan/tests/contract.rs`, `replay_without_a_recorded_amount_is_not_a_scored_comparison` | **Saved** test. Passed in Scan's hosted CI. |
| SC02: built-in layout | Defect regression | Only the compared instruction is scored | Same file, `builtin_layout_scores_only_the_instruction_it_compares` | **Saved** test. Passed in Scan's hosted CI. |
| SC02 through the product: only `make_offer`, IDL without accounts | Defect regression | Two `not-compared` checks, null score, exit `0`; the full IDL still reports the fee mismatch | [`scripts/rg1-scan-case.py`](../../scripts/rg1-scan-case.py), run by the live demo workflow | **Saved.** Passes now; fails on the scanner before SC02, which scored 100. |
| Missing applicability reason | Defect regression | Every inapplicable position has a reason; declared scope `satisfied` | [`crates/tokenscope-cli/tests/rg1.rs`](../../crates/tokenscope-cli/tests/rg1.rs) with `fixtures/rg1-b3df807/` | **Saved.** Passes on Framework `c263de2`; failed on `50425c1`. |
| Vulnerable control under the same scope | Positive control | All 14 scenarios: 42 held, 18 violated, 60 excluded, status at every position as before the correction; `violated`, not accepted | Same test file, with `vulnerable-campaign-*` recorded by the `b3df807` build | **Saved.** Matches position for position. |
| Historical `b3df807` campaigns | Negative control | Stay `incomplete`, readable and unchanged | Same test file | **Saved.** |

Replay the first two with `tokenscope corpus replay --all --corpus <framework>/fixtures/corpus`
against the candidate's own fixtures. The product repository holds no corpus of its own.

### Re-issued declarations

The historical declarations with only the lock digest changed, in [`rg1/`](rg1/).

| File | SHA-256 |
| --- | --- |
| `declaration-1step.json` | `694f6eca4240ef651ea3a526a86c16bbfbe98cc872e5615c65b5eb77deb5c4b4` |
| `declaration-2step.json` | `0736b01777f047d734f61f051810d71c97d9d2467751c6f9568056ae9599b3cf` |
| `declaration-3step.json` | `f0a2c9cc02f5c2cbbba79af7eda348291ef70663af099a2d326a3dc9f80d2f5d` |

### Missing-reason evidence

| File | SHA-256 |
| --- | --- |
| `declaration-3-1step.json` | `b83616fb79b85b63ec8a1c09b6138e4a9f11bcdb76652a04215793c2b4136a58` |
| `declaration-3-2step.json` | `3d75fbf18f9dd88236681de3db5bfa6ac7e28da387245403566bcbd307ec9c05` |
| `declaration-3-3step.json` | `b5174d6d85db292fe423fd345c26b2c8133c83bfe84380069e97411db88f0c71` |
| `campaign-3-1step.json` | `99a5ab37111e6c9f984ff5f016dd5278f2db1ebdca98e1744e6eab061f16e639` |
| `campaign-3-2step.json` | `ec1927ada069dbf255cd93e79039233ab37e57963def04231d1da4cff38f87c6` |
| `campaign-3-3step.json` | `0a4a658c50d0b07f63ca56db016ea0e089838526b705b0a0b781e4f8e5e78885` |

Outcome on `b3df807`: 120 required positions, 60 held, 0 violated, 0 missing, 60 inapplicable with
no reason. The saved campaigns keep that result; a corrected build records reasons in new runs only.
