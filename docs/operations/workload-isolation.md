# Workload isolation policy

Execution isolation (O10) and the network, filesystem and artifact policy
(O12) for master-13 under planning revision TS-R2-7CB93BB6-P01. This is policy and acceptance criteria for any separately
authorized workload environment. **No such environment is authorized,
provisioned or enabled.** Nothing here turns on hosted execution. It builds on
the [service boundary](../decisions/service-boundary.md) and the
[threat model](../threat-model.md#tool-security-posture).

The machine-readable form is [`deploy/service/runtime-policy.yaml`](../../deploy/service/runtime-policy.yaml).
That file declares the policy. No deployment applies it.

## Terms

- **Workload:** one execution of target bytecode, such as a campaign or an
  `sbf-run` batch, against a program the operator supplies or fetches.
- **Provider:** the `tokenscope serve` HTTP process.
- **Workload environment:** the sandbox in which a workload runs.

## What exists today

| Fact | Source |
| --- | --- |
| The provider runs a batch on a worker thread in its own process. `catch_unwind` converts an unwinding panic into a `400`. There is no sandbox, wall-clock limit, memory limit or output limit. | [`serve.rs`](../../crates/tokenscope-cli/src/serve.rs), [service boundary](../decisions/service-boundary.md#what-the-provider-does-today) |
| Mollusk's compute budget bounds each instruction. | [Dependency review](../dependency-review.md#resource-limits-and-malformed-input) |
| A container check starts the provider image with no network, a read-only root filesystem, a private `/tmp`, user `65532`, all capabilities dropped and `no-new-privileges`. It then exercises the routes with benign requests. | [`scripts/check-container.py`](../../scripts/check-container.py) |

The container check is the baseline. It shows that the provider **starts and
serves under those restrictions**. It runs no hostile workload and no real
target execution, so it does not show that a workload is contained.

## Isolation requirements

These apply to any environment that runs target bytecode for a caller other
than the operator. Each row has its verification state at this revision.

| # | Requirement | State |
| --- | --- | --- |
| 1 | Run each workload in a disposable sandbox, a separate process or container. Do not run it in the provider process. | Not implemented. Not verified. |
| 2 | Run as a non-root user with no added privileges. | Baseline verified for the provider container: user `65532`. |
| 3 | Drop all capabilities and set `no-new-privileges`. | Baseline verified: the provider serves under both. |
| 4 | Use a read-only root filesystem and a private temporary directory. | Baseline verified for the provider container. |
| 5 | Give the sandbox no network. Any read-only RPC happens outside it, through a separate controlled component. | Baseline verified: the provider container runs with no network and answers benign requests. A workload in that mode is not verified. |
| 6 | Enforce a wall-clock timeout, a memory limit, a process-count limit, a CPU limit and an output size limit. Define the result when a limit trips. | Not implemented. Values are an owner decision after the tests below. |
| 7 | Mount no host paths, no container runtime socket and no credentials. | Baseline container mounts none. Not verified beyond that. |
| 8 | Restrict the bytecode to programs inside the authorized engagement scope. | Not implemented. |
| 9 | Delete staged bytes and results on completion, timeout and crash. Persist nothing from a workload except the artifacts the operator asks for. | Provider removes its temporary ELF when the request ends. Other cleanup is not implemented. |
| 10 | Kill the sandbox on timeout or on a crash that unwinding does not catch, and record the outcome. | Not implemented. |
| 11 | Apply per-tenant quotas and keep an operator-side audit record. | Not implemented. See the access policy. |

## Acceptance procedure

A workload environment is accepted only through these steps, each recorded in a
POLICY-1 receipt with the exact image or host revision:

1. Record the environment's values against the policy file. Any deviation needs
   its own recorded decision.
2. Run the [container check](../../scripts/check-container.py) against the exact
   image, and keep its evidence output.
3. Run controlled hostile tests with synthetic fixtures the project owns, never
   a customer or third-party program. Cover a non-terminating target, a
   memory-hungry target, a panicking target, a target that produces very large
   output, and a request that names a program outside the scope.
4. Confirm each limit trips as defined and that the sandbox and its files are
   gone afterward.
5. Have a second person re-run steps 2 to 4 independently.
6. The owner records the decision. Product liveness and the Docker smoke check
   cannot satisfy this acceptance.

## Evidence at this revision

The post-merge Docker job on product `main` at
[`b517bb3`](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49479875783)
passed [job 152320460587](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49479875783/job/152320460587).
That job runs the container check. It supports requirements 2 to 5 for the
provider container only.

Not verified, and not claimed: any hostile-workload containment (steps 3 and 4
above), any resource limit, scope restriction, or independent re-run. Those wait
on a separately authorized environment and the owner decisions below.

## Remaining gates

- An owner decision to authorize any workload environment at all.
- Numeric limits for requirement 6, set from the hostile-test measurements.
- The implementation of requirements 1, 8, 10 and 11.
- Independent acceptance under the procedure above.
- The two measured gaps: no cancellation of in-flight work, and no separation of
  tenants that share an output directory.
- The same checks on the deployment platform. They have run on one macOS host.

## Network policy

| Direction | Policy |
| --- | --- |
| Inbound to the provider | Bind loopback unless a deployment decision says otherwise. The container image binds `0.0.0.0` inside the container. Publish that port only to loopback or behind an authenticating proxy that terminates TLS, as the [service boundary](../decisions/service-boundary.md#authorization-requirements) requires. |
| Outbound from the provider | Read-only Solana RPC only, to the endpoints in `TOKENSCOPE_RPC_MAINNET`, `TOKENSCOPE_RPC_DEVNET` and `TOKENSCOPE_RPC_TESTNET`. Allow those hosts at the network layer and nothing else. Keep RPC credentials server-side. |
| Outbound from a workload sandbox | None. |
| Browser | The embedded page can request an optional font stylesheet. That is a browser request and not provider egress. |

An unreachable RPC endpoint is a resource risk as well as an error. One RPC call
retries three times with a 20 second timeout each, so a single call can hold a
worker for about a minute. The provider has eight workers. Egress allowlists,
per-caller limits and an upstream timeout are the controls, and none is
implemented in the provider today.

## Filesystem policy

| Area | Policy |
| --- | --- |
| Provider reads at runtime | The embedded page is compiled in. `serve` reads no other file. |
| Provider writes | Only the temporary ELF that `POST /api/sbf-run` stages under the process temporary directory. It is removed when the request ends. |
| Container root | Read-only, with a private `/tmp`. Set a size limit on that temporary filesystem. No limit is set today. |
| Mounts | None from the host. Never mount source trees, home directories, credentials or a container runtime socket. |
| Workload sandbox | A private, empty, disposable filesystem. Nothing persists after the workload. |

## Artifact privileges

- The HTTP provider returns results in the response. It persists no
  artifact, report or customer record. Scan, batch output and SARIF are the
  caller's to keep.
- Campaigns, reports and corpus cases are written only by an explicit
  operation: a CLI command or the TUI export key. Write them to a directory only
  the operator can read.
- Nothing from an engagement goes to a public service, including a public
  code-scanning upload. The repository's own SARIF workflow uploads only its
  own demo results.
- A workload's output leaves its sandbox through one operator-controlled step
  and is size-limited. Retention follows the [artifact retention record](../decisions/evidence-contract-adoption.md#artifact-retention).

## Local verification at this revision

Run on 2026-12-15 against the product build at `b517bb3`, with the macOS
`sandbox-exec` facility on one development host. Requests were synthetic. The RPC
endpoint was `http://203.0.113.1:80`, a documentation-only address that is not
routed, so no real service was contacted. The profiles were
`(allow default)` plus the denial named below.

| Probe | Result |
| --- | --- |
| No restriction | `/health` and `/` returned `200`. A scan of a valid address with the unreachable endpoint produced no response within 40 s. |
| Outbound network denied | `/health` and `/` returned `200`. The same scan returned `rpc_error` with `io: Operation not permitted` in 1.3 s. It fails closed and quickly. |
| All filesystem writes denied | `/health`, `/` and a scan with invalid input returned `200`. The routes that never stage a file need no write access. |

This is a local, platform-specific probe. It is not a container test, not a
Linux test and not a hostile workload test. It did not exercise
`POST /api/sbf-run`. The container baseline above stays the only recorded
container evidence.

## Measured isolation behavior

V18. [`scripts/check-service-isolation.py`](../../scripts/check-service-isolation.py)
measures how the real provider and CLI behave, on loopback, with synthetic
requests and benign workloads. RPC endpoints point at local sockets, so nothing
leaves the machine and no program is executed. Each check is `PASS` (the
requirement held), `GAP` (a known requirement is not met by the product as built)
or `FAIL` (something unexpectedly broke). `SKIP` means a check could not run, and
it counts as not accepted.

Run on 2026-12-15 against the product built at `b212f32`, on one Darwin arm64
host, three times. The three runs gave identical results: **26 PASS, 2 GAP,
0 FAIL, 0 SKIP**, with no process left running afterward.

| Group | Measured | Result |
| --- | --- | --- |
| Resource enforcement | CPU, wall time, memory, output and open-file limits on benign fixtures, and the provider under 600 benign requests. See [workload limits](workload-limits.md#measured-on-one-host). | All held on this host. |
| Access denial | Anonymous and wrong tokens `401`, unlisted origins `403`, the request over budget `429` with `Retry-After`, execution disabled `403`, public mode with no execution and no wildcard CORS, and a refused unsafe configuration with exit `3` and no secret in the output. | All held. |
| Cancellation | With all eight workers held by a hung upstream, `SIGTERM` stopped the provider in 0.004 s with the port closed and no survivors. | Held. |
| Cancellation | Three seconds after every client disconnected, the provider was still saturated. | **GAP** |
| Artifacts | 300 benign requests created no files in the provider's working or temporary directory. Two runs into separate output directories wrote 30 files each, all inside those directories. | Held. |
| Artifacts | A second run with different program bytes into the **same** output directory replaced the first run's `campaign.json` with exit `0`. | **GAP** when measured. Fixed since: the run is refused (setup error, the earlier campaign is kept), and the terminal UI export refuses the same way. |
| Recovery | A `SIGKILL`ed provider left nothing running. A replacement started on the same port in 0.03 s. The access policy survived the restart. A provider killed while saturated was replaced cleanly. | All held. |

### The two gaps

- **Disconnecting does not cancel work.** A request keeps its worker until its
  upstream call ends, which can take about a minute. Only terminating the whole
  provider stops it. A hosted service needs cancellation, or a per-request
  deadline enforced outside the provider.
- **Tenants collide in a shared output directory.** Campaign IDs derive from the
  inputs, not from the build or the caller. Two callers that run the same
  scenario name the same directory. A later run with a different result is now
  refused and the earlier one is kept, so nothing is replaced silently, but
  tenants still contend for one name. Give every tenant its own output directory, and treat an ID as an
  identifier of inputs, never of a tenant.

### Properties to know

- Quota counters live in memory. After a restart every caller has a fresh budget,
  so a caller must not be able to cause a restart.
- Stopping the provider is prompt, but nothing finishes in-flight work first.

### What this does not show

This is not a service-launch acceptance. It was run on one macOS host, with benign
fixtures, against a provider that executes no program. Not verified: Linux,
containers and cgroup limits, hostile workloads, any execution of a program through
the provider, per-tenant quotas, and the real network policy. Acceptance needs the
two gaps closed or accepted by the owner, and the same checks passing on the
deployment platform.

## POLICY-1 handoff

Producer `tokenscope:V18` supplies the measurements above to `tokenscope:O22`
under HANDOFF-1. Producer `tokenscope:O10` supplies the isolation policy to `tokenscope:E19`,
`tokenscope:O22` and `tokenscope:V18`. Producer `tokenscope:O12` supplies the
network, filesystem and artifact policy to `tokenscope:O22` and
`tokenscope:V18`. Owner acceptance is pending for both. Reverting the
files withdraws the policy and changes no behavior.

## Linux and container measurements, 2026-12-17

The container boundary and the isolation checks were measured on Linux
([limits and boundary](workload-limits.md#linux-and-container-measurements-2026-12-17)). The
isolation check gave 26 passes, no failures and two gaps in the product as built:

- A client that disconnects does not cancel the work it started.
- Tenants sharing an output directory contend for one campaign name; a different result is refused, not
  replaced. **Give each tenant its own output directory.**

Access denial, public mode, recovery after a kill and writes staying inside each run's own output
directory passed. No deployment exists, and these gaps block accepting one.

## Worker isolation, cancellation and artifacts

Implemented after `v0.2.0`, which has none of it:

- `serve` runs each scan and batch in a separate copy of the program with only the RPC endpoints and
  program directory in its environment (no access token), a private temporary directory, a CPU limit
  equal to the deadline and 256 open files. `TOKENSCOPE_SERVE_WORKER_MEMORY_MIB` adds a virtual memory
  limit on Linux and fails closed where it cannot be set.
- A worker is killed when its client disconnects or at `TOKENSCOPE_SERVE_DEADLINE_SECS` (default 120,
  answered `504`).
- A campaign directory holding a different result is left unchanged and the command exits `3`.

Both earlier gaps now pass (28 checks, no gap, on macOS arm64). **Not isolated:** the worker's network
access and filesystem. This is not a sandbox for hostile multi-tenant use, and hosted execution stays
disabled.
