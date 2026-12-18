# Owner decision packet: O23, O18 and O20

Planning revision TS-R2-7CB93BB6-P01, prepared 2026-12-18. **Decided 2026-12-18:** the owner approved every
recommended O18 starting threshold below, with monitoring kept local, no uptime guarantee, no external notification
and no deployment, and approved the O20 exercise plan. O18 stays partial for hosted use. The owner also approved an
[O23 operating policy](../decisions/o23-operating-policy.md) as owner policy, pending qualified review; the section 1
decisions about the reviewer remain open and the review still blocks customer activation. The packet otherwise grants no acceptance and sets no
threshold. Every number below is a recommendation for you to approve, change or reject. It reuses the
documents it links and adds no new claim about the product. Nothing is deployed, no customer exists and
hosted execution is disabled.

## What each decision unblocks

| Decision | Tasks that name it as a prerequisite | Also waiting behind it |
| --- | --- | --- |
| O23 | S09, S17, O02, O05, V21, A06, O16 | WEB16, W02 and the Web service tasks (production scope), O22, V19, V21, V24, O26, O27 |
| O18 | WEB17, WEB20 (both accepted for synthetic use only) | Production scope of both |
| O20 | S17, V23, D09 | D09's acceptance |

## 1. O23: scope, privacy and terms

**Current state.** Open. You withdrew an earlier approval on 2026-12-17 because no professional had reviewed
it. [The requirements document](../security/service-terms-requirements.md) lists what a reviewer must produce
(service terms, assessment agreement, privacy notice and data processing terms), ten terms requirements (T1 to
T10), eight privacy requirements (P1 to P8) and five questions. No terms or notice exist.

**Decisions needed from you**

| # | Decision | Recommendation |
| --- | --- | --- |
| 1 | Engage a qualified reviewer (law and privacy) | Yes. This is the only route to closing O23; nothing in the repository can substitute for it |
| 2 | Hand the reviewer [the requirements](../security/service-terms-requirements.md), the [methodology](../security/assessment-methodology.md), [intake](../security/engagement-intake.md) and [report approval](../security/report-approval.md) as the brief | Yes. They are written to be handed over, and drafts stay private |
| 3 | The five reviewer questions: contracting entity and governing law; controller or processor per data class; insurance and liability caps; authority evidence for a program the customer did not deploy; export or sanctions screening | Decide them with the reviewer, not before. Do not pre-answer in this repository |
| 4 | Scope for the first engagement | Keep it narrow: authorized, customer-owned programs only, local execution (T2: no live transactions), read-only RPC only where listed, no hosted service. This matches the product as built |
| 5 | Interim position | Keep O23 open and every customer-facing task synthetic-only until the reviewed terms are approved |

**Acceptance (unchanged).** A qualified reviewer's advice is obtained and you record approval of the resulting
terms and privacy notice.

## 2. O18: hosted alerting, thresholds, uptime and channel

