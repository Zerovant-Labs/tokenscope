# Operational incident and recovery drill (V23)

Planning revision TS-R2-7CB93BB6-P01, task V23: test staff response, backup restore, access revocation and customer
communication. **Synthetic data only, internal. Run on 2026-12-18 by agents and the response owner. It is not independently
reviewed, involved no customer and no second person, and gives no operational evidence for a hosted service.** The owner accepted it on 2026-12-18 for the
synthetic scope on this evidence.

## What was run, by whom

| Part | What happened | Who | Result |
| --- | --- | --- | --- |
| Staff response | The O20 exercise ([outcome](incident-exercise.md)): six injects, containment checked | Response owner alone, AI-assisted guidance | 8 of 8 containment checks passed. Reused, not repeated |
| Backup restore | Web's restore, retention, management, identity and audit suites (42 tests) rerun on Web `main` at `f62e4e4`. Web's own agent then ran a scratch drill: two synthetic organizations, a backup, then a revoked member, withdrawn consent, a closed engagement and an advanced clock, restored three ways | Master agent (the suites) and the Web agent (the scratch drill) | Passed with no new defect (below) |
| Access revocation | A member revoked after the backup stays revoked on a restore with the old ledger; a replaced credential is not usable again; the provider token was rotated and the old one refused in O20 inject 4 | Master and Web agents; response owner (token) | Passed, with the limit below |
| Customer communication | A synthetic customer notice for an exposed evidence token, checked with `scripts/check-engagement-records.py notice` | Master agent drafted; a person did not approve it, and none was sent | The record validates. Nothing was sent, since no customer exists |

## Restore results

The Web agent restored the same older backup three ways: with the old ledger, without it, and with the ledger 31 days later.

- A revoked member could sign in only on the restore **without** the old ledger. That is a documented limit of Web's `recovery.md`,
  not a new defect: without the ledger a later revocation is unknown. Web's PR 33 closes it (below).
- Withdrawn consent stayed revoked in all three (without the ledger every consent is revoked). A new import under it answered `409`.
- An expired stored file stayed absent from export and disk, and its download grant answered `409`, in all three.
- The 30-day default held a closed engagement at day 3 and removed it at day 34, from the same backup.
- Every probe from another organization's owner, member, viewer and staff reviewer against the restored one answered `404`; neither export held the other's identifiers; audit chains verify.

## What it does not show

- No second person took part, so no handover, escalation or backup responder was tested. Having no backup responder is an accepted
  temporary risk for internal operations only.
- Records created after a backup are lost, there is no off-host copy or key rotation, and deleted data stays in older backups for about a day.
- The recovery targets are internal test targets, not commitments, and production objectives are not decided.
- A notice was validated but not approved or delivered by a person; the customer-facing channel does not exist.
- No hosted service was involved.

## Accepted, with these limits

The owner accepted V23 for internal synthetic use on 2026-12-18. The missing-ledger limit above was corrected in Web PR 33 (`d8c9240`): a restore without the old ledger now quarantines every account until a trusted operator confirms the person and reauthorizes them. That fix is agent-verified, not independently reviewed, and the service cannot verify the operator's confirmation. Customer-facing use still waits for the professional review of O23 (gate B).
