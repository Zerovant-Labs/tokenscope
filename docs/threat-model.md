# Threat model

TokenScope produces evidence about declared checks during local SBF execution.
The value of that evidence depends on the target configuration, the observed
state, and the property being evaluated.

## Target bug class

The supported checks cover Token-2022 accounting, custody, authorization,
and failure atomicity. Executable tests exercise transfer fees and withholding,
mint and account policies, required memos, multisig, pointer lifecycles, and
fixture-based hook and CPI behavior.
[Invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md) · [Supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md)

Registered generic targets supply their own account and instruction layout.
Campaigns apply the engine registry to the available observations. Generic
batches evaluate declared checks. AutoScan reports fee comparisons for
supported layouts and reachable paths. [Execution modes](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/architecture.md#execution-modes)

## Assumptions

- The bundled Token-2022 ELF and pinned runtime represent the behavior under test.
- The adapter provisions the intended state, encodes the correct instructions,
  and decodes target-owned fields correctly.
- The harness supplies the account and signer privileges for each test. Its
  evidence covers instruction execution and atomic transaction behavior in
  that environment.

## Where results can be wrong

| Risk | What to check |
| --- | --- |
| A fixture or setup failure resembles a property failure | Check the setup outcome first. Setup errors stop before invariant checks. |
| A check is inapplicable or the report lacks applicability evidence | Read the run detail and the recorded applicability flag. A `pass` outcome can carry execution evidence alone. |
| A check rejects legitimate behavior | Review the invariant preconditions, declared exceptions, and observed fields. Compare the result with the control case. |
| Replay uses different bytes or provisioning | Supply the matching spec and ELF. Saved-campaign replay compares provenance, outcome, and invariant IDs. |
| A case is minimized to a different path | Compare the resulting observation and finding. The minimizer re-executes candidates against the same invariant predicate. |
| The explored inputs miss an important behavior | Assess the scenario and property scope. Guided generation uses input-space dimensions or declared prefixes. |
| An untrusted caller reaches `tokenscope serve` | The provider has no authentication, and `POST /api/sbf-run` executes fetched bytecode in the server process. Use it for a trusted local caller. Follow the [service boundary](decisions/service-boundary.md) for any wider exposure. |
| An observed violation is presented as an exploit | Treat a finding as evidence for the evaluated property and observed state. Exploitability requires separate evidence. |

[Artifact and replay contracts](../FORMAT.md) · [Generic target controls](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md)

## Exclusions

Live validator signature verification, consensus, transaction fee and
blockhash handling, and upgrade history are outside the pinned SVM model.
The extension matrix lists the omitted or limited runtime features, including
confidential transfers and full TokenMetadata account contents.
[Extension coverage limits](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md#not-supported-no-claim-is-made)

## Tool security posture

- Local campaign and generic CLI inputs can name filesystem paths. Use
  trusted local specs, ELFs, and corpus files. CLI documents have size and
  schema limits, and campaign and corpus IDs are validated before file lookup.
- The scanner and web API read Solana RPC. The web batch handler resolves an
  executable by program ID and stages its bytes. It discards supplied ELF
  paths and rejects companion program declarations. Web request and
  batch limits apply separately from the local CLI limits.
- The same handler then executes the staged bytecode in the server process
  against the caller's batch spec. The provider has no authentication, TLS,
  per-caller quota, route switch, wall-clock or memory limit, or request log.
  Treat `tokenscope serve` as a local tool for a trusted caller. Do not expose
  it to untrusted callers. The [service boundary](decisions/service-boundary.md)
  sets the authorization, containment and readiness requirements for any
  deployment beyond the local machine.
- Workspace lints forbid `unsafe` in first-party host code. The native
  fixtures use Pinocchio entrypoints under the fixture lint policy.
- Deliberately faulty escrow and synthetic share-ledger variants belong in
  local tests. Generated keypairs stay in build output.
- The optional SBF tracing limit caps retained instruction locations after
  the runtime allocates its transient register traces.
- The PTY regression checks terminal restoration on supported exits and
  signals. [Verification commands](README.md#verification-commands)

## Workload isolation

A workload that runs target bytecode for anyone other than the operator needs
its own sandbox. The provider has none. Its container check is a baseline for
starting under restrictions, not evidence that a hostile workload is contained.
The [workload isolation policy](operations/workload-isolation.md) states the
requirements and the acceptance procedure. No workload environment is
authorized.

The same policy states the network, filesystem and artifact boundary. An
unreachable RPC endpoint can hold a provider worker for about a minute, so
egress allowlists and per-caller limits matter as much as isolation.

See the [dependency review](dependency-review.md) for resource limits and
audit dispositions, the [service boundary](decisions/service-boundary.md) for
local and hosted exposure, and the [security policy](../SECURITY.md) for
disclosure.
