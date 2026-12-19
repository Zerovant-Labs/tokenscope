# Architecture and contract ownership

Retain the five repositories and current dependency direction. Framework owns Solana execution, models, applicability, verdicts, reference models, reporting and engine events. Scan resolves inputs, discovery and scheduling proposals. Master owns job coordination, local transport, CLI/TUI, adoption and distribution. Web consumes the transport and maintains its separate scoped customer API. Private integration checks exact tuples and returns restricted receipts.

```mermaid
flowchart LR
  F[Framework execution and evidence] --> S[Scan profiles and declarations]
  F --> M[Master local coordinator]
  S --> M
  M -->|snapshot and stream| W[Web dashboard]
  W -->|tested bundle| M
  M -->|immutable candidate| I[Private qualification]
  I -->|restricted receipt| M
```

## Shared contracts

| Freeze | Owner | Authority and primary consumers |
|---|---|---|
| EXEC-1, PROGRESS-1 | F01 | model runtime, request, observation, capabilities and engine aggregate types. F02/F03/F04/F05, S01, M02, M03, W01 |
| OPS-1 | M01 | job, error, snapshot, transport and controls. M02/M03/W01 |
| RECEIPT-1 | I01 | restricted tree and input attestation. D1, I02 |
| TARGET-1 | S01 | external intake and normalized fixture manifest. S02/S03/S04 and engine consumers via fixture export |
| PROPERTY-1 | F08 | required observation, applicability and safe expressions. F09–13, S04, F24 |
| CAMPAIGN-1 | F14 | generation plan, round, corpus, worker and checkpoint. F15–18, B4/C4 |
| TOKEN-1 | F19 | inventory, evidence and compatibility disposition. F20–23, B5/C5 and S05 via A5 |
| PACK-1 | F24 | descriptor, registry and model. P/T tasks, F25, S06 and B6/C6 |
| INTEL-1 | S09 | knowledge metadata and cited mappings. B7/C7, A7 |
| MONITOR-2 | S11 | changes, proposal, standing and delivery. S12, B8/C8 |

The precise proposed schema and example paths are in [dependencies.json](dependencies.json). Freeze the listed version by hashing a sorted manifest of relative path, length and SHA-256 for canonical schema, compatibility rules, positive and negative fixture bytes. Supply the approved manifest and producer commit to every consumer. No future digest is claimed here. A schema change requires a new version, migration fixture, change-impact review and renewed dependent receipts.

The shared Rust crate remains tokenscope-model. Existing adapter, scenarios, executor, invariants, core, shrinker and report crates retain their direction. Cross-repo inputs back to Framework are fixture data only, never a Scan dependency. The engine emits semantic results, Scan wraps them with assessment scope and provenance, Master persists them and Web consumes them. No consumer reimplements disposition or scoring. Use existing model/surface.rs, Scan ProductOutput and report import/export logic. Library additions live in the existing packages. Separate worker manifests only for incompatible runtime dependency graphs.

Freeze-first tasks may prepare independent adapters against the documented schema and local vectors. Where a companion freeze is outside a task's predecessor set, keep preparation independent of its code and schema. Bind both sides during the named A/D join, withhold feature acceptance until that join succeeds. In particular F03 emits through the F01 interface, M01 owns transport without depending on engine internals, S05 consumes a neutral evidence declaration until A5, S07/S08/S10 export independent tool artifacts until A7, and M05/W02 meet MONITOR-2 at D8.

## Versions and compatibility

Keep the host lock, Rust 1.99.0 (workspace floor 1.97), edition 2024, serde 1.0.230, serde_json 1.0.157, sha2 0.10.9, borsh 1.8.1, transaction 4.3.0 and message 4.6.0 as captured. Use existing CLI and Ratatui 0.30. Browser tests use Node 22 and Playwright 1.66.0 from package-lock. Additional profiles are in [research](research-references.md). Resolve isolated lockfiles and verify hashes at first producer receipt before adoption. No automatic upgrade to latest.

Use UTF-8 JSON. Reject duplicate keys and invalid type, bounds or version. Each record has schema string, schema_version u16, producer name/version/revision, target digest, input and configuration digests, optional runtime digest, stable evidence references and limitations. IDs are opaque ASCII up to 128 bytes. SHA-256 values are lower-case hex over length-framed bytes. Canonical data uses sorted keys, ordered arrays, UTF-8, no floats and decimal strings for quantities outside safe JavaScript integers. Keep artifact bytes, normalized executable bytes and source-build digests distinct.

New records use tokenscope.execution.v2, tokenscope.assessment.v2, tokenscope.operation.v1, tokenscope.checkpoint.v1, tokenscope.pack.v1, tokenscope.compatibility.v2, tokenscope.intelligence.v1 and tokenscope.monitor.v2. Preserve original v1 scenarios, traces, reports, declarations, JUnit/SARIF constraints and HTTP paths. Never rewrite signed bytes. Unknown optional legacy observations remain unknown. Reject unknown major schema. Preserve raw historical artifact with migration sidecar, source digest, transform version, field losses and comparability reason. Keep volatile clocks and telemetry outside stable result hashes. Incompatible public pre-1.0 changes require minor increment and coordinated rollback. Revert the entire consumer tuple together if migration fails.

## Trust boundaries

Treat every external file, RPC answer, schema, SBF image, dependency, report, proof, model output and diagnostic as untrusted. Bound paths beneath a workspace, reject symlink escape, archive traversal, excessive recursion and expansion, invalid UTF-8 and duplicate fields. No automatic fetching, shell interpolation, plugins, build scripts, arbitrary templates or URL navigation from imports. Source builds require a separate approved isolated toolchain with pinned dependencies, no host credentials and denied network. Use read-only inputs, private scratch, least privilege, scoped child process ownership and a bounded output channel. Block a requested run where required isolation is unavailable. Log allowlisted metadata only. Exercise cross-tenant denial, malformed messages, unexpected exits, stale authorization and resource exhaustion on owned controls. Keep existing [service boundary](../../decisions/service-boundary.md) and [assessment methodology](../../security/assessment-methodology.md).
