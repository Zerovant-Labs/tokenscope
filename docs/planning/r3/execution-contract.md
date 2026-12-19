# Runtime and campaign contract

## Framework interfaces

Proposed public signatures live in tokenscope-model with implementations in the existing executor and core. Domain errors carry a stable code, stage and safe reason. SessionId is a process-local u64, SnapshotRef identifies runtime, fixture, digest and consistency scope.

```rust
pub trait ExecutionBackend {
    fn identity(&self) -> &RuntimeIdentityV2;
    fn capabilities(&self) -> BackendCapabilities;
    fn prepare(&mut self, fixture: &FixtureManifest, limits: &ExecutionLimits) -> Result<SessionId, SetupError>;
    fn snapshot(&mut self, session: SessionId) -> Result<SnapshotRef, SetupError>;
    fn restore(&mut self, session: SessionId, snapshot: &SnapshotRef) -> Result<(), SetupError>;
    fn execute(&mut self, session: SessionId, request: &ExecutionRequest,
               control: &dyn ExecutionControl, progress: &dyn ProgressSink)
               -> Result<ExecutionObservation, BackendError>;
    fn close(&mut self, session: SessionId);
}
pub trait ExecutionControl: Send + Sync {
    fn cancellation_requested(&self) -> bool;
    fn remaining_ms(&self) -> u64;
}
pub trait ProgressSink: Send + Sync {
    fn emit(&self, event: ProgressUpdate);
}
pub trait CampaignScheduler {
    fn next_batch(&mut self, limit: usize) -> Vec<CaseRef>;
    fn record(&mut self, result: &CaseResult);
    fn checkpoint(&self) -> Result<Checkpoint, CampaignError>;
    fn restore(&mut self, checkpoint: Checkpoint) -> Result<(), CampaignError>;
}
```

| Record | Required representation |
|---|---|
| RuntimeIdentityV2 | existing RuntimeIdentity plus backend/version, runtime, host triple, worker digest, lock digest, sorted active feature IDs, built-ins and program digests, sysvar/config digest |
| BackendCapabilities | supported transaction versions, controllable flags, CPI detail, tracing, clock, signing, durable nonce, lookup tables, restore and reference mode. Each has supported, unavailable or conditional status and reason |
| FixtureManifest | ordered program and dependency list, executable digest, account key/owner [u8,32], flags, lamports u64, rent epoch u64, data digest and scoped blob reference. Include clock, sysvars, slot, commitment and missing entries |
| ExecutionRequest | case ID, fixture hash, ordered instructions, transaction bytes or declared builder, account roles, ephemeral signer references, payer, recent blockhash or nonce, address-table identities, budget and required capabilities |
| ExecutionObservation | request/runtime digests, stage, validation and program results, before/after account references, signed i128 deltas, fee, nonce, compute u64, nested instruction evidence with privilege availability, logs digest, truncation, outcome and limitations |
| ExecutionLimits | default 10 s/case, 1 GiB per worker, 1 MiB response, 256 accounts, 4 child workers maximum and explicit pinned compute ceiling. Reference service gets a separate 120 s startup and 60 s case deadline with host memory preflight |

Worker protocol uses big-endian u32 byte length then one bounded EXEC-1 JSON envelope over inherited pipes. Version and capability handshake precede setup. Never send raw signing secrets. Reject excess length before allocation. Timeout requests stop, allow two seconds for acknowledgment, reap only the owned job group and record interruption. Duplicate close is harmless. Snapshots bind all runtime and clock inputs. Fresh genesis plus deterministic setup replaces unsupported in-process restore. Compare pre-state hash before retry.

## Runtime matrix and reference evidence

| Profile | Configuration | Required positive and negative controls |
|---|---|---|
| Fast | Mollusk 0.16.2, program-runtime 4.3.2, SBPF 0.23.0, pinned fixture programs | Existing deterministic escrow, failures, snapshot restore and register-tracing availability |
| Historical | BL03 only after accepted 0.13.4 handoff | Existing runtime-specific expectations, never inherit across versions |
| Transaction | LiteSVM 0.15.2 separate lock. Signature and blockhash checks on, explicit built-in list, feature accounts, sysvars, compute, fee schedule, rent and history. Compare only supported controls | Local legacy and v0 success, bad signature, old hash, missing lookup, nonce, fee, compute and multi-instruction rollback |
| Reference A/B | Local Agave 4.4.2 and 4.5.1 separately pinned executable digests, default measured feature snapshots and controlled variation only when supported | Fresh local genesis, loader, payer, nonce and rollback, matched and changed runtime expectation |
| Hydrated | Manifest import into qualified local profiles | Observed slot coherence, stale/missing state, dependency completeness and provenance |

For each runtime persist actual effective values. Run a second explicit feature profile with one supported relevant feature changed and its ID recorded. Reject a requested flag if the backend cannot enforce it. Never infer live cluster support from SDK versions. Only owned fixture keys in isolated sessions. Load local validator with unique private ledger, no external peers, loopback RPC, lease and genesis identity checked. Probe readiness and slot progression, enforce recorded clock window, reset by owned ledger replacement, collect exit status and verify cleanup on every path.

Separate Unsupported, SetupError, ValidationRejected, ExecutionFailed, Executed, InvariantViolated, NotComparable, Interrupted and Cancelled. Preserve underlying execution outcome when reporting a property verdict. Compare same input, signed intent, state, runtime expectations and available observations. Normalize only declared differences such as slot windows and backend-specific diagnostics. Compare program result, owner/flags/data, balances, consumed fees, nonce persistence, rent and reference resources independently. A failed instruction can roll back application writes and preserve payer or nonce effects. Distinguish equal, explained difference, unexplained divergence and incomparable. No assumed compute equality across different runtimes.

## Campaign controls

Use owned declarative regression workloads. Bind ID to target, runtime, fixture, registry, generator and scheduler versions, profile and root seed. Allocate each case by stable target/round/index digest independent of worker order. The campaign plan specifies case, time, memory, corpus, retry and checkpoint limits. Preserve valid preconditions and relationships across instructions and transactions. Record rejected preconditions separately.

Feed real executor SbfCoverage observations (program, ELF digest, instruction index) into deterministic completed rounds. Track observed locations, semantic transitions, required-property outcomes and modeled input dimensions separately. New measured observations receive priority in the next round with stable digest tie-breaks. An equal-budget unguided control uses the same input profile and seed set. Prove a changed next selection from an actual observation. No percentage without known executable denominator and complete instrumentation. Record truncation and unavailability.

Store content-addressed accepted cases with reason, seed, profile, target, environment and regression disposition. Deduplicate by canonical inputs, separate from finding identity. Quarantine incompatible imports. Bound corpus size, preserve accepted regressions and export a versioned manifest. Persist completed runs before acknowledging, fsync journal and atomically rename checkpoint with cursor, pending IDs, worker leases, retries, corpus root and budgets. On restart reconcile durable IDs exactly once, account for interrupted work and reject incompatible checkpoints. Test 1, 2 and 4 local child processes, abort, timeout, denied limit, disk full and cancellation. Preserve stable completed evidence regardless of worker count. Remote-ready envelopes carry immutable ID, attempt and lease, with no hosted pool required.

Minimize only while reproducing the same property, stage, failure class and relevant state relation. Retain seed and original/minimized digests. Compare defective and corrected owned controls at equal budgets. Report profiles, seeds, cases, transaction counts, known regressions, elapsed, CPU, peak RSS, storage and run variance over three repeated samples per profile. Preserve negative results. Validate coverage and live telemetry overhead at F18, then reuse unchanged candidate evidence.
