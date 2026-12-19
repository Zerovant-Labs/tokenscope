# First conditional dispatch

No implementation is authorized by this bundle. Require X01 and X02, recorded handoffs and clean isolated worktrees on closing main. No current-roadmap branch is available for reuse. If a handoff is missing, leave that slot blocked and use another independent ready root.

| Wave | Worker 1 | Worker 2 | Worker 3 |
| --- | --- | --- | --- |
| 1 | [F01](worker-packets/F-M01/F01.md) | [M01](worker-packets/M-M01/M01.md) | [I01](worker-packets/I-M01/I01.md) |
| 2 | [F02](worker-packets/F-M01/F02.md) | [F03](worker-packets/F-M01/F03.md) | [M02](worker-packets/M-M01/M02.md) |
| 3 | [S01](worker-packets/S-M01/S01.md) | [M03](worker-packets/M-M01/M03.md) | [W01](worker-packets/W-M01/W01.md) |
| 4 | [A1](worker-packets/S-M01/A1.md) | [B2](worker-packets/M-M02/B2.md) | [C2](worker-packets/W-M02/C2.md) |
| 5 | [D1](worker-packets/M-M01/D1.md) | [F04](worker-packets/F-M02/F04.md) | [F14](worker-packets/F-M04/F14.md) |

## F01 · model lead F01

Use `r3/framework/F01` in `../tokenscope-r3-framework-F01`. Bind old runtime keys to a distinct v2 envelope. Publish canonical request, observation, capability and progress fixtures with field-level compatibility rules. Escrow v1 retains unknown fields as unknown. Reject a mismatched capability digest, unsupported major and invalid state transition. Deliver EXEC-1, PROGRESS-1 plus `r3-evidence/F/F01/<tree>/receipt.json`. Release F02, F03, S01, M02, M03, W01, F04, F05, F08, F14, B2, C2 only on approved freeze.

## M01 · cli lead M01

Use `r3/master/M01` in `../tokenscope-r3-master-M01`. Specify authenticated snapshots, event resume and control routes. Freeze valid and invalid transport fixtures independent of engine internals. Reject invalid origin and transition, stale cursor and foreign job. Legacy API contract remains readable. Deliver OPS-1 plus `r3-evidence/M/M01/<tree>/receipt.json`. Release M02, M03, W01 only on approved freeze.

## I01 · private lead I01

Use `r3/integration/I01` in `../tokenscope-r3-integration-I01`. Freeze immutable receipt schema, input digest selection and sanitized verification handoff within private verification. Reject mismatched tree, pin, fixture, omitted check and secret-bearing export. Preserve separate reviewer identity. Deliver RECEIPT-1 plus `r3-evidence/I/I01/<tree>/receipt.json`. Release I02, D1 only on approved freeze.
