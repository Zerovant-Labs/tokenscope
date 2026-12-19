# TokenScope R3 · Universal Solana Security Platform

**R3-SOLANA-SECURITY-PLATFORM-P01** · Planning only · 19 December 2026 · Zerovant Labs

The planning branch is planning/r3-solana-security at fe65cdf2d03a64ffa78d982c1e1c2ce0198fe985. [Baseline B0](baseline.md) records five main heads, the actual product tuple and twelve current-roadmap handoffs. All R3 work is planned. No implementation is running or approved by this record. No settings, publication, distribution, customer activation or merge authority is implied.

First read [conditional dispatch](first-dispatch.md) and the [delta-only handoff](reconciliation.md). **Wait for applicable current-roadmap receipts and owner authorization.** Start F01, M01 and I01 independently. D1 verifies a real local session, durable evidence and authenticated CLI/TUI/Web progress. Deliver one composed gate per slice and one per protocol pack. Phases classify scope, never impose a seven-stage waterfall.

## Where to work

| Repository | Tasks | Milestones | Primary responsibility |
|---|---:|---:|---|
| [Framework](repo-plans/F.md) | 51 | 8 | Runtime, model, properties, campaigns, token and protocol evidence |
| [Scan](repo-plans/S.md) | 32 | 8 | Onboarding, eligibility, discovery, provenance, scheduling and producer adoption |
| [Master](repo-plans/M.md) | 35 | 9 | Local jobs, CLI/TUI, composition, operating controls and acceptance |
| [Web](repo-plans/W.md) | 9 | 8 | Accessible live operations, static imports and customer-controlled workspace |
| [Private integration](repo-plans/I.md) | 2 | 2 | Restricted receipt verification and independent qualification |

[Milestones](milestones.md) · [Cross-repository gates](cross-repo-gates.md) · [Detailed task graph](task-dag.md) · [Parallel schedules](parallel-schedule.md) · [Documentation and surfaces](docs-ui-matrix.md)

```mermaid
flowchart LR
  F[F-M01] --> S[S-M01]
  F --> W[W-M01]
  M[M-M01 transport] --> W
  S --> A[G01 local operations]
  W --> A
  I[I-M01] --> A
  A --> B[G02 transactions]
  B --> C[G03 assessment]
  B --> D[G04 campaigns]
  C --> E[G05 tokens]
  C --> H[G06 registry]
  H --> P[12 independent pack gates]
  A --> J[G07 intelligence]
  J --> K[G08 continuous assurance]
  C --> K
  D --> K
  K --> Q[M07 candidate]
  E --> Q
  P --> Q
  Q --> V[I02 independent verification]
  V --> Z[G09 release and pilot decision]
```

## Specifications

[Architecture and contract owners](architecture.md) · [Execution and campaigns](execution-contract.md) · [Application and token coverage](solana-security-coverage.md) · [Protocol packs](security-packs.md) · [Telemetry and UX](telemetry-and-ux.md) · [Intelligence and monitoring](intelligence-and-monitoring.md) · [Decisions](decisions.md) · [Research](research-references.md) · [Risks and approvals](risk-and-approvals.md) · [Local verification](local-verification.md)

## Canonical records and validation

[Task register](tasks.json) contains the original 82 parent outcomes, 129 task records, pack metadata and gate definitions. Stable IDs combine repository milestone and local task, e.g. F-M01/F01. A is Scan adoption, B terminal, C browser, D Master adoption, P pack model and T pack execution. Dotted suffixes identify individual pack handoffs. [Requirements](requirements.csv) maps 560 children and 46 integration obligations. Read each facet with its complete parent, packet criteria and relevant contract. Baseline demonstrated carries a regression obligation. Incomplete and new require the named work. Target-specific N/A must include evidence and reason for that target, never remove a requirement.

[Dependencies](dependencies.json) projects typed hard edges, external dependencies, locks, both adjacency maps, queues and schedules. [Acceptance](acceptance-register.csv) is the initial snapshot, with actual receipts and adopted revisions deliberately empty. Maintain subsequent approvals in a versioned delta. Progress goes from planned to ready, in-progress, integrated, locally verified and accepted. Blockers carry owner, missing input and resolution task. Repository acceptance precedes composed closure where consumers are pending.

The 287 hard edges include 81 cross-repository edges. Three workers are the normal maximum, eight useful during independent work. The estimates total 618–1,132 worker-days across all assignments, excluding approval delays. The 25-unit critical path is a dependency lower bound. See [validation results](validation-report.md) and the [offline checker](validate-plan.py).

```sh
python3 docs/planning/r3/validate-plan.py --root docs/planning/r3 --workers 2 3 8 --strict
```

The checker recomputes all projections in memory and compares them to disk. It performs no product tests, network access or writes. P01 preserves the scope of Token-New-AGENTS.md (SHA-256 cbca8c425ef97d2ef1ee9710f23e4fdb4e3400958d66058287e34381eda38ab9).

All seven phases require genuine behavior, failure and unsupported controls, documentation, evidence, real consumers and applicable telemetry. G09 additionally requires full supported-platform receipts, independent verification, reviewed limitations and an authorized pilot. Solana applications only. No exhaustive discovery, blanket safety, certification, audit equivalence, remote-chain guarantees or production readiness are claimed.
