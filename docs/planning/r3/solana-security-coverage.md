# Application security and compatibility

One evidence row per (target digest, adapter/version, runtime profile, property/version, fixture digest, observation source). Bind the original signed assessment scope. Restrict experiments to owned local controls. Public discovery is bounded read-only metadata collection. No arbitrary-program, consensus, exhaustive coverage or audit-equivalence claims.

## Intake and properties

```rust
pub trait TargetAdapter {
    fn validate(&self, target: &TargetSpec) -> Result<ValidatedTarget, TargetError>;
    fn provision(&self, target: &ValidatedTarget) -> Result<FixtureManifest, SetupError>;
    fn decode(&self, observation: &ExecutionObservation) -> Result<ObservedState, DecodeError>;
}
pub trait SecurityProperty {
    fn descriptor(&self) -> PropertyDescriptor;
    fn applicability(&self, context: &AssessmentContext) -> Applicability;
    fn evaluate(&self, observation: &ExecutionObservation, context: &AssessmentContext) -> PropertyResult;
}
```

Scan owns TARGET-1 intake, translates to model types and exports normalized fixture vectors. The Framework adapter accepts only the normalized shared representation. Source reference, compiled ELF digest, base58 program ID, declared instruction schema, account dependencies, transaction fixtures, expected effects, signing intent and setup must agree. Use Anchor legacy 0.29-style declarations and explicit discriminator IDLs from 0.30 onward including the pinned 1.2.2 demo. Bound discriminator size, preserve explicit length and reject ambiguous encodings. Support Codama root/program/instruction/account nodes with fixed primitive, byte-array and struct encodings. Require explicit manual mappings for unsupported nodes, native Rust and Pinocchio-style interfaces. Never guess an absent signature or layout.

Scope read-only RPC to permitted endpoints and account, slot and metadata queries. Bound account batches to 100, maximum 4 batches, two retries, 10 s per request, no redirects. Record loader identity, program-data relationship, authority, executable status, dependencies, commitment, observation time and slot for each record. Mark different contexts mixed, missing entries incomplete and expired snapshots stale. Use a 15-minute default observation age unless scope imposes a shorter window. Avoid historical reconstruction claims. Separate inferred dependency from observed CPI. No transaction submission.

Properties declare required inputs, evidence fields, units, severity rationale and confidence. Only Applicable yields held or violated. Preserve NotApplicable(reason), MissingEvidence(reason), Unsupported(reason) and SetupError(reason). Expected rejection is explicit. Missing observations never count as successful comparisons. Keep severe impact separate from evidence confidence. Untrusted presets use typed constants, field paths, checked arithmetic, comparison and finite Boolean combinations only. Cap 128 nodes, depth 16, no loops, I/O or executable expressions. Report path and type diagnostics. Reviewed advanced adapters run only as explicitly installed isolated workers.

| Tasks | Obligations and controls |
|---|---|
| F09 | Signer, writable, executable, owner, PDA seeds/program, discriminator, alias policy, initialization, closure and realloc. Test declared delegation, authority rotation, custody, withdrawal, upgrade and multisig approval histories |
| F10 | Exact units, numeric bounds, under/overflow, denominator zero, rounding direction, fees, issuance, shares, conservation, liabilities and solvency. Preserve exactly-dividing control limitation |
| F11 | CPI dependencies, observed privilege boundaries, reload/settlement and state consistency. Exercise authorized ordering, duplicate, expire, cancel, recovery, multi-instruction atomicity and partial observability |
| F12 | Local System, stake, loader-v3/v4 as qualified, nonce, compute budget, memo and ATA controls. Compare wallet construction and decode, account order, payer/sponsor, lookup and signing intent without real wallet custody |
| F13, S04 | Source, binary-only and no-IDL controls independently. Each property has positive, controlled defective, corrected, expected failure, missing evidence and replay. Preserve omitted-property reasons and eligibility |

## Token profiles

