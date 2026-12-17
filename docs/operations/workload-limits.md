# Workload resource limits

Hard resource limits for master-15 / O11 under planning revision
TS-R2-7CB93BB6-P01. It states which limits a workload needs, where they are
enforced, what was measured on one host with benign workloads, and what remains
unverified. **No deployment is accepted by this document.** Hosted execution
stays disabled, and no workload environment is authorized. It builds on the
[workload isolation policy](workload-isolation.md) and the
[service boundary](../decisions/service-boundary.md).

The machine-readable form is [`deploy/service/resource-limits.yaml`](../../deploy/service/resource-limits.yaml).
The verification harness is [`scripts/check-service-limits.py`](../../scripts/check-service-limits.py).

## Existing limits are not enough

The provider and the engine already bound the shape of work. They do not bound
the resources a request can consume.

| Existing limit | Value | Source |
| --- | --- | --- |
| Request size | 1 MiB | [`serve.rs`](../../crates/tokenscope-cli/src/serve.rs) |
| Concurrent worker connections | 8 | `serve.rs`. More receive `503`. |
| Socket read and write timeouts | 10 s and 30 s | `serve.rs` |
| Web batch shape | 32 calls, 16 setup calls, 64 checks | `serve.rs` |
| Compute per instruction | The Mollusk compute budget | [Dependency review](../dependency-review.md#resource-limits-and-malformed-input) |
| Generated scenarios per run | 10,000 | The CLI |
| RPC call | Three attempts of 20 s each | The Scan RPC client |

Nothing limits CPU time, memory, output volume or wall time for a request. One
RPC call can hold a worker for about a minute. A request that stays within every
limit above can still use as much memory as the process can get. These limits
guard the shape of a request. They are not resource limits.

## Policy

Limits are enforced **outside the workload**, by something the workload cannot
disable: the launcher, a supervisor or the container runtime. The provider does
not enforce them itself.

| Limit | Enforcement outside the workload | Result when it trips |
| --- | --- | --- |
| CPU time | A kernel CPU limit set before the workload starts. In a container, the CPU quota. | The kernel stops the workload. |
| Wall time | A supervisor deadline that kills the workload's whole process group. | The supervisor kills the group. |
| Resident memory | The container memory limit on Linux. Elsewhere, a supervisor that polls the group's resident size. | Killed. A polling supervisor can overshoot by what one poll interval allocates. |
| Output volume | A supervisor that counts bytes as they are read and kills at the cap. | Killed within about one read of the cap. |
| Open files | A kernel descriptor limit set before the workload starts. | The workload's own opens fail. |
| Process count and temporary space | The container's process and temporary-filesystem limits. | Not measured here. |

A tripped limit ends the workload, discards its staged files and reports which
limit fired. The harness reports the reason. No provider code does that yet.

Numeric deployment values are an owner decision. They are left unset in the
policy file, because they depend on the host and have not been measured on the
deployment platform.

## Measured on one host

Run on 2026-12-15, Darwin arm64, Python 3.14.2, 8 CPUs, with eight repeated runs
of [`check-service-limits.py`](../../scripts/check-service-limits.py). The limits
are test values, not deployment values. Every workload is a benign Python
snippet that tries to use more than its allowance and does nothing else.

| Limit | Test value | Mechanism that held | Measured across 8 runs |
| --- | --- | --- | --- |
| Wall time | 1.0 s | Supervisor kill | Killed at 1.05 to 1.08 s |
| CPU time | 1 s | Kernel CPU limit | Stopped by `SIGXCPU` at 1.009 to 1.014 s of CPU |
| Resident memory | 64 MiB | Supervisor kill, polled every 20 ms | Peak 77 to 85 MiB, an overshoot of 13 to 21 MiB |
| Output volume | 256 KiB | Supervisor kill as bytes arrive | 320 KiB, an overshoot of 64 KiB |
| Open files | 64 | Kernel descriptor limit | 61 opened before the kernel refused |
| Kill reaches children | 1.0 s | Kill of the process group | 0 survivors |

A benign workload inside every limit completed normally.

Two measurements changed the harness while it was written, and both are worth
keeping in mind:

- Counting CPU time across all child processes included the supervisor's own
  polling. CPU is now read for the workload alone.
- A fast writer produced 10 MiB before a 20 ms poll could react. Output is now
  counted and enforced as each read arrives.

### The real provider

The same harness ran `tokenscope serve` under a supervisor with benign HTTP load
of 600 requests (health checks and scans of invalid input, with RPC endpoints
pointed at a closed local port):

- All 600 requests were served in 0.35 s. The provider used 0.057 s of CPU and
  peaked at 7 MiB.
- With a 1 MiB memory limit, below its idle size, the supervisor killed it after
  0.04 s with no survivors.

The provider is small at rest. This says nothing about a request that runs a
program, because the execution route needs RPC and is not enabled.

## Not verified

These were not measured. Do not rely on them.

- **Linux.** On the macOS host measured, the kernel refused to set `RLIMIT_AS`,
  `RLIMIT_DATA` and `RLIMIT_RSS` at all, so the memory result above came from the
  polling supervisor only. Linux enforcement of every limit is unmeasured.
- **Containers.** No cgroup or container limit was measured. The host has no
  container runtime.
- **Process count and temporary space** limits.
- **Hostile workloads.** A workload that allocates faster than a poll interval, a
  fork storm, or one that ignores signals was not tried. Only benign fixtures ran.
- **Execution through the provider.** No program was executed under these limits.
- **Per-tenant quotas, network limits** (see the [network policy](workload-isolation.md#network-policy)),
  and any other operating system.

## Deployment acceptance

**Not claimed.** Acceptance needs, at least:

1. The same checks run on the deployment platform, on Linux inside the container
   configuration that will be used.
2. Numeric limits set by the owner from those measurements.
3. Measurement with a workload that actually executes a program, in a separately
   authorized environment.
4. The provider integration that reports which limit fired.
5. Owner acceptance under the [isolation procedure](workload-isolation.md#acceptance-procedure).

## Isolation measurements

V18 measured cancellation, access denial, artifact separation and recovery
against the real provider. See [measured isolation behavior](workload-isolation.md#measured-isolation-behavior).
It found two gaps that matter for limits: disconnecting a client does not cancel
the work it started, and the only way to stop saturated work is to terminate the
provider.

## Running the checks

```sh
python3 scripts/check-service-limits.py                      # the limiter and benign fixtures
python3 scripts/check-service-limits.py --binary target/release/tokenscope   # and the provider
python3 scripts/check-service-limits.py --json evidence.json # keep the measurements
python3 scripts/check-service-isolation.py --binary target/release/tokenscope   # V18
```

The script writes nothing except the file named by `--json`. It exits `1` if any
limit was not enforced on the host it runs on. A pass means the limit held on
that host. It does not carry over to another one.

## Framework resource observations

Framework's OBSERVATION-1 v1 defines opt-in resource fields with exact units. It
is merged in Framework with its review pending, and the product has not adopted
it. Its adapter scope records timing and log size, and it leaves CPU and resident
memory to a separate child-process boundary. This policy does not depend on it.
The harness measures from outside, which is the boundary the policy requires.

## POLICY-1 handoff

Producer `tokenscope:O11` supplies this policy to `tokenscope:E19`,
`tokenscope:O22` and `tokenscope:V18`. Producer `tokenscope:V18` supplies HANDOFF-1
to `tokenscope:O22`. Owner acceptance is pending.

## Linux and container measurements, 2026-12-17

Planning revision TS-R2-7CB93BB6-P01. Private run `50101927628` on a hosted `ubuntu-24.04` x86-64
runner, product revision `5ba91f9`, the published `v0.2.0` Linux binary (SHA-256
`6a69d7bd…e03e` archive), container image `python@sha256:5b5fe805…5016`. Benign fixtures only.

| Limit or boundary | Container flag | Measured |
| --- | --- | --- |
| Memory | `--memory=64m --memory-swap=64m` | Killed, exit `137`; the same allocation succeeds under 512 MiB |
| Process count | `--pids-limit=16` | 15 children started, then refused |
| Temporary space | `--tmpfs=/tmp:size=8m` | `ENOSPC` |
| CPU | `--cpus=0.5` for 4 s | About 2.0 CPU seconds |
| Root filesystem | `--read-only` | Write refused, `EROFS` |
| Network | `--network=none` | `ENETUNREACH` |
| Privileges | `--user=65532`, `--cap-drop=ALL`, `no-new-privileges` | No capabilities, no new privileges, no runtime socket |
| Wall time and teardown | Supervisor kill | Killed and removed |
| Provider inside all of the above | | 50 of 50 requests served |

On the Linux host itself the supervisor and kernel limits held for wall time, CPU time, memory,
output volume, open files and child processes. Output volume is enforced by the supervisor in every
case, not by the container runtime.

The earlier "not verified" items for Linux, container limits, process count and temporary space are
now measured on this one runner. Still not verified: hostile workloads, a program executed through
the provider, per-tenant quotas, other hosts and any deployment. Deployment values stay unset.
