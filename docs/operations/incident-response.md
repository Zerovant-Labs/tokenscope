# Incident response and operational runbooks

Planning revision TS-R2-7CB93BB6-P01 (O20, D09). **No hosted service exists and hosted execution is
disabled.** These cover a local or private provider, the repositories and the private integration
environment. Contact details and incident records are kept privately, never in this repository.

## Roles

| Role | Holder | Responsibility |
| --- | --- | --- |
| Response owner | Ayush Verma | Receives reports, decides severity, leads, approves disclosure |
| Backup | None named | Until one is, an absent owner means no response. **The owner accepted this on 2026-12-18 as a temporary risk for internal operations only.** It is not acceptable for any customer service |
| Second maintainer | The other organization owner | Access changes if the owner's account is affected; not an on-call role |

## Severity

| Level | Examples | First action |
| --- | --- | --- |
| High | Leaked key or token; execution reachable where it must be off; a tampered release | Contain at once: revoke, stop or withdraw |
| Medium | Provider saturated or crashing; a confirmed vulnerability without known exposure | Restrict ingress, record, fix |
| Low | An RPC endpoint failing; a documentation error | Record and schedule |

Reports arrive as described in [`SECURITY.md`](../../SECURITY.md). Record the time, what was
observed, actions and outcome. Keep tokens, keys, addresses of private systems and reporter details
out of public issues and commits.

## Runbooks

**Provider saturated or hung.** `/health` returns `503` when all eight workers are busy. A workload is
stopped at its deadline (`TOKENSCOPE_SERVE_DEADLINE_SECS`, 120 s) or when its client disconnects, so
wait one deadline. If it persists, run the [local alert evaluator](service-readiness.md#local-alert-evaluator), check `/api/metrics`, block ingress and restart the process.
Counters reset on restart.

**Access token suspected leaked.** Block ingress, set a new `TOKENSCOPE_SERVE_TOKEN`, restart,
confirm the old token gets `401`, then restore ingress and review proxy logs.

**App private key suspected leaked.** Delete the key on the GitHub App, generate another, replace
`APP_PRIVATE_KEY` and delete the downloaded file. [Access and rotation](secret-management.md).

**Execution on where it must be off.** Block ingress first. Set `TOKENSCOPE_SERVE_EXECUTION=off`
or public mode, restart and confirm `POST /api/sbf-run` returns `403`.

**Bad or compromised release.** Mark the GitHub release withdrawn in its notes; do not move or reuse
the tag. Keep users on a source build. [Rollback](../release-candidate.md#rollback).

**Vulnerability report.** Acknowledge privately, reproduce, record affected versions, fix on `main`,
agree disclosure with the reporter, then publish an advisory.

## Deployment boundary, isolation and access

The provider binds loopback by default. A non-loopback bind needs an authenticating TLS proxy.
Workloads run in bounded worker processes; that does **not** remove their network access or confine
their filesystem. Use a container with the [measured flags](workload-limits.md#linux-and-container-measurements-2026-12-17)
for any stronger boundary. [Isolation policy](workload-isolation.md) · [Access](service-access.md).

## Retention and recovery

The provider persists nothing: request bytes and staged programs are removed with the request.
Campaign artifacts are written only by an operator's command, into a directory the operator chooses
and controls; an existing different campaign is never overwritten. Recovery is restarting the
process; there is no database or session to restore. Source is recovered from the repositories or
the published snapshot.

## Exercises

**2026-12-17, technical drill.** Automated, on one macOS host, no people exercised. A provider with a
5 s deadline was saturated with eight hung requests: `/health` returned `503`, it recovered by itself
in about 5 s (8 deadline stops, 17 shed), a rotated token was accepted and the old one refused, and
counters reset on restart.

**2026-12-18, incident exercise.** The response owner ran all six injects of the [exercise](incident-exercise.md), acting alone
with AI-assisted guidance, on a synthetic loopback provider. Eight of eight containment checks passed. It involved no
independent participant or backup responder, and it does not claim any. The outcome is recorded there.
