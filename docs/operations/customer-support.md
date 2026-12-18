# Customer communication and support

Planning revision TS-R2-7CB93BB6-P01, O25. **No customer exists.** This publishes how to reach the
project and who is responsible.

| Matter | Channel | Owner |
| --- | --- | --- |
| Product question or bug | [GitHub Issues](https://github.com/Zerovant-Labs/tokenscope/issues), public | Ayush Verma |
| Security vulnerability | Private reporting, per [`SECURITY.md`](../../SECURITY.md) | Ayush Verma |
| Engagement correspondence | A dedicated private mailbox under Zerovant Labs' control, named in each [scope record](../security/assessment-methodology.md#scope-record-template). **It has not been created** ([requirements](support-mailbox.md)) | Response owner |

- Never put customer names, evidence, keys or engagement details in public issues.
- Support is best-effort. No response time, service level or support hours are offered. There is no backup responder.
- No real customer correspondence before the professional review of O23 (gate B).
- The prerelease is for evaluation and is not a supported release.
- Keep engagement correspondence private and under the engagement's retention period.
- Complaints and corrections go to the response owner; a corrected report follows
  [report approval](../security/report-approval.md).

## Private support procedure (internal synthetic)

Applies once an engagement exists. Nothing here promises a response time or support hours, and a person does every step.

1. **Receive** on the private channel named in the [scope record](../security/assessment-methodology.md#scope-record-template).
   If the channel is unnamed or not private, reply that support is unavailable and stop; do not improvise a channel.
2. **Classify** into one of: question about a report, correction request, access or evidence request, suspected incident,
   security report, complaint. A suspected incident goes to [incident response](incident-response.md) and, if it touches
   the customer's material, the [notice playbook](customer-playbooks.md#incident-communication-playbook). A security report
   goes to [`SECURITY.md`](../../SECURITY.md), not here.
3. **Own it.** The response owner owns every request. Record the owner's role, not a person's name, in the record.
4. **Reply privately**, in plain words, saying what is known and what is not. Never include a secret, a key or another
   customer's material, and never promise a time, an outcome or safety.
5. **Corrections** follow [report approval](../security/report-approval.md): a corrected report is a new version a person approves.
6. **Close and keep.** Record the outcome and keep the correspondence only for the engagement's retention period
   (default 30 days after closure, per the [operating policy](../decisions/o23-operating-policy.md)).

`python3 scripts/check-engagement-records.py support FILE.json` checks a support record against these rules, and
`--example support` prints a synthetic one. It approves nothing and sends nothing.

## What is still open

The owner decided on 2026-12-18 that O25 uses a dedicated private mailbox under Zerovant Labs' control. It has not been created, so O25 stays
awaiting acceptance. [Support mailbox](support-mailbox.md) states the requirements and how to record it once it exists. Real customer correspondence
also waits for the professional review of O23.
