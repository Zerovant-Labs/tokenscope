# O23 professional-review package

Planning revision TS-R2-7CB93BB6-P01. The owner approved the O23 operating policy on 2026-12-18 (gate A). **Gate B, a qualified legal and privacy review of the terms,
agreement and notice, is open. Nothing here is legal advice, and no review has happened.** This page lists what a reviewer receives and the questions to put to them.
It claims no approval and changes no policy.

Assemble it with `python3 scripts/assemble-review-package.py OUTDIR [--drafts DIR]` from a clean checkout. The tool copies the files below as committed, adds the
private drafts if given, and pins every file in an evidence manifest the reviewer can verify with `scripts/check-evidence-bundle.py verify`. The output must be outside
the repository because the drafts are confidential.

## Files in the package

Policy and decisions:

- `docs/decisions/o23-operating-policy.md`
- `docs/security/service-terms-requirements.md`
- `docs/security/assessment-methodology.md`
- `docs/security/assessment-catalog.md`
- `docs/security/independent-verification.md`

The engagement workflow and its records:

- `docs/security/engagement-intake.md`
- `docs/security/report-approval.md`
- `docs/security/source-review.md`
- `docs/security/remediation-retest.md`
- `docs/security/finding-review.md`
- `scripts/check-engagement-records.py`

Operations and support:

- `docs/operations/customer-support.md`
- `docs/operations/support-mailbox.md`
- `docs/operations/customer-playbooks.md`
- `docs/operations/incident-response.md`
- `docs/operations/incident-exercise.md`
- `docs/operations/recovery-drill.md`
- `docs/operations/service-access.md`
- `docs/operations/secret-management.md`

Data handling and disclosure:

- `docs/distribution-policy.md`
- `docs/threat-model.md`
- `SECURITY.md`

The private drafts (service terms, assessment agreement, privacy notice and data processing terms, reviewer brief) are not in the repository. They stay in a private folder and are added with `--drafts`.

## Questions for the reviewer

1. **Roles and law.** Which jurisdictions apply to the operator and to a customer? Is the operator a processor, a controller or both for evidence it holds?
2. **Authorization.** Is the written-authorization and customer-owned-program condition enough to protect both sides? What proof of ownership or authority should be kept?
3. **Liability and warranties.** The service gives no certification, guarantee, uptime or response time. Is that clear enough to be enforceable, and what should limit liability?
4. **Confidentiality and retention.** The default is 30 days of evidence after an engagement closes, encrypted and tenant-isolated. Is that adequate, and what override terms are needed?
5. **Breach notification.** What must be notified, to whom and when, and how does that fit the incident-communication playbook, which promises no time?
6. **Subprocessors and storage.** What terms apply once any hosted component, mailbox provider or storage is used? None is in use now.
7. **Vulnerabilities found in a customer's program.** Do the disclosure rules and the agreed-order terms need changes? How do they sit with `SECURITY.md`?
8. **Reports and retests.** Are the human-approval, no-guarantee and retest-authorization terms enough? Is the wording of the limitations adequate?
9. **Publication.** The policy forbids publication or redistribution without written consent. What consent form is needed?
10. **Gaps.** What is missing that a real engagement would need before activation?

## What the package does not contain

No real customer data, secrets, credentials or private keys. No approval by anyone. No claim that the drafts or the policy comply with any law. The synthetic records
in the repository use `ENG-SYN-` references and contain nothing real.
