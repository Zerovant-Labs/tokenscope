# Workload isolation policy

Execution isolation for master-13 / O10 under planning revision
TS-R2-7CB93BB6-P01. This is policy and acceptance criteria for any separately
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

## POLICY-1 handoff

Producer `tokenscope:O10` supplies this policy to `tokenscope:E19`,
`tokenscope:O22` and `tokenscope:V18`. Owner acceptance is pending. Reverting the
files withdraws the policy and changes no behavior.
