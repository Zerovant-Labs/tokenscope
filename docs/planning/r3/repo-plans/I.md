# Private integration · 2 tasks

Local critical path · I01 → I02 (4 units). Estimated effort 12–22 worker-days excluding external waits.

First conditional queue · I01. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.

Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.

## I-M01 · Local operations

Inputs —. Hand off to D1, I02. Required gates G01. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [I01](../worker-packets/I-M01/I01.md) | Validate restricted receipts | — | private | 5/1/1 | V2 | 2–4 |


## I-M09 · Candidate qualification

Inputs I01, M07. Hand off to M08. Required gates G09. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [I02](../worker-packets/I-M09/I02.md) | Independently qualify release tuple | I01, M07 | private, browser, validator | 66/47/32 | V4 | 10–18 |
