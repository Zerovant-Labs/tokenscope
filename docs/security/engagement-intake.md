# Customer onboarding, authorization and intake

Planning revision TS-R2-7CB93BB6-P01, O02. **Prepared, not accepted: no customer is onboarded and
no engagement is accepted until [O23](service-terms-requirements.md) terms are approved.** The
records below use synthetic values. Real records are private.

## Workflow

| Step | Done by | Output | Stops here if |
| --- | --- | --- | --- |
| 1 Enquiry | Response owner | Opaque engagement reference | The request is for unauthorized or live testing |
| 2 Terms | Authorizing party | Signed agreement (private) | Terms are not approved or not signed |
| 3 Authority | Assessor | Evidence of authority over the target | Authority cannot be shown |
| 4 Intake | Both | Intake record below | A required field is missing |
| 5 Scope | Assessor | [Scope record](assessment-methodology.md#scope-record-template) | The target cannot be pinned by digest |
| 6 Decision | Reviewer, not the assessor | Approved, approved with conditions, returned or rejected | Not approved |
| 7 Start | Assessor | Start note naming the record version | A condition is open or the window has not begun |

## Intake fields

| Field | Required | Acceptance criterion |
| --- | --- | --- |
| Engagement reference | Yes | Opaque; no customer name in public material |
| Authorizing role and basis | Yes | Upgrade authority, deployer, or written authority from the owner |
| Program ID, cluster, loader | Yes | Matches what read-only RPC reports, or a supplied binary |
| Source revision and ELF SHA-256 | Yes | The digest matches the binary under test |
| Companion programs and dependencies | Yes | Each marked in or out of scope |
| Token extensions and configuration used | Yes | Each is in the supported matrix or listed as unassessed |
| Properties wanted | Yes | Each maps to a defined check or is listed as manual |
| Time window and contacts | Yes | Roles and agreed channel |
| Data handling and retention | Yes | Meets P1 to P5 of the requirements |
| Secrets supplied | Must be none | Any key or credential stops intake and is reported |

## Review criteria

Accept only if every required field passes, the target is pinned, the authority is evidenced, the
work is within the product's [stated boundaries](assessment-methodology.md#service-boundaries), and
the reviewer is not the assessor. Otherwise return with the failing fields.

## Synthetic example

| Field | Entry |
| --- | --- |
| Engagement reference | `ENG-SYN-0001` |
| Authorizing role and basis | Deployer of a synthetic escrow built for this example |
| Target | `demo-escrow-corrected`, local binary, no cluster |
| ELF SHA-256 | `ab852f66af893c8b201d1f6b20298d782e46fb84fe7a6e72068743131df1e71d` |
| Properties | The six core invariants |
| Data handling | Local machine; deleted 30 days after closure |
| Decision | Example only. **Not an engagement; no approval was given.** |
