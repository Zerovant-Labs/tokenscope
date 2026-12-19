# Scan · 32 tasks

Local critical path · S01 → S02 → S04 → S06 → A6 → A6.01 (10 units). Estimated effort 100–188 worker-days excluding external waits.

First conditional queue · —. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.

Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.

## S-M01 · Local operations

Inputs F01, F02, F03. Hand off to A2, A3, A4, A5, A6, A7, A8, B3, C3, D1, S02, S03, S07, S09, S10. Required gates G01. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S01](../worker-packets/S-M01/S01.md) | Freeze TARGET-1 and validate intake | F01 | — | 3/3/2 | V2 | 5–9 |
| [A1](../worker-packets/S-M01/A1.md) | Local operations · adopt Framework | F02, F03, S01 | scan | 5/4/3 | V3 | 2–4 |


## S-M02 · Transactions and reference

Inputs A1, F07, S01. Hand off to D2, S04, S08, S11. Required gates G02. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S02](../worker-packets/S-M02/S02.md) | Capture bounded account snapshots | S01 | — | 13/9/3 | V2 | 5–9 |
| [A2](../worker-packets/S-M02/A2.md) | Transactions and reference · adopt Framework | F07, S02, A1 | scan | 14/10/6 | V3 | 2–4 |


## S-M03 · Target assessment

Inputs A1, F08, F09, F10, F11, F12, F13, S01, S02. Hand off to D3, F13, S05, S06. Required gates G03. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S03](../worker-packets/S-M03/S03.md) | Decode supported declarations | S01 | — | 14/9/4 | V2 | 5–9 |
| [S04](../worker-packets/S-M03/S04.md) | Plan eligible assessments | S02, S03, F08 | — | 21/14/6 | V2 | 5–9 |
| [A3](../worker-packets/S-M03/A3.md) | Target assessment · adopt Framework | F09, F10, F11, F12, F13, S03, S04, A1 | scan | 22/15/7 | V3 | 2–4 |


## S-M04 · Campaigns

Inputs A1, F18. Hand off to D4. Required gates G04. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [A4](../worker-packets/S-M04/A4.md) | Campaigns · adopt Framework | F18, A1 | scan | 52/35/21 | V3 | 2–4 |


## S-M05 · Token compatibility

Inputs A1, F23, S04. Hand off to D5. Required gates G05. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S05](../worker-packets/S-M05/S05.md) | Assess declared token compatibility | S04 | — | 57/38/12 | V2 | 5–9 |
| [A5](../worker-packets/S-M05/A5.md) | Token compatibility · adopt Framework | F23, S05, A1 | scan | 59/39/23 | V3 | 2–4 |


## S-M06 · Protocol packs

Inputs A1, F24, F25, S04, T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T12. Hand off to D6, D6.01, D6.02, D6.03, D6.04, D6.05, D6.06, D6.07, D6.08, D6.09, D6.10, D6.11, D6.12. Required gates G06, G06.01, G06.02, G06.03, G06.04, G06.05, G06.06, G06.07, G06.08, G06.09, G06.10, G06.11, G06.12. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S06](../worker-packets/S-M06/S06.md) | Discover versioned security packs | F24, S04 | — | 22/15/7 | V2 | 5–9 |
| [A6](../worker-packets/S-M06/A6.md) | Protocol packs · adopt Framework | F25, S06, A1 | scan | 23/16/8 | V3 | 2–4 |
| [A6.01](../worker-packets/S-M06/A6.01.md) | Payments and escrow · adopt Framework | A6, T01 | scan | 28/19/9 | V3 | 2–4 |
| [A6.02](../worker-packets/S-M06/A6.02.md) | Vaults and yield · adopt Framework | A6, T02 | scan | 29/20/10 | V3 | 2–4 |
| [A6.03](../worker-packets/S-M06/A6.03.md) | Lending · adopt Framework | A6, T03 | scan | 30/21/11 | V3 | 2–4 |
| [A6.04](../worker-packets/S-M06/A6.04.md) | DEX, AMM and CLMM · adopt Framework | A6, T04 | scan | 33/22/12 | V3 | 2–4 |
| [A6.05](../worker-packets/S-M06/A6.05.md) | Routing and orderbooks · adopt Framework | A6, T05 | scan | 35/24/13 | V3 | 2–4 |
| [A6.06](../worker-packets/S-M06/A6.06.md) | Oracle integrations · adopt Framework | A6, T06 | scan | 37/25/14 | V3 | 2–4 |
| [A6.07](../worker-packets/S-M06/A6.07.md) | Staking and liquid staking · adopt Framework | A6, T07 | scan | 39/26/15 | V3 | 2–4 |
| [A6.08](../worker-packets/S-M06/A6.08.md) | Perpetuals and derivatives · adopt Framework | A6, T08 | scan | 41/28/16 | V3 | 2–4 |
| [A6.09](../worker-packets/S-M06/A6.09.md) | RWA and stablecoin issuance · adopt Framework | A6, T09 | scan | 43/29/17 | V3 | 2–4 |
| [A6.10](../worker-packets/S-M06/A6.10.md) | NFTs and compressed assets · adopt Framework | A6, T10 | scan | 45/30/18 | V3 | 2–4 |
| [A6.11](../worker-packets/S-M06/A6.11.md) | Governance and multisig · adopt Framework | A6, T11 | scan | 47/32/19 | V3 | 2–4 |
| [A6.12](../worker-packets/S-M06/A6.12.md) | Bridges and messaging · adopt Framework | A6, T12 | scan | 49/33/20 | V3 | 2–4 |


## S-M07 · Assessment intelligence

Inputs A1, F26, S01, S02. Hand off to B7, C7, D7. Required gates G07. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S07](../worker-packets/S-M07/S07.md) | Evaluate bounded static evidence | S01 | — | 49/32/11 | V2 | 5–9 |
| [S08](../worker-packets/S-M07/S08.md) | Record deployment and package provenance | S02 | — | 50/33/11 | V2 | 5–9 |
| [S09](../worker-packets/S-M07/S09.md) | Freeze INTEL-1 taxonomy | S01 | — | 51/34/11 | V2 | 5–9 |
| [S10](../worker-packets/S-M07/S10.md) | Validate proof and incident artifacts | S01 | — | 51/34/11 | V2 | 5–9 |
| [A7](../worker-packets/S-M07/A7.md) | Assessment intelligence · adopt Framework | F26, S07, S08, S09, S10, A1 | scan | 53/36/22 | V3 | 2–4 |


## S-M08 · Continuous assurance

Inputs A1, F27, S02. Hand off to B8, C8, D8. Required gates G08. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [S11](../worker-packets/S-M08/S11.md) | Freeze MONITOR-2 and change history | S02 | — | 52/35/12 | V2 | 5–9 |
| [S12](../worker-packets/S-M08/S12.md) | Deliver approved change proposals | S11 | — | 57/38/13 | V2 | 5–9 |
| [A8](../worker-packets/S-M08/A8.md) | Continuous assurance · adopt Framework | F27, S12, A1 | scan | 60/40/24 | V3 | 2–4 |
