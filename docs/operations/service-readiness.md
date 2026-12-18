# Service readiness

Observability and readiness for master-16 / O18 under planning revision
TS-R2-7CB93BB6-P01. It separates liveness from readiness, defines the local
readiness checks an operator can run today, and specifies the protected
readiness endpoint, metrics, alerts, uptime measurement and incident runbook a
hosted deployment would need. The local checks, the protected readiness and
metrics routes and a local alert evaluator exist (see the last section).
Hosted alerting, thresholds and notification channels are specifications.
Nothing here provisions monitoring, enables hosted execution or claims
production readiness.

Machine-readable forms: [`readiness.yaml`](../../deploy/operations/readiness.yaml)
and [`alerts.yaml`](../../deploy/operations/alerts.yaml). They declare the
design. No deployment applies them.

## Liveness today

`GET /health` returns `200` with `ok`, `service` and `version`. It is liveness
only, as the [service boundary](../decisions/service-boundary.md#liveness-and-readiness)
says. Two limits were verified on 2026-12-15 against the product build at
`b517bb3` with synthetic requests and unreachable RPC endpoints:

| Condition | `/health` | What it hides |
| --- | --- | --- |
| RPC endpoint unreachable | `200` | A scan of a valid address returned `200` with status `rpc_error`. A monitor that reads only `/health` calls the service healthy while its main function fails. |
| All eight workers busy | `503` | The page returned `503` too. Capacity shedding runs before routing, so a busy service looks down to a liveness probe. |

The shed `503` used to lose its body. The provider answered before reading the
request and closed the socket, which reset the connection and discarded the
reply. Three of three probes saw `Content-Length: 43` and no body. A small
bounded responder now reads the request, replies, stops sending and drains a
limited amount before closing, so the whole response arrives. Under a flood the
responder queue holds 64 connections, and a connection beyond that is closed with
no reply. Monitors should still key on the status code.

Read a probe result this way: a refused connection or a timeout means the
process is down or unreachable. A `503` means it is up and saturated.

## Local readiness checks

These use signals that exist now. An operator can run them by hand or from a
script. They describe a local or private deployment, not a hosted service.

| Check | Question | How | Healthy | Notes |
| --- | --- | --- | --- | --- |
| R1 | Did the provider start with a valid policy? | Start it and read the exit code and banner. | It stays up. An invalid `TOKENSCOPE_SERVE_*` value exits `3` with a message that omits secrets. | Verified by the contract tests. |
| R2 | Is the process alive? | `GET /health` | `200` and the expected `service` and `version`. | Liveness only. |
| R3 | Is the embedded page the pinned one? | `GET /` and hash the body. | SHA-256 equals `bundle_sha256` in [`components.toml`](../../integration/components.toml). | The container check compares the body with the vendored page, which is the same test. |
| R4 | Does the router answer without RPC? | `GET /api/scan?input=not-an-address` | `200` with status `invalid_input`. | Counts toward the rate limit. Needs the bearer token when one is set. |
| R5 | Is each configured RPC endpoint reachable? | `GET /api/scan?input=11111111111111111111111111111111&cluster=<cluster>` | `200` with a status other than `rpc_error`. | Needs egress to the endpoint. The address is public. Uses quota and holds a worker for the call. |
| R6 | Is there spare capacity? | R2 and R4 do not return `503`. | No `503`. | The only capacity signal is shedding. |
| R7 | Does the effective policy match the deployment spec? | Read the `access policy:` banner line. | The mode, execution state and token presence are the intended ones. | The line never shows a secret. A non-loopback warning means a restriction is missing. |

The provider is locally ready when R1 to R6 pass and R7 matches. That says the
local service works. It does not say it is production-ready, isolated or
authorized for customers.

The CLI has its own environment check. `tokenscope doctor` verifies the demo
programs, the bundled Token-2022 program and a real execution, and exits `3` when
the programs are missing. It concerns local runs, not the provider.

## Protected readiness (specification)

`/health` stays an unauthenticated liveness route and does not change. A hosted
deployment needs a separate readiness signal that runs the checks above and
reports them to an authorized caller only.

- **Proposal:** a route under `/api/`, so the existing token, origin and quota
  policy protects it with no new mechanism. A caller without the token receives
  `401`, as for every other `/api/*` request.
- **Response:** an overall ready flag and one pass or fail per check, with no
  version, hostname, path, endpoint or secret in it.
- **Status:** not implemented and not part of HTTP v1. Adding it is a provider
  change that needs master acceptance and a versioned fixture before any
  consumer relies on it. The [interface reference](../reference/interfaces.md#not-available)
  lists it as not available.

## Metrics (specification)

No metric is exported. Resource and request data available today come from the
platform and a reverse proxy: container CPU, memory, process count and restarts,
and the proxy's request counts, statuses and latency. The provider writes no
request log. The metrics a provider change would add are listed in
`readiness.yaml`: requests by route and status, request duration, active
workers against the limit of eight, shed responses, denials by reason, RPC
errors by cluster, execution state, build information and uptime.

## Alerts, uptime and thresholds

[`alerts.yaml`](../../deploy/operations/alerts.yaml) names each alert, its signal, its first response and, since
2026-12-18, the owner-approved starting threshold and severity (see
[Local alert evaluator](#local-alert-evaluator)). CPU, memory and temporary-space alerts are implemented for the local monitor and **disabled**
until a baseline is measured on the real platform and a threshold is approved. **No hosted alert is configured and no channel exists.**

Uptime means the share of time the readiness probes pass, measured from outside
the service. No probe runs, no uptime has been measured, and no availability
target exists. None is claimed.

## Incident runbook

First capture what the probes return. Never paste a token, an RPC URL or a
customer artifact into a ticket.

### Provider not responding

A refused connection or timeout. Check that the process and container are
running and why they stopped. Exit code `3` means the policy values are invalid.
Read the message, which never contains a secret, correct the setting and restart.

### Saturated (503)

The process is up and has no free worker. A slow RPC call can hold a worker for
about a minute, and there are eight. Check R5 for a slow or failing endpoint, and
check the proxy for request bursts. Restarting does not help unless the process
is stuck. A second instance adds capacity, but quotas are per instance.

### RPC failing

Probes return `rpc_error`. Check the RPC provider's status, whether the key was
revoked or rotated, and whether the egress allowlist still permits the endpoint.
The provider fails closed. See the [network policy](workload-isolation.md#network-policy).

### Denials rising

- `401`: callers hold a stale token after a rotation, or someone is guessing.
  Find the source at the proxy. If exposure is possible, rotate the token under
  [secret management](secret-management.md#rotation).
- `403` for origin: an allowlist mistake or a hostile page. Check the
  [access policy](service-access.md).
- `429`: a caller exceeded its budget. Behind a proxy all callers share one
  address, so apply per-caller limits at the proxy instead of raising this one.

### Execution enabled where it must not be

Block ingress first. Read the `access policy:` banner line for the mode and
execution state, correct the settings and restart. Treat it as an incident under
the [service boundary](../decisions/service-boundary.md).

### After an incident

Record the timeline, the probe results, the cause and the fix in the approved
private system. Name the owner who accepted any change to a threshold or policy.

## Open items

- No readiness endpoint, metrics, request log or audit trail exist in the
  provider.
- The notification channel, on-call roles, a hosted probe schedule and any availability target need owner
  decisions. Thresholds and severities are approved as a starting baseline.
- No monitoring or alerting system is provisioned.

## POLICY-1 handoff

Producer `tokenscope:O18` supplies this specification to `tokenscope-web:WEB17`
and `tokenscope-web:WEB20`. Owner acceptance is pending.

## Readiness and metrics, implemented after `v0.2.0`

`GET /api/ready` and `GET /api/metrics` exist only when `TOKENSCOPE_SERVE_TOKEN` is set (`404`
otherwise, `401` without the token). Readiness answers `200` or `503` from free capacity and the
ability to start a worker; it does not probe RPC, so keep the external RPC probe. Metrics report
uptime, active workers, responses by status, shed requests, deadline stops and cancellations, in
memory only. Routes, versions, hosts, paths and secrets are not reported. Alerts are defined in
[`alerts.yaml`](../../deploy/operations/alerts.yaml) and **none is configured**; no uptime monitor or
notification channel exists. [Runbooks](incident-response.md)

## Local alert evaluator

`scripts/monitor-service.py` probes `/health`, `/api/ready`, `/api/metrics` and the embedded page, then
prints each firing alert as a JSON line. `--alert-log` appends the same lines to a local file. It sends
nothing off the host and needs the bearer token in an environment variable (never on the command line).

```
TOKENSCOPE_SERVE_TOKEN=... python3 scripts/monitor-service.py --url http://127.0.0.1:8080 --once
python3 scripts/monitor-service.py --url http://127.0.0.1:8080 --interval 30 --alert-log alerts.jsonl
python3 scripts/monitor-service.py --url http://127.0.0.1:8080 --interval 30 --config deploy/operations/monitoring.json \
  --provider-pid <pid> --temp-path /tmp --alert-log alerts.jsonl --history monitor-history.jsonl
```

| Alert | Approved threshold (30 s probes) | Severity |
| --- | --- | --- |
| `provider-unreachable` | `/health` gets no answer for 90 s (3 passes) | High |
| `provider-saturated` | every worker busy or `/health` `503` for 60 s (2 passes), or requests shed on 3 consecutive passes; marked `escalated` past 150 s | Medium |
| `readiness-failing` | `/api/ready` is `503` for 90 s; the detail names the failed checks | Medium |
| `denials-rising` | 20 or more new `401`, `403` or `429` in one pass | Medium when a `401` is among them, otherwise Low |
| `provider-restarting` | `uptime_seconds` goes backwards. Counters reset, so that pass makes no rate comparison | Low; Medium for a second restart within an hour |
| `page-digest-mismatch` | `GET /` differs from `bundle_sha256` in the integration manifest | High |
| `probe-itself-failing` | the token is missing or wrong, or readiness is off, for 90 s. Silence is not read as health | Medium |

The owner approved these starting values on 2026-12-18 as a baseline to review after the first month of recorded
results. Approval does not add an uptime guarantee, an external notification or a deployment: monitoring stays
local, and O18 stays partial for hosted use. Override a duration for a trial with `--set NAME=VALUE`; durations
are in seconds and become passes at `--interval`. CPU, memory and temporary-space alerts have no approved number, so they are off.
`execution-state-unexpected` (High) is checked from the startup banner or deployment inspection, not by the monitor.
**Resource alerts.** With `--provider-pid` and `--temp-path` the monitor can also watch the provider process and a temporary directory on its own machine:
`provider-cpu-high` (one core, averaged between passes), `provider-memory-high` (resident bytes) and `temp-space-low` (free fraction), each Medium and each off until its
setting (`cpu_percent`, `memory_bytes`, `temp_free_min_ratio`) is raised above zero with `--set`. They read the local process table and filesystem, so they say nothing about a container or
another host; a process or path the monitor cannot read raises `probe-itself-failing`, never a pass. To choose a baseline, run the monitor with a threshold of `1` for a day under typical use, read the values in the alert log, and
have the owner approve the number. Until then they stay off. It still cannot see container restarts or the proxy log, and the RPC probe (R5)
stays a separate manual or external check. ### Local resource monitoring, deduplication and history (O18)

`deploy/operations/monitoring.json` turns the CPU, memory and temporary-space alerts on with **provisional** thresholds
derived from [the one-host measurements](workload-limits.md#measured-on-one-host): memory 64 MiB (about 9 times the 7 MiB
provider peak), CPU 80% of one core for 120 s (5 times the 16% burst), and 10% free temporary space. The temporary-space value
is **not** derived, because that was never measured; the file says so. They are a starting point to revise after real recorded
results, not a service level. `--set NAME=VALUE` overrides any of them.

Notifications are deduplicated per alert id. An alert is announced once when it fires, repeated at most every 15 minutes while it
continues (with a count of suppressed duplicates), and announced as recovered after two clear passes. A re-fire within five
minutes of a recovery is recorded but not announced, and an alert that was never announced has no recovery notice. Only announced
events go to stdout and `--alert-log`; `--history` records every event, including suppressed ones and a per-run summary, and
rotates to one `.1` generation at 1 MiB. The config must say `external_delivery: false` or the monitor refuses to start. Nothing
is emailed or posted.

`scripts/test-monitor-service.py` covers each alert against a
stub provider. A single run against the current debug build with and without the token behaved as above.
Each run ends with a summary of passes, passes where `/health` answered and passes with an alert. That describes
the run only and is not an uptime measurement over time. No uptime target exists, no schedule runs it, and nothing notifies a person. O18 stays partial for
hosted use: a monitoring system, a notification channel and an uptime target remain owner decisions.
