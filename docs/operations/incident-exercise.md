# Incident exercise plan

Planning revision TS-R2-7CB93BB6-P01 (O20, D09). **The owner approved this plan on 2026-12-18 and ran it the same day; the redacted outcome is in the section at the
end.** The response owner acted alone. Contact details, real hosts, tokens and incident records stay out of this repository.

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
the alert evaluator at the approved pass counts on a 2 s interval, causes the faults for injects 1 to 5, checks
containment by itself and timestamps everything. Inject 6 is a statement.

```
cargo build -p tokenscope-cli
python3 scripts/incident-exercise.py --brief                      # the decisions only you make
python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir ./exercise
```

At each prompt the responder can type `hint` (the runbook step), `auto` (carry out the suggested response, logged as the
responder's choice), `status`, `alerts`, any individual action (`restart`, `stop`, `set-token`, `set-execution on|off`,
`probe-run`, `fix-monitor`), `note TEXT` and `next`. A run can be one `auto` and one `next` per inject. At `next` the tool
checks containment and logs PASS or FAIL: inject 1 capacity is back, 2 the provider answers, 3 the monitor holds the current
token, 4 the old token gets 401 and the new one works, 5 execution is off and `POST /api/sbf-run` returns 403, 6 a response
was written down. Whether the monitor raised each alert is recorded as SEEN or NOT SEEN and is informational: a responder
faster than an alert threshold has not failed. It ends by writing `record-draft.md` with the date and checks filled in and
`<<fill>>` placeholders for the rest. The draft is invalid until a person completes it.

### Decisions only the response owner makes

1. Who the response owner is and whether anyone else takes part (the Participants field).
2. For injects 1 to 5, whether to accept the suggested response with `auto` or act another way. Either is logged.
3. For inject 6, who is told, what is recorded and what stays private, typed as a `note`.
4. Afterwards, which runbook steps were wrong, missing or unclear, and what was not exercised.
5. Whether to name a backup responder or record that none exists as an accepted risk.
6. Whether the completed record is committed. Nothing is committed for you.

### The shortest way to run it

```
python3 scripts/incident-exercise.py --binary target/debug/tokenscope --workdir ./exercise --express
```

About ten minutes at a terminal. At each of injects 1 to 5, press Enter to take the suggested response (the tool shows the
runbook hint first, then checks containment itself), or type your own commands and `next`. At inject 6, type
`note TEXT` with who you would tell, what you would record and what stays private. At the end the tool asks three things only you can
say: who took part, which runbook steps were wrong or unclear, and what was not exercised (Enter accepts: the hosted
service, a backup responder, an independent observer). It then writes `record-final.md` and runs the record checker. It
needs a real terminal and refuses piped input, so it cannot be completed for you, and it commits nothing.

The owner accepted the absence of a backup responder on 2026-12-18 as a temporary risk for internal operations only; the
record says so under "Not exercised".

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

- Date: 2026-12-18
- Participants: Response owner, acting alone. AI-assisted guidance was used. No independent human observer, facilitator or backup responder took part.
- Injects run: 1, 2, 3, 4, 5, 6
- Corrections made: Inject 6's prompt should say up front that pressing Enter alone is not enough and a typed note is required. No other issues were identified. The tool now says so in the inject text.
- Not exercised: the hosted service; a backup responder (none exists, an accepted temporary risk for internal operations only); an independent observer

Containment checks: 8 of 8 passed (the old token refused and the new one accepted; execution off with `POST /api/sbf-run` returning `403`; the monitor given the current token; capacity restored; the provider answering again). Alert checks, which are
informational: `provider-saturated` seen, `provider-unreachable` not seen, `probe-itself-failing` seen. The unreachable alert
did not fire because the provider was restarted within about two seconds, before the 3-pass threshold, which is faster than
the monitor and not a failure.

Inject 6, typed by the responder: acknowledge the reporter privately, notify authorized security maintainers, reproduce the issue
safely, record affected versions, severity, impact and remediation steps, coordinate disclosure with the reporter, and keep
technical details, evidence and the reporter's identity confidential until disclosure is agreed.

**Notes by the recorder.** This was the express path run once, on a loopback synthetic provider. For injects 1 to 5 the
responder took the suggested response, so it exercised the runbook steps, the tooling and the containment checks more than
independent judgment; only inject 6 was a typed decision. The Participants line was cut off mid-word in the captured
record (`...responder partici`) and began with a stray character; the obvious ending is supplied here. The timeline holds
only synthetic values and is not kept. `scripts/check-exercise-record.py` accepts this section. The checker also had to be
corrected so that "No independent human observer took part" is not read as a claim of independence.
