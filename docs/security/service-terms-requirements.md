# Service terms, privacy and assessment agreement: requirements for professional review

Planning revision TS-R2-7CB93BB6-P01, O23. **O23 is open for production acceptance. The owner approved an [operating policy](../decisions/o23-operating-policy.md)
on 2026-12-18; no professional has reviewed it, no terms or privacy notice have been written, and nothing here
authorizes a customer agreement or data collection.** It builds on the [assessment methodology](assessment-methodology.md). Drafts under
negotiation and signed agreements stay private, never in any repository.

## Documents the reviewer is asked to produce

| Document | Purpose |
| --- | --- |
| Service terms | Standing conditions for any assessment |
| Assessment agreement | Per engagement; incorporates the approved scope record |
| Privacy notice and data processing terms | What personal and customer data is handled, on what basis |

## Terms requirements

| Ref | Subject | The terms must settle | Product fact to respect |
| --- | --- | --- | --- |
| T1 | Authority and scope | Who may authorize; exact target revision and digests; permitted and prohibited activity; stop conditions; time window; change control | Work outside the written [scope record](assessment-methodology.md#scope-record-template) is out of scope |
| T2 | No live exploitation | No transaction is sent to a live cluster; read-only RPC only where listed | The product executes in a local SVM |
| T3 | Confidentiality | What is confidential, who may see it, duration, legal exceptions | Customer material never enters public repositories or CI |
| T4 | Ownership and publication | Ownership of reports and evidence; customer consent for any publication or reference | Nothing is published without written consent |
| T5 | What a result means | Warranties disclaimed; no certification; limits of liability | A held check is not a safety claim; a finding is not proof of exploitability; excluded positions were not evaluated |
| T6 | Disclosure | Duty and order of notification; third-party program owners; embargo | [Security policy](../../SECURITY.md) |
| T7 | Incidents | Contacts, channel, what triggers notification of the customer | No response time or service level is offered |
| T8 | Delivery, correction, withdrawal | Approval, recipient, integrity check, superseding and withdrawing a report | [Report approval and delivery](report-approval.md) |
| T9 | Remediation and retest | What needs a new authorization; comparable evidence; closure | [Remediation and retest](remediation-retest.md) |
| T10 | Fees and termination | Price basis, cancellation, what is delivered on early termination | No price or rate is set |

## Privacy requirements

| Ref | Data | Requirement |
| --- | --- | --- |
| P1 | Contact data of authorizing party and recipients | State purpose, basis and retention; collect names and work contacts only |
| P2 | Customer source, programs and evidence | Classified confidential; stored where the engagement record says; access limited to named assessor and reviewer |
| P3 | Personal data inside evidence | Not requested. Public on-chain addresses may appear; the terms must say how they are treated |
| P4 | Secrets | Customers must not send private keys, seed phrases or credentials; receipt of one stops work and is reported |
| P5 | Retention and deletion | A period per engagement, deletion or return at its end, and a record that it happened |
| P6 | Sub-processors and transfer | Any hosting or tool that receives customer data is named. **None exists today**: the work is local |
| P7 | Data subject and customer requests | Who answers, and within what legally required time |
| P8 | Breach | Notification duty and contents |

## Questions the reviewer must answer

1. Governing law, jurisdiction and contracting entity.
2. Whether the provider acts as controller or processor for each data class.
3. Required insurance, and whether liability caps are enforceable as proposed.
4. Authority evidence sufficient for a program the customer did not deploy.
5. Export or sanctions screening, if applicable.

## Acceptance

O23 is met only when a qualified reviewer's advice is obtained and the owner records approval of the
resulting terms and privacy notice. An approval recorded earlier on 2026-12-17 without that review
was withdrawn by the owner the same day ("Keep O23 open").
