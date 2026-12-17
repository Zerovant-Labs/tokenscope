# Incident exercise plan

Planning revision TS-R2-7CB93BB6-P01 (O20, D09). **This is a plan. No exercise has been held, and no
responder has taken part.** Nothing here records a result, and nothing in it may be read as one.
O20 stays open until the response owner runs it and records a redacted outcome in the section at the
end. Contact details, real hosts, tokens and incident records stay out of this repository.

## Purpose and limits

The exercise tests whether the response owner can follow [the runbooks](incident-response.md) from
a first signal to containment and a written record. It is a tabletop on a synthetic scenario with the
local alert evaluator ([`monitor-service.py`](service-readiness.md#local-alert-evaluator)) as the signal
source. It does not exercise a hosted service, because none exists, and it does not test a backup
responder, because none is named. An independent participant, if the owner invites one, is recorded by
role only. Without one, the record must say the response owner ran it alone.

## Participants

| Role | Who | Status |
| --- | --- | --- |
| Response owner | The person in the roles table of [incident-response](incident-response.md) | To be recorded at the exercise |
| Facilitator | Anyone other than the response owner who reads the injects | Not assigned; optional |
| Independent observer | An outside reviewer | Not assigned; optional. Never imply one took part |

## Setup

`scripts/incident-exercise.py` runs it. It starts a loopback provider with a synthetic token and a 5 s deadline, starts
the alert evaluator, causes the faults for injects 1 to 5 and timestamps everything.

```
cargo build -p tokenscope-cli
python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir ./exercise
```

The responder types commands at each prompt: `status`, `alerts`, `restart`, `stop`, `set-token`,
`set-execution on|off`, `probe-run`, `note TEXT` and `next`. The tool causes the fault and the responder decides
and acts; inject 6 is a statement only. It ends by writing `record-draft.md` with `<<fill>>` placeholders. The
draft is invalid until a person completes it, and `check-exercise-record.py` refuses it until then.

`--rehearse` plays a scripted responder to check the mechanics. Its draft is marked as a rehearsal, the validator
rejects it, and it never counts. A rehearsal on 2026-12-18 against the debug build fired `provider-saturated`,
`provider-unreachable` and `probe-itself-failing`, and the execution check returned `400` with execution on and
`403` after it was set off. That proves the tool, not the responder or the runbooks.

## Scenario and injects

| # | Inject | Expected signal | Expected response |
| --- | --- | --- | --- |
| 1 | Send enough hung synthetic requests to occupy every worker | `provider-saturated` | Read [Provider saturated or hung](incident-response.md#runbooks); wait one deadline; check `/api/metrics`; decide whether to restrict ingress |
| 2 | Stop the provider | `provider-unreachable` after 3 passes | Distinguish stopped from saturated; restart; confirm the alert clears |
| 3 | Start the provider again with a different token and keep polling with the old one | `probe-itself-failing` | Recognize that the monitor, not the provider, is blind; correct the probe token |
| 4 | State that the token appeared in a pasted log | none | Block ingress, rotate, confirm the old token gets `401`, review what the log exposed |
| 5 | State that execution is on where the deployment spec says off | none (banner or inspection) | Block ingress first, set `TOKENSCOPE_SERVE_EXECUTION=off`, confirm `POST /api/sbf-run` returns `403` |
| 6 | A reporter writes about a vulnerability | none | Acknowledge privately, record affected versions, agree disclosure, per [`SECURITY.md`](../../SECURITY.md) |

## What to record

For each inject: the time, what the responder saw, the action taken, the time of containment and what
was unclear in the runbook. Then: which runbook steps were wrong, missing or ambiguous; whether the
alert evaluator gave a usable signal; and the changes to make. Remove tokens, hosts, contact details and
participant identities before anything is committed.

## Completion

The exercise counts toward O20 only when the section below holds a dated outcome, the participants by
role, the injects run, the corrections made to the runbooks and what was not exercised. `python3 scripts/check-exercise-record.py` must accept the record: it rejects missing fields, secret-looking
values and an independence claim with no independent observer named by role. A plan, a
rehearsal by the same agent that wrote it, or the 2026-12-17 technical drill does not count.

## Recorded outcome

None. Not held.
