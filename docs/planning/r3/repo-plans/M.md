# Master · 35 tasks

Local critical path · M01 → M02 → D1 → D2 → D3 → D6 → D6.01 → M07 → M08 (17 units). Estimated effort 130–242 worker-days excluding external waits.

First conditional queue · M01. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.

Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.

## M-M01 · Local operations

Inputs A1, F01, I01, W01. Hand off to B2, B3, B4, B5, B6, B7, B8, D2, D7, M04, M05, M06, W01. Required gates G01. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [M01](../worker-packets/M-M01/M01.md) | Freeze OPS-1 job API | — | — | 1/1/1 | V2 | 2–4 |
| [M02](../worker-packets/M-M01/M02.md) | Run durable local operations | F01, M01 | — | 3/2/2 | V2 | 10–18 |
| [M03](../worker-packets/M-M01/M03.md) | Expose live terminal operations | M01, F01 | tty | 4/3/2 | V2 | 5–9 |
| [D1](../worker-packets/M-M01/D1.md) | Local operations · compose and qualify | A1, I01, M02, M03, W01 | browser, validator, master | 6/5/4 | V3 | 5–9 |


## M-M02 · Transactions and reference

Inputs A2, C2, D1, F01, M03. Hand off to D3, D4, D5. Required gates G02. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [B2](../worker-packets/M-M02/B2.md) | Transactions and reference · CLI and TUI | M03, F01 | tty | 6/4/3 | V2 | 2–4 |
| [D2](../worker-packets/M-M02/D2.md) | Transactions and reference · compose and qualify | A2, D1, B2, C2 | browser, validator, master | 15/11/7 | V3 | 5–9 |


## M-M03 · Target assessment

Inputs A3, C3, D2, F08, M03, S01. Hand off to D5, D6, D8. Required gates G03. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [B3](../worker-packets/M-M03/B3.md) | Target assessment · CLI and TUI | M03, F08, S01 | tty | 10/7/4 | V2 | 2–4 |
| [D3](../worker-packets/M-M03/D3.md) | Target assessment · compose and qualify | A3, D2, B3, C3 | browser, validator, master | 23/16/8 | V3 | 5–9 |


## M-M04 · Campaigns

Inputs A4, C4, D2, F14, M03. Hand off to D8, M07. Required gates G04. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [B4](../worker-packets/M-M04/B4.md) | Campaigns · CLI and TUI | M03, F14 | tty | 53/35/12 | V2 | 2–4 |
| [D4](../worker-packets/M-M04/D4.md) | Campaigns · compose and qualify | A4, D2, B4, C4 | browser, validator, master | 58/39/24 | V3 | 5–9 |


## M-M05 · Token compatibility

Inputs A5, C5, D2, D3, F19, M03. Hand off to M07. Required gates G05. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [B5](../worker-packets/M-M05/B5.md) | Token compatibility · CLI and TUI | M03, F19 | tty | 61/40/14 | V2 | 2–4 |
| [D5](../worker-packets/M-M05/D5.md) | Token compatibility · compose and qualify | A5, D2, B5, C5, D3 | browser, validator, master | 63/44/29 | V3 | 5–9 |


## M-M06 · Protocol packs