**Current state.** Protected `/api/ready` and `/api/metrics` exist. [`scripts/monitor-service.py`](../../scripts/monitor-service.py)
evaluates seven alerts locally with default values that are **not** approved
([service readiness](../operations/service-readiness.md#local-alert-evaluator),
[`alerts.yaml`](../../deploy/operations/alerts.yaml)). No hosted alerting, schedule, channel or uptime target
exists, and no production load has been measured.

**Recommended starting thresholds.** They derive from measured facts: eight workers, a 120 s default deadline
that frees a stuck worker, a 30 s probe interval, and counters that reset on restart. Treat them as a first week
baseline and tune from what the monitor records.

| Alert | Recommended threshold | Severity | First response |
| --- | --- | --- | --- |
| `provider-unreachable` | 3 consecutive failed probes (90 s) | High | Runbook, provider not responding |
| `provider-saturated` | 8 of 8 workers busy for 2 passes (60 s), or any shed request on 3 consecutive passes; escalate if it lasts past one deadline (150 s) | Medium | Runbook, saturated |
| `readiness-failing` | 3 consecutive passes | Medium | Runbook, saturated |
| `denials-rising` | 20 or more new `401`, `403` or `429` in one 30 s pass; treat repeated `401` as a possible guessing attempt | Medium for `401`, Low otherwise | Runbook, denials rising |
| `provider-restarting` | One uptime reset is Low; two in an hour is Medium | Low or Medium | Runbook, provider not responding |
| `page-digest-mismatch` | Any mismatch | High | Stop traffic and redeploy the pinned image |
| `execution-state-unexpected` | Any occurrence | High | Block ingress first |
| `probe-itself-failing` | 3 consecutive passes | Medium | Fix the probe; silence is not health |
| CPU, memory, temporary space | **No number yet.** Set after one measured baseline on the real platform | Not set | None |

**Decisions needed from you**

| # | Decision | Recommendation |
| --- | --- | --- |
| 1 | Approve, change or reject the table above | Approve as a starting baseline, reviewed after the first month |
| 2 | Uptime target | None while no hosted service and no customer exist. If a hosted pilot starts, state best effort with no response-time commitment, which agrees with term T7 |
| 3 | Monitoring system and channel | One owner-controlled channel to start (a private email address or GitHub notifications you read). Do not create a paging or customer-facing channel before O23 |
| 4 | Where the monitor runs | Outside the provider's host, on a schedule you choose, with the token in its own secret |
| 5 | Whether any of this is configured before a hosted service exists | No. Keep the evaluator local, and keep O18 partial for hosted use, until a deployment is authorized |

## 3. O20: incident exercise

**Current state.** The [plan](../operations/incident-exercise.md) has six injects and an executable facilitator (`scripts/incident-exercise.py`) that causes the faults for injects 1 to 5 and drafts the record; a scripted rehearsal on 2026-12-18 proved the mechanics and does not count and a recorded-outcome section
that reads "None. Not held." [`scripts/check-exercise-record.py`](../../scripts/check-exercise-record.py) checks
the outcome. No exercise has been held and no responder has taken part.

**Minimum to count for O20**

1. You, as response owner, run it. A facilitator and an independent observer are optional.
2. Run injects 1, 2, 4 and 5 at least: saturation, provider down, a suspected token leak and execution enabled
   where it must be off. Inject 3 (a blind monitor) and inject 6 (a vulnerability report) are recommended.
3. Record the date in `YYYY-MM-DD`, participants by role, injects run, corrections made to the runbooks and what
   was not exercised, in the plan's last section.
4. `python3 scripts/check-exercise-record.py` must accept the record. It rejects missing fields, secret-looking
   values and an independence claim with no independent observer named by role.
5. Redact tokens, hosts, contacts and participant identities before committing.

**Decisions needed from you**

| # | Decision | Recommendation |
| --- | --- | --- |
| 1 | Date and who plays facilitator | Schedule about 90 minutes; a facilitator other than you makes the injects honest |
| 2 | Backup responder | Name one, or record that none exists as an accepted risk. The runbook currently says an absent owner means no response |
| 3 | Independent observer | Not needed for O20. Invite one only if you want V23 or S17 evidence later, and name them by role |
| 4 | Private reporting contact (O07) | Confirm it is monitored; inject 6 depends on it |

D09 closes with O20. S17 and V23 also wait on O23 and Web's O19.

## 4. O23 drafts

Starting drafts for the reviewer (service terms, assessment agreement, privacy notice and processing terms, and a
brief with the five questions) are prepared **outside every repository**, in a private folder next to the project,
because the requirements say drafts stay private. They are unreviewed working drafts, not legal advice.

## 5. Order I recommend

1. Start the O23 review now, because it gates the most work and takes longest.
2. Approve the O18 baseline and the O20 minimum, which cost one sitting each and need no outside party.
3. Hold the exercise and record it. D09 and O20 then move to acceptance.
4. Leave O18's hosted parts until a deployment is authorized, which O23 must precede.
