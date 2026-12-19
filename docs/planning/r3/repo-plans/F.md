# Framework · 51 tasks

Local critical path · F01 → F04 → F06 → F07 → F18 → F27 (15 units). Estimated effort 352–634 worker-days excluding external waits.

First conditional queue · F01. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.

Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.

## F-M01 · Local operations

Inputs —. Hand off to A1, B2, C2, F04, F05, F07, F08, F14, F15, F18, F19, F25, F26, M02, M03, S01, T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T12, W01. Required gates G01. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F01](../worker-packets/F-M01/F01.md) | Freeze EXEC-1 and PROGRESS-1 | — | — | 1/1/1 | V2 | 2–4 |
| [F02](../worker-packets/F-M01/F02.md) | Preserve fast execution and reversible sessions | F01 | — | 2/2/2 | V2 | 5–9 |
| [F03](../worker-packets/F-M01/F03.md) | Emit lifecycle and terminal evidence | F01 | — | 2/2/2 | V2 | 5–9 |


## F-M02 · Transactions and reference

Inputs F01, F02. Hand off to A2, F12, F18, F22, F23, F27. Required gates G02. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F04](../worker-packets/F-M02/F04.md) | Qualify LiteSVM 0.15.2 | F01 | lite | 7/5/2 | V3 | 10–18 |
| [F05](../worker-packets/F-M02/F05.md) | Qualify local Agave reference | F01 | validator | 8/6/2 | V3 | 10–18 |
| [F06](../worker-packets/F-M02/F06.md) | Record transaction effects | F04 | — | 8/6/3 | V2 | 10–18 |
| [F07](../worker-packets/F-M02/F07.md) | Establish comparability matrix | F02, F05, F06 | validator | 11/8/5 | V3 | 10–18 |


## F-M03 · Target assessment

Inputs F01, F06, S03. Hand off to A3, B3, C3, F17, F24, F26, S04. Required gates G03. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F08](../worker-packets/F-M03/F08.md) | Freeze PROPERTY-1 and presets | F01 | — | 9/6/3 | V2 | 5–9 |
| [F09](../worker-packets/F-M03/F09.md) | Check account and authority contracts | F08 | — | 17/10/4 | V2 | 5–9 |
| [F10](../worker-packets/F-M03/F10.md) | Check arithmetic and accounting | F08 | — | 18/12/5 | V2 | 5–9 |
| [F11](../worker-packets/F-M03/F11.md) | Check composition and lifecycle | F08 | — | 18/12/5 | V2 | 5–9 |
| [F12](../worker-packets/F-M03/F12.md) | Exercise native and SDK workflows | F08, F06 | — | 19/13/5 | V2 | 5–9 |
| [F13](../worker-packets/F-M03/F13.md) | Verify independent onboarding paths | F08, S03 | — | 19/13/5 | V2 | 5–9 |


## F-M04 · Campaigns

Inputs F01, F02, F03, F07, F08. Hand off to A4, B4, C4, F27, T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T12. Required gates G04. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F14](../worker-packets/F-M04/F14.md) | Freeze CAMPAIGN-1 and generate bounded cases | F01 | — | 9/5/3 | V2 | 5–9 |
| [F15](../worker-packets/F-M04/F15.md) | Connect measured feedback and corpus | F02, F14 | — | 12/8/4 | V2 | 10–18 |
| [F16](../worker-packets/F-M04/F16.md) | Persist worker and interruption state | F14 | — | 12/8/4 | V2 | 10–18 |
| [F17](../worker-packets/F-M04/F17.md) | Preserve finding identity through replay | F14, F08 | — | 10/7/4 | V2 | 5–9 |
| [F18](../worker-packets/F-M04/F18.md) | Measure controlled campaign performance | F15, F16, F17, F07, F03 | validator | 20/13/6 | V3 | 10–18 |


## F-M05 · Token compatibility

Inputs F02, F04, F07. Hand off to A5, B5, C5. Required gates G05. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F19](../worker-packets/F-M05/F19.md) | Freeze TOKEN-1 and legacy lifecycle | F02 | — | 13/9/3 | V2 | 5–9 |
| [F20](../worker-packets/F-M05/F20.md) | Reconcile token policy and display | F19 | — | 21/14/6 | V2 | 5–9 |
| [F21](../worker-packets/F-M05/F21.md) | Classify hook resolution layouts | F19 | — | 24/15/6 | V2 | 5–9 |
| [F22](../worker-packets/F-M05/F22.md) | Verify controlled confidential token profiles | F04, F19 | lite | 20/14/6 | V3 | 10–18 |
| [F23](../worker-packets/F-M05/F23.md) | Publish combination and migration evidence | F20, F21, F22, F07 | validator | 55/37/12 | V3 | 5–9 |


## F-M06 · Protocol packs

