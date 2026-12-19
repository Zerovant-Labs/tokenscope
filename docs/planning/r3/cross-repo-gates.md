# Composition and handoffs

[Milestone and batch matrix](milestones.md) · [Typed graph](dependencies.json) · [Contracts](architecture.md)

Every producer supplies its immutable tree, contract fixture version and receipt. The Scan owner aligns one Framework revision in its lock. Master adopts the exact tuple, separately verifies the Web bundle, then proves real inputs, controls, evidence, errors and limitations on all applicable consumers. Each pack closes independently. G09 uses all predecessor tuples and the independent I02 receipt. All actual revisions remain empty in the acceptance register until verified.

| Gate | Local tasks | Scan | Terminal | Web | Acceptance | Required demonstration |
| --- | --- | --- | --- | --- | --- | --- |
| G01 | F01, M01, I01, F02, F03, S01, M02, M03, W01, A1, D1 | A1 | M03 | W01 | D1 | Start two owned escrow jobs. Cancel one, reconnect and open the other result |
| G02 | F04, F05, F06, F07, S02, B2, C2, A2, D2 | A2 | B2 | C2 | D2 | Compare local transfer, rollback and incomparable runtime under recorded profiles |
| G03 | S03, F08, F09, F10, F11, F12, F13, S04, B3, C3, A3, D3 | A3 | B3 | C3 | D3 | Onboard source, binary and no-IDL fixtures and reproduce scoped findings |
| G04 | F14, F15, F16, F17, F18, B4, C4, A4, D4 | A4 | B4 | C4 | D4 | Interrupt and resume a controlled corpus run and reproduce the minimized regression |
| G05 | F19, F20, F21, F22, F23, S05, B5, C5, A5, D5 | A5 | B5 | C5 | D5 | Compare compatible, incompatible, indeterminate and out-of-scope token profiles |
| G06 | F24, F25, S06, B6, C6, A6, D6 | A6 | B6 | C6 | D6 | Select owned escrow through the registry and inspect model versus observation |
| G06.01 | P01, T01, A6.01, D6.01 | A6.01 | B6 | C6 | D6.01 | Settle 100 with fee 3. Credit 97 once. Refund only an unsettled balance, require authority and close solvent |
| G06.02 | P02, T02, A6.02, D6.02 | A6.02 | B6 | C6 | D6.02 | Start at 100 assets and 50 shares. Deposit 5 for 2 shares rounded down. Reconcile dust, redemption, caps and unavailable strategy funds |
| G06.03 | P03, T03, A6.03, D6.03 | A6.03 | B6 | C6 | D6.03 | Accrue 1 on debt 100. Reconcile debt 101 and reserve share, apply declared oracle threshold and write down bad debt once |
| G06.04 | P04, T04, A6.04, D6.04 | A6.04 | B6 | C6 | D6.04 | At reserves 1000/1000 with zero fee, input 100 returns 90 rounded down. Reconcile LP fees, range crossing and slippage rejection |
| G06.05 | P05, T05, A6.05, D6.05 | A6.05 | B6 | C6 | D6.05 | Fill 4 of 10 then cancel 6. Conserve intermediate balances across two hops and reject out-of-policy aggregate slippage |
| G06.06 | P06, T06, A6.06, D6.06 | A6.06 | B6 | C6 | D6.06 | Accept age 30 at a 30-slot bound, reject 31 and wrong feed. Use only declared fallback and preserve decimal conversion |
| G06.07 | P07, T07, A6.07, D6.07 | A6.07 | B6 | C6 | D6.07 | Reward 10 on stake 100 with 100 shares. Redeem 10 shares for 11 after activation and reject an early withdrawal |
| G06.08 | P08, T08, A6.08, D6.08 | A6.08 | B6 | C6 | D6.08 | Long 2 from 100 to 103 realizes 6 before funding and fees. Reconcile insurance and liquidation rounding against scoped price |
| G06.09 | P09, T09, A6.09, D6.09 | A6.09 | B6 | C6 | D6.09 | Mint 100 then redeem 40. Verify remaining 60 and reject restricted issuance. External reserve statement stays an assumption |
| G06.10 | P10, T10, A6.10, D6.10 | A6.10 | B6 | C6 | D6.10 | Mint, transfer once and burn. Check authorized metadata and collection. Accept a valid owned membership proof and reject a mismatched root |
| G06.11 | P11, T11, A6.11, D6.11 | A6.11 | B6 | C6 | D6.11 | Two of three distinct voters authorize execution only after delay. Reject duplicate vote and repeated treasury or upgrade action |
| G06.12 | P12, T12, A6.12, D6.12 | A6.12 | B6 | C6 | D6.12 | Accept one controlled message, reject duplicate completion and reconcile cancellation or recovery. Remote finality stays a fixture assumption |
| G07 | S07, S08, S09, F26, S10, M04, B7, C7, A7, D7 | A7 | B7 | C7 | D7 | Import static and dynamic evidence, review suggestions and export correlated results |
| G08 | S11, S12, F27, M05, W02, M06, B8, C8, A8, D8 | A8 | B8 | C8 | D8 | Observe an owned update, approve local regression, verify acknowledgment and history |
| G09 | I02, M07, M08 | A8 | M07 | W02 | M08 | Verify immutable supported-platform tuple and reconcile signed pilot disposition |

## Cross-repository edges

