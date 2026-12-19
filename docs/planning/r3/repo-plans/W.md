# Web · 9 tasks

Local critical path · W01 → W02 (4 units). Estimated effort 24–46 worker-days excluding external waits.

First conditional queue · —. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.

Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.

## W-M01 · Local operations

Inputs F01, M01. Hand off to C2, C3, C4, C5, C6, C7, C8, D1, W02. Required gates G01. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [W01](../worker-packets/W-M01/W01.md) | Render live local dashboard | M01, F01 | browser | 4/3/2 | V2 | 5–9 |


## W-M02 · Transactions and reference

Inputs F01, W01. Hand off to D2. Required gates G02. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C2](../worker-packets/W-M02/C2.md) | Transactions and reference · Web | W01, F01 | browser | 7/4/3 | V2 | 2–4 |


## W-M03 · Target assessment

Inputs F08, S01, W01. Hand off to D3. Required gates G03. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C3](../worker-packets/W-M03/C3.md) | Target assessment · Web | W01, F08, S01 | browser | 11/7/5 | V2 | 2–4 |


## W-M04 · Campaigns

Inputs F14, W01. Hand off to D4. Required gates G04. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C4](../worker-packets/W-M04/C4.md) | Campaigns · Web | W01, F14 | browser | 54/36/22 | V2 | 2–4 |


## W-M05 · Token compatibility

Inputs F19, W01. Hand off to D5. Required gates G05. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C5](../worker-packets/W-M05/C5.md) | Token compatibility · Web | W01, F19 | browser | 61/42/27 | V2 | 2–4 |


## W-M06 · Protocol packs

Inputs F24, W01. Hand off to D6. Required gates G06. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C6](../worker-packets/W-M06/C6.md) | Protocol packs · Web | W01, F24 | browser | 17/12/6 | V2 | 2–4 |


## W-M07 · Assessment intelligence

Inputs S09, W01. Hand off to D7. Required gates G07. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [C7](../worker-packets/W-M07/C7.md) | Assessment intelligence · Web | W01, S09 | browser | 55/37/23 | V2 | 2–4 |


## W-M08 · Continuous assurance

Inputs S11, W01. Hand off to D8. Required gates G08. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [W02](../worker-packets/W-M08/W02.md) | Connect scoped project history | W01 | browser | 60/41/26 | V2 | 5–9 |
| [C8](../worker-packets/W-M08/C8.md) | Continuous assurance · Web | W01, S11 | browser | 62/43/28 | V2 | 2–4 |
