# First pilot: onboarding and assessment workflow

Status: **draft for the first consenting Solana protocol partner. No partner exists, no agreement is signed and no real
engagement is accepted.** The rules-of-engagement and consent text below is a draft for the professional review of
[O23](service-terms-requirements.md). It is not legal advice and not an agreement. Everything else here is a pointer to
records that already exist, in the order a pilot uses them.

## What a pilot is

One protocol partner who owns the program and agrees in writing, one scoped assessment of one pinned program build, run
locally on the partner's supplied binary or on a binary pinned by digest, with a reviewed report and a retest. No live
transactions, no testing of systems the partner does not control, no secrets supplied.

## Workflow, using existing records

1. Enquiry and authority: [intake](engagement-intake.md). A request for unauthorized or live testing stops here.
2. Terms: the agreement from the O23 review. Until it is recorded, pilot work stays synthetic.
3. Scope: the [scope record](assessment-methodology.md#scope-record-template), pinned by program digest, with unassessed extensions listed.
4. Claims: what the tool may and may not say is in Framework's `docs/pilot-claims.md` (confidential amounts are unobservable and never reported as held).
5. Assessment: [methodology](assessment-methodology.md) and the [catalog](assessment-catalog.md); evidence bundles per finding.
6. Review: [finding review](finding-review.md) by someone other than the assessor, then [report approval](report-approval.md).
7. Remediation and retest: [retest](remediation-retest.md), with a second report version.
8. Closure and withdrawal: evidence deleted within 30 days unless the reviewed terms say otherwise; the partner can withdraw consent at any time.

The whole sequence has a synthetic rehearsal: `python3 scripts/engagement-lifecycle.py` checks the records across stages.
Record checks: `python3 scripts/check-engagement-records.py KIND FILE.json`.

## What the partner provides, and what they never provide

Provides: written authority over the program, the program ID or binary with its SHA-256, the source revision if shared,
the properties they want checked, a contact and a time window, and their data-handling expectations.
Never provides: private keys, seed phrases, API credentials, production access or customer data. Any of these stops intake.

## Draft rules of engagement and consent (for professional review)

The partner confirms, in writing, before any work starts:
- They own or are authorized to authorize testing of the named program, and the digest in the scope record is the build under test.
- Work runs locally on the supplied or pinned binary. TokenScope sends no transactions and touches no network the partner does not control. Read-only RPC is used only where the scope record says so.
- Findings, evidence and the report are private to the partner and the assessor. Nothing is published, named or shared without the partner's separate written consent.
- Evidence is encrypted at rest, kept apart from other engagements, and deleted within 30 days of closure unless the reviewed terms say otherwise.
- The report states its limits: what was and was not assessed, the runtime and extensions covered, and that a clean result is not a guarantee of security.
- The partner may withdraw consent at any time. Withdrawal stops work, and evidence is handled as the withdrawal record states.
- No payment, warranty or liability term is set here. Those belong to the reviewed agreement.

## Genuinely missing before a real partner

The reviewed agreement and privacy terms (O23 gate B), a response mailbox that actually exists (O25), a production host and
certificate if the partner uses the hosted workspace, and a real partner who has consented. None can be supplied by the
engineering side.