| Source | Consumer | Type | Required output |
| --- | --- | --- | --- |
| F01 | S01 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| F01 | M02 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| F01 | M03 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| M01 | W01 | FREEZE | Freeze OPS-1 job API |
| F01 | W01 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| S03 | F13 | PRODUCE | Decode supported declarations |
| F08 | S04 | FREEZE | Freeze PROPERTY-1 and presets |
| F24 | S06 | FREEZE | Freeze PACK-1 and common model API |
| M07 | I02 | VERIFY | Assemble immutable candidate |
| I02 | M08 | VERIFY | Independently qualify release tuple |
| F02 | A1 | ADOPT | Preserve fast execution and reversible sessions |
| F03 | A1 | ADOPT | Emit lifecycle and terminal evidence |
| A1 | D1 | ADOPT | Local operations · adopt Framework |
| I01 | D1 | FREEZE | Validate restricted receipts |
| W01 | D1 | ADOPT | Render live local dashboard |
| F01 | B2 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| F01 | C2 | FREEZE | Freeze EXEC-1 and PROGRESS-1 |
| F07 | A2 | ADOPT | Establish comparability matrix |
| A2 | D2 | ADOPT | Transactions and reference · adopt Framework |
| C2 | D2 | ADOPT | Transactions and reference · Web |
| F08 | B3 | FREEZE | Freeze PROPERTY-1 and presets |
| S01 | B3 | FREEZE | Freeze TARGET-1 and validate intake |
| F08 | C3 | FREEZE | Freeze PROPERTY-1 and presets |
| S01 | C3 | FREEZE | Freeze TARGET-1 and validate intake |
| F09 | A3 | ADOPT | Check account and authority contracts |
| F10 | A3 | ADOPT | Check arithmetic and accounting |
| F11 | A3 | ADOPT | Check composition and lifecycle |
| F12 | A3 | ADOPT | Exercise native and SDK workflows |
| F13 | A3 | ADOPT | Verify independent onboarding paths |
| A3 | D3 | ADOPT | Target assessment · adopt Framework |
| C3 | D3 | ADOPT | Target assessment · Web |
| F14 | B4 | FREEZE | Freeze CAMPAIGN-1 and generate bounded cases |
| F14 | C4 | FREEZE | Freeze CAMPAIGN-1 and generate bounded cases |
| F18 | A4 | ADOPT | Measure controlled campaign performance |
| A4 | D4 | ADOPT | Campaigns · adopt Framework |
| C4 | D4 | ADOPT | Campaigns · Web |
| F19 | B5 | FREEZE | Freeze TOKEN-1 and legacy lifecycle |
| F19 | C5 | FREEZE | Freeze TOKEN-1 and legacy lifecycle |
| F23 | A5 | ADOPT | Publish combination and migration evidence |
| A5 | D5 | ADOPT | Token compatibility · adopt Framework |
| C5 | D5 | ADOPT | Token compatibility · Web |
| F24 | B6 | FREEZE | Freeze PACK-1 and common model API |
| F24 | C6 | FREEZE | Freeze PACK-1 and common model API |
| F25 | A6 | ADOPT | Compose pack analytics and reports |
| A6 | D6 | ADOPT | Protocol packs · adopt Framework |
| C6 | D6 | ADOPT | Protocol packs · Web |
| S09 | B7 | FREEZE | Freeze INTEL-1 taxonomy |
| S09 | C7 | FREEZE | Freeze INTEL-1 taxonomy |
| F26 | A7 | ADOPT | Correlate evidence and transaction intent |
| A7 | D7 | ADOPT | Assessment intelligence · adopt Framework |
| C7 | D7 | ADOPT | Assessment intelligence · Web |
| S11 | B8 | FREEZE | Freeze MONITOR-2 and change history |
| S11 | C8 | FREEZE | Freeze MONITOR-2 and change history |
| F27 | A8 | ADOPT | Compare immutable program releases |
| A8 | D8 | ADOPT | Continuous assurance · adopt Framework |
| C8 | D8 | ADOPT | Continuous assurance · Web |
| W02 | D8 | ADOPT | Connect scoped project history |
| T01 | A6.01 | ADOPT | Payments and escrow integration |
| A6.01 | D6.01 | ADOPT | Payments and escrow · adopt Framework |
| T02 | A6.02 | ADOPT | Vaults and yield integration |
| A6.02 | D6.02 | ADOPT | Vaults and yield · adopt Framework |
| T03 | A6.03 | ADOPT | Lending integration |
| A6.03 | D6.03 | ADOPT | Lending · adopt Framework |
| T04 | A6.04 | ADOPT | DEX, AMM and CLMM integration |
| A6.04 | D6.04 | ADOPT | DEX, AMM and CLMM · adopt Framework |
| T05 | A6.05 | ADOPT | Routing and orderbooks integration |
| A6.05 | D6.05 | ADOPT | Routing and orderbooks · adopt Framework |
| T06 | A6.06 | ADOPT | Oracle integrations integration |
| A6.06 | D6.06 | ADOPT | Oracle integrations · adopt Framework |
| T07 | A6.07 | ADOPT | Staking and liquid staking integration |
| A6.07 | D6.07 | ADOPT | Staking and liquid staking · adopt Framework |
| T08 | A6.08 | ADOPT | Perpetuals and derivatives integration |
| A6.08 | D6.08 | ADOPT | Perpetuals and derivatives · adopt Framework |
| T09 | A6.09 | ADOPT | RWA and stablecoin issuance integration |
| A6.09 | D6.09 | ADOPT | RWA and stablecoin issuance · adopt Framework |
| T10 | A6.10 | ADOPT | NFTs and compressed assets integration |
| A6.10 | D6.10 | ADOPT | NFTs and compressed assets · adopt Framework |
| T11 | A6.11 | ADOPT | Governance and multisig integration |
| A6.11 | D6.11 | ADOPT | Governance and multisig · adopt Framework |
| T12 | A6.12 | ADOPT | Bridges and messaging integration |
| A6.12 | D6.12 | ADOPT | Bridges and messaging · adopt Framework |