Inputs F02, F03, F08, F17. Hand off to A6, A6.01, A6.02, A6.03, A6.04, A6.05, A6.06, A6.07, A6.08, A6.09, A6.10, A6.11, A6.12, B6, C6, S06. Required gates G06, G06.01, G06.02, G06.03, G06.04, G06.05, G06.06, G06.07, G06.08, G06.09, G06.10, G06.11, G06.12. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F24](../worker-packets/F-M06/F24.md) | Freeze PACK-1 and common model API | F08 | — | 15/10/4 | V2 | 5–9 |
| [F25](../worker-packets/F-M06/F25.md) | Compose pack analytics and reports | F24, F03 | — | 16/11/5 | V2 | 5–9 |
| [P01](../worker-packets/F-M06/P01.md) | Payments and escrow model | F24 | — | 26/17/7 | V2 | 5–9 |
| [T01](../worker-packets/F-M06/T01.md) | Payments and escrow integration | P01, F17, F02 | — | 27/18/8 | V2 | 10–18 |
| [P02](../worker-packets/F-M06/P02.md) | Vaults and yield model | F24 | — | 26/18/7 | V2 | 5–9 |
| [T02](../worker-packets/F-M06/T02.md) | Vaults and yield integration | P02, F17, F02 | — | 27/19/8 | V2 | 10–18 |
| [P03](../worker-packets/F-M06/P03.md) | Lending model | F24 | — | 28/18/7 | V2 | 5–9 |
| [T03](../worker-packets/F-M06/T03.md) | Lending integration | P03, F17, F02 | — | 29/19/8 | V2 | 10–18 |
| [P04](../worker-packets/F-M06/P04.md) | DEX, AMM and CLMM model | F24 | — | 31/20/7 | V2 | 5–9 |
| [T04](../worker-packets/F-M06/T04.md) | DEX, AMM and CLMM integration | P04, F17, F02 | — | 32/21/8 | V2 | 10–18 |
| [P05](../worker-packets/F-M06/P05.md) | Routing and orderbooks model | F24 | — | 33/22/8 | V2 | 5–9 |
| [T05](../worker-packets/F-M06/T05.md) | Routing and orderbooks integration | P05, F17, F02 | — | 34/23/9 | V2 | 10–18 |
| [P06](../worker-packets/F-M06/P06.md) | Oracle integrations model | F24 | — | 35/23/8 | V2 | 5–9 |
| [T06](../worker-packets/F-M06/T06.md) | Oracle integrations integration | P06, F17, F02 | — | 36/24/9 | V2 | 10–18 |
| [P07](../worker-packets/F-M06/P07.md) | Staking and liquid staking model | F24 | — | 37/24/9 | V2 | 5–9 |
| [T07](../worker-packets/F-M06/T07.md) | Staking and liquid staking integration | P07, F17, F02 | — | 38/25/10 | V2 | 10–18 |
| [P08](../worker-packets/F-M06/P08.md) | Perpetuals and derivatives model | F24 | — | 39/26/9 | V2 | 5–9 |
| [T08](../worker-packets/F-M06/T08.md) | Perpetuals and derivatives integration | P08, F17, F02 | — | 40/27/10 | V2 | 10–18 |
| [P09](../worker-packets/F-M06/P09.md) | RWA and stablecoin issuance model | F24 | — | 41/27/9 | V2 | 5–9 |
| [T09](../worker-packets/F-M06/T09.md) | RWA and stablecoin issuance integration | P09, F17, F02 | — | 42/28/10 | V2 | 10–18 |
| [P10](../worker-packets/F-M06/P10.md) | NFTs and compressed assets model | F24 | — | 43/28/9 | V2 | 5–9 |
| [T10](../worker-packets/F-M06/T10.md) | NFTs and compressed assets integration | P10, F17, F02 | — | 44/29/10 | V2 | 10–18 |
| [P11](../worker-packets/F-M06/P11.md) | Governance and multisig model | F24 | — | 45/30/10 | V2 | 5–9 |
| [T11](../worker-packets/F-M06/T11.md) | Governance and multisig integration | P11, F17, F02 | — | 46/31/11 | V2 | 10–18 |
| [P12](../worker-packets/F-M06/P12.md) | Bridges and messaging model | F24 | — | 47/31/10 | V2 | 5–9 |
| [T12](../worker-packets/F-M06/T12.md) | Bridges and messaging integration | P12, F17, F02 | — | 48/32/11 | V2 | 10–18 |


## F-M07 · Assessment intelligence

Inputs F03, F08. Hand off to A7. Required gates G07. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F26](../worker-packets/F-M07/F26.md) | Correlate evidence and transaction intent | F03, F08 | — | 25/16/6 | V2 | 5–9 |


## F-M08 · Continuous assurance

Inputs F07, F17, F18. Hand off to A8. Required gates G08. Adopted revisions pending.

| Packet | Output | Predecessors | Locks | 2/3/8 worker batches | Test | Days |
| --- | --- | --- | --- | --- | --- | --- |
| [F27](../worker-packets/F-M08/F27.md) | Compare immutable program releases | F07, F17, F18 | validator | 56/38/13 | V3 | 5–9 |