Source [Framework inventory at the adopted revision](https://github.com/Zerovant-Labs/tokenscope-framework/blob/5804a996375b5ede850378764d79499537868176/docs/supported-extensions.md). Preserve legacy SPL Token and ATA interface 2.0.0, Token-2022 interface 3.1.2 and Mollusk program bundle 0.16.2, Token-2022 ELF b2a7ce1ea6dfbcbc5ccb0e7f48f7c61dced1a86582d1c7d2e059ac54ed612da4. Record sentinel 0 as reserved padding. Re-extract ExtensionType, required account extensions and combination checks for each additional pinned profile before comparing.

| IDs and names | B0 | Required evidence |
|---|---|---|
| 1 TransferFeeConfig, 2 TransferFeeAmount | scoped | epoch change, withheld balances, net deposit, withdrawal, swap and settlement |
| 3 MintCloseAuthority | scoped | supply precondition, authority, close and lamport reconciliation |
| 4 ConfidentialTransferMint, 5 ConfidentialTransferAccount | unsupported harness | controlled proof-enabled configuration and state transitions |
| 6 DefaultAccountState, 7 ImmutableOwner, 8 MemoTransfer, 9 NonTransferable | scoped | initialization, thaw, owner restriction, memo ordering and rejection |
| 10 InterestBearingConfig, 25 ScaledUiAmount | scoped | clock, display rate, units, raw invariance and explicit incompatible pair |
| 11 CpiGuard, 12 PermanentDelegate, 13 NonTransferableAccount | scoped | direct versus CPI, custody policy, delegated burn and derived account |
| 14 TransferHook, 15 TransferHookAccount | fixture subset | validation account resolution, CPI, account layout, rollback |
| 16 ConfidentialTransferFeeConfig, 17 ConfidentialTransferFeeAmount | unsupported harness | controlled proof-aware fee transitions, unverifiable amount stays unknown |
| 18 MetadataPointer, 19 TokenMetadata, 20 GroupPointer, 21 TokenGroup, 22 GroupMemberPointer, 23 TokenGroupMember | scoped | association, record size, membership, authority and closure |
| 24 ConfidentialMintBurn | unsupported harness | supported controlled mint/burn and rejected unavailable profile |
| 26 Pausable, 27 PausableAccount | scoped | pause, resume, mint, burn, transfer and account lifecycle |
| 28 PermissionedBurn | unsupported harness | verify authority and program-version support, record exact disposition |

F19 validates legacy and ATA creation, mint, transfer, approve, revoke, delegate, authority, close and reallocation. F20–22 expand policy, display, hook and confidential behavior. F21 enumerates all nine existing hook layout cases, fixed account keys, local and external PDA resolution, index/data references, signer/writable flags and malformed dependencies. Require observed evidence per supported layout. Report unsupported forms separately.

F22 uses official libraries, owned test keys, version-qualified proof support and a separate unavailable profile. Test valid transitions, rejected proof evidence and privacy of saved state. A disabled-only route cannot close F22. Keep every key out of artifacts.

F23 preserves X26’s 66 pairs among 12 builder-backed mint extensions (65 accepted, interest plus scaled UI rejected). Cover all singles and applicable unordered pairs per profile with required derived accounts. Include fee/hook/guard, pause/delegate/default and confidential fee prerequisites. Record prohibited configurations from pinned source including missing transfer fee or confidential mint dependencies, missing confidential fee configuration when both are present, confidential mint-burn without confidential mint, and nontransferable confidential mint without mint-burn. Verify expected rejection separately from unsupported setup. Never claim exhaustive higher-order coverage.

S05 derives compatible only on fully evidenced declared scope, incompatible on confirmed contradiction, indeterminate on missing evidence and out-of-scope outside declaration. Compare legacy and migrated versions under payments, escrow, lending, AMM/DEX, vault and wallet assumptions. Invalidate on binary, dependency, runtime, authority, policy or profile changes. B5 adds `tokenscope compatibility` with JSON and text plus TUI. C5 presents identical evidence and limitations.