Inputs A6, A6.01, A6.02, A6.03, A6.04, A6.05, A6.06, A6.07, A6.08, A6.09, A6.10, A6.11, A6.12, C6, D3, F24, M03. Hand off to M07. Required gates G06, G06.01, G06.02, G06.03, G06.04, G06.05, G06.06, G06.07, G06.08, G06.09, G06.10, G06.11, G06.12. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [B6](../worker-packets/M-M06/B6.md) | Protocol packs · CLI and TUI | M03, F24 | tty | 16/11/5 | V2 | 2–4 |
| [D6](../worker-packets/M-M06/D6.md) | Protocol packs · compose and qualify | A6, D3, B6, C6 | browser, validator, master | 24/17/9 | V3 | 5–9 |
| [D6.01](../worker-packets/M-M06/D6.01.md) | Payments and escrow · compose and qualify | A6.01, D6 | browser, master | 30/20/10 | V3 | 2–4 |
| [D6.02](../worker-packets/M-M06/D6.02.md) | Vaults and yield · compose and qualify | A6.02, D6 | browser, master | 31/21/11 | V3 | 2–4 |
| [D6.03](../worker-packets/M-M06/D6.03.md) | Lending · compose and qualify | A6.03, D6 | browser, master | 32/22/12 | V3 | 2–4 |
| [D6.04](../worker-packets/M-M06/D6.04.md) | DEX, AMM and CLMM · compose and qualify | A6.04, D6 | browser, master | 34/23/13 | V3 | 2–4 |
| [D6.05](../worker-packets/M-M06/D6.05.md) | Routing and orderbooks · compose and qualify | A6.05, D6 | browser, master | 36/25/14 | V3 | 2–4 |
| [D6.06](../worker-packets/M-M06/D6.06.md) | Oracle integrations · compose and qualify | A6.06, D6 | browser, master | 38/26/15 | V3 | 2–4 |
| [D6.07](../worker-packets/M-M06/D6.07.md) | Staking and liquid staking · compose and qualify | A6.07, D6 | browser, master | 40/27/16 | V3 | 2–4 |
| [D6.08](../worker-packets/M-M06/D6.08.md) | Perpetuals and derivatives · compose and qualify | A6.08, D6 | browser, master | 42/29/17 | V3 | 2–4 |
| [D6.09](../worker-packets/M-M06/D6.09.md) | RWA and stablecoin issuance · compose and qualify | A6.09, D6 | browser, master | 44/30/18 | V3 | 2–4 |
| [D6.10](../worker-packets/M-M06/D6.10.md) | NFTs and compressed assets · compose and qualify | A6.10, D6 | browser, master | 46/31/19 | V3 | 2–4 |
| [D6.11](../worker-packets/M-M06/D6.11.md) | Governance and multisig · compose and qualify | A6.11, D6 | browser, master | 48/33/20 | V3 | 2–4 |
| [D6.12](../worker-packets/M-M06/D6.12.md) | Bridges and messaging · compose and qualify | A6.12, D6 | browser, master | 50/34/21 | V3 | 2–4 |


## M-M07 · Assessment intelligence

Inputs A7, C7, D1, M02, M03, S09. Hand off to D8, M07. Required gates G07. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [M04](../worker-packets/M-M07/M04.md) | Integrate local reviewed assistance | M02 | — | 25/17/7 | V2 | 10–18 |
| [B7](../worker-packets/M-M07/B7.md) | Assessment intelligence · CLI and TUI | M03, S09 | tty | 54/36/13 | V2 | 2–4 |
| [D7](../worker-packets/M-M07/D7.md) | Assessment intelligence · compose and qualify | A7, D1, B7, C7, M04 | browser, validator, master | 59/40/25 | V3 | 5–9 |


## M-M08 · Continuous assurance

Inputs A8, C8, D3, D4, D7, M02, M03, S11, W02. Hand off to M07. Required gates G08. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [M05](../worker-packets/M-M08/M05.md) | Enforce workspace and scheduling policy | M02 | — | 56/37/12 | V2 | 10–18 |
| [M06](../worker-packets/M-M08/M06.md) | Ship local pipeline profiles | M02 | — | 58/39/12 | V2 | 5–9 |
| [B8](../worker-packets/M-M08/B8.md) | Continuous assurance · CLI and TUI | M03, S11 | tty | 62/41/15 | V2 | 2–4 |
| [D8](../worker-packets/M-M08/D8.md) | Continuous assurance · compose and qualify | A8, D3, B8, C8, M05, M06, W02, D4, D7 | browser, validator, master | 64/45/30 | V3 | 5–9 |


## M-M09 · Candidate qualification

Inputs D4, D5, D6, D6.01, D6.02, D6.03, D6.04, D6.05, D6.06, D6.07, D6.08, D6.09, D6.10, D6.11, D6.12, D7, D8, I02. Hand off to I02. Required gates G09. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [M07](../worker-packets/M-M09/M07.md) | Assemble immutable candidate | D4, D5, D6, D7, D8, D6.01, D6.02, D6.03, D6.04, D6.05, D6.06, D6.07, D6.08, D6.09, D6.10, D6.11, D6.12 | browser, validator, master | 65/46/31 | V4 | 5–9 |
| [M08](../worker-packets/M-M09/M08.md) | Record independent closure decision | I02, M07 | — | 67/48/33 | V4 | 5–9 |
