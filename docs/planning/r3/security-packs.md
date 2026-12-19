# Independent protocol packs

F24 owns PACK-1. F25 composes the reports. S06 owns discovery. B6/C6 render the registry, including applicable dependencies, versions and missing evidence. Deliver registry behavior with an owned escrow reference at G06. No pack waits for another pack's implementation.

```rust
pub trait SecurityPack {
    fn descriptor(&self) -> PackDescriptor;
    fn properties(&self) -> Vec<PropertyDescriptor>;
    fn validate(&self, target: &TargetSpec) -> Result<PackPlan, PackError>;
    fn reference_model(&self) -> Box<dyn ReferenceModel>;
    fn fixtures(&self) -> Vec<FixtureManifest>;
}
pub trait ReferenceModel {
    fn initialize(&self, fixture: &FixtureManifest) -> Result<ModelState, ModelError>;
    fn transition(&self, state: &ModelState, action: &Action) -> Result<ModelState, ModelError>;
    fn compare(&self, expected: &ModelState, actual: &ObservedState) -> Vec<PropertyResult>;
}
```

Descriptor contains stable ID, semver, schema digest, supported encodings, roles, instruction and account declarations, dependency versions, required capabilities, model identity, property descriptors, fixture references and scope limits. Reject duplicate IDs or missing dependencies. Use checked integer ledgers and exact rational intermediate values. Declare asset scale, rounding point and direction and post remainders explicitly. The independent model must never call the implementation under test.

## Selected owned reference versions

These are planned fixture tags. At Pnn bind source and model manifests, at Tnn bind independently built artifact and executable digests and runtime profile. No external source or customer relationship is assumed. The named oracle is a minimum reproducible case alongside every facet in the packet.

| Pack | Owned fixture | Model | Required observation | Gate |
|---|---|---|---|---|
| 01 · Payments and escrow | payments-1.0.0 | Transfer principal, fee and custody by obligation ID | Settle 100 with fee 3. Credit 97 once. Refund only an unsettled balance, require authority and close solvent | G06.01 |
| 02 · Vaults and yield | vault-1.0.0 | Exact asset/share ratio and strategy liquidity | Start at 100 assets and 50 shares. Deposit 5 for 2 shares rounded down. Reconcile dust, redemption, caps and unavailable strategy funds | G06.02 |
| 03 · Lending | lending-1.0.0 | Scaled collateral, interest, reserves and debt shares | Accrue 1 on debt 100. Reconcile debt 101 and reserve share, apply declared oracle threshold and write down bad debt once | G06.03 |
| 04 · DEX, AMM and CLMM | amm-1.0.0 | Constant product and piecewise tick liquidity | At reserves 1000/1000 with zero fee, input 100 returns 90 rounded down. Reconcile LP fees, range crossing and slippage rejection | G06.04 |
| 05 · Routing and orderbooks | routing-1.0.0 | Order quantities and per-hop net settlement | Fill 4 of 10 then cancel 6. Conserve intermediate balances across two hops and reject out-of-policy aggregate slippage | G06.05 |
| 06 · Oracle integrations | oracle-1.0.0 | Typed feed, scale and confidence policy | Accept age 30 at a 30-slot bound, reject 31 and wrong feed. Use only declared fallback and preserve decimal conversion | G06.06 |
| 07 · Staking and liquid staking | staking-1.0.0 | Epoch-indexed delegated stake and exchange rate | Reward 10 on stake 100 with 100 shares. Redeem 10 shares for 11 after activation and reject an early withdrawal | G06.07 |
| 08 · Perpetuals and derivatives | perps-1.0.0 | Signed position, margin and reserve ledger | Long 2 from 100 to 103 realizes 6 before funding and fees. Reconcile insurance and liquidation rounding against scoped price | G06.08 |
| 09 · RWA and stablecoin issuance | issuance-1.0.0 | Authorized supply, redemption and settlement ledger | Mint 100 then redeem 40. Verify remaining 60 and reject restricted issuance. External reserve statement stays an assumption | G06.09 |
| 10 · NFTs and compressed assets | assets-1.0.0 | Single-owner lifecycle with asset and collection bindings | Mint, transfer once and burn. Check authorized metadata and collection. Accept a valid owned membership proof and reject a mismatched root | G06.10 |
| 11 · Governance and multisig | governance-1.0.0 | Unique votes, quorum and delayed execution | Two of three distinct voters authorize execution only after delay. Reject duplicate vote and repeated treasury or upgrade action | G06.11 |
| 12 · Bridges and messaging | bridge-1.0.0 | Solana-side message ID and local custody ledger | Accept one controlled message, reject duplicate completion and reconcile cancellation or recovery. Remote finality stays a fixture assumption | G06.12 |

For every nn, Pnn owns versioned spec, declared accounts, instruction encodings, setup, dependency fixtures, assumptions and each property family. Tnn owns separate representative implementation, defect/correction pair, valid stateful sequence, boundary case, unavailable dependency, reproducible replay and minimized corpus. Record applicability, retained limitations, live scenario counts, model deltas and terminal evidence. A6.nn adopts the verified Framework revision in Scan, checks discovery and omissions. D6.nn adopts that Scan tuple in Master and verifies actual CLI, TUI, Web, report and progress against the tested pack. Require positive and negative integration evidence and a guide with one tested invocation. No model-only acceptance.

Reference candidates in [research](research-references.md) inform vocabulary only. External integrations require separate version, license and target authorization, even when source is publicly visible. A pending external onboarding request never substitutes for the mandatory owned integration.
