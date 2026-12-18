# Customer governance, monitoring and incident playbooks

Planning revision TS-R2-7CB93BB6-P01 (S17). **Internal synthetic implementation. No customer exists, nothing is
deployed, and customer use waits for two things: the professional review of O23 (gate B in the
[operating policy](../decisions/o23-operating-policy.md)) and the O20 incident exercise, which has not been held.**
This is an advisory service: every playbook recommends and a person decides. Nothing intervenes automatically, and no
response time or uptime is promised.

## Principles

1. **Advisory only.** A playbook names what to look at and what to consider. It never changes a customer's program,
   keys or configuration, and never retests on its own.
2. **A person approves** every report, retest and customer notice.
3. **Scope first.** Work stays inside the engagement's [scope record](../security/assessment-methodology.md#scope-record-template),
   with local execution and only the read-only RPC the scope permits.
4. **Unknown is not unchanged.** An unverifiable observation is reported as not compared.
5. **No secrets** in any notice, ticket or log.

## Governance playbook

| Step | Who | What | Record |
| --- | --- | --- | --- |
| 1 Cadence | Response owner and customer contact | Agree how often monitoring results are reviewed. No service level is promised | The engagement record |
| 2 Review | Assessor | Read the change history (Scan monitor events, Web monitoring view): stale reports, program or configuration changes with before and after values | Review note, dated |
| 3 Judge | Reviewer, not the assessor | For each change decide: no action, ask the customer, or recommend a retest | Disposition with reason |
| 4 Advise | Response owner | Send the customer a notice if the change matters | A [notice record](#notice-records) |
| 5 Retest | Customer authorizes, reviewer approves | Only on written authorization; see [remediation and retest](../security/remediation-retest.md) | A new report version |

## Monitoring playbook

What the monitor reports comes from [Scan's read-only change monitoring](https://github.com/Zerovant-Labs/tokenscope-scan)
(accepted for its local read-only scope) and the Web monitoring view (accepted for internal synthetic use). Neither
delivers notifications, schedules anything or retests.

| Signal | Meaning | Advisory response |
| --- | --- | --- |
| Program binary digest changed | The deployed program differs from the reviewed one | Tell the customer, mark the report stale, recommend a retest |
| Upgrade authority changed | Who can upgrade the program changed | Tell the customer, recommend a retest and an authority review |
| Configuration digest changed | A watched configuration account changed | Ask the customer whether the change was intended |
| Report stale | At least one tracked observation changed since the report | Recommend a retest; do not start one |
| Unverifiable (not compared) | The source could not be read; this is not "unchanged" | Re-poll later; tell the customer only if it persists |
| Gap in event sequence (Web) | Events are missing from the imported series | Re-import the complete state file before judging |

## Incident communication playbook

**When to notify the customer (T7).** An incident affects the customer's material or the integrity of a delivered report
(for example a leaked access token for their evidence, a delivered report found wrong, or a tampered artifact). A
vulnerability the provider finds in the customer's program follows [disclosure](../../SECURITY.md) and the agreed order.

**How.** By the agreed private channel, from the response owner, after a person approves the text. No response time
or service level is offered and none is stated.

**Content.** What happened and when, which of the customer's material is affected, what is already contained, what the
customer should consider doing, and the next update time **only if one can be kept**. Never include a secret, a path, a
host name or another customer's data. Never claim the program is safe.

**Sequence.** Contain under the [runbooks](incident-response.md), record the facts, draft the notice, have a person
approve it, send it, record the sending, and follow up when the facts change.

## Judging a monitoring change

Governance step 3 is a person's judgement. `python3 scripts/check-engagement-records.py change FILE.json` checks that record: the signal is one of the
listed monitoring signals, the judgement is no action, ask the customer or recommend a retest, a reviewer other than the assessor made it with a reason,
an observation that could not be compared is not treated as unchanged, recommending a retest does not start one, and nothing is retested automatically.
`--example change` prints a synthetic record.

## Notice records

`python3 scripts/check-engagement-records.py notice FILE.json` checks a notice record, and `--example notice` prints a
synthetic one. It requires a person's approval, a private channel, a stated trigger, advice rather than an action taken
for the customer, no response-time or service-level promise, no safety claim, and no secret. A record that names a real
customer is refused unless a professional review is recorded.

## What this does not do

It does not monitor on a schedule, deliver anything, run a retest, operate hosted infrastructure or give assurance. The
[O20 exercise](incident-exercise.md) and the professional review remain open.
