# Assessment methodology

This document sets out how TokenScope evidence is used in a security
assessment. It starts with the scope and rules of engagement that must exist
before any assessment, then states what the evidence supports and where human
review begins. It is a methodology and a template. It is not a contract, legal
terms or an offer of service, and it authorizes no engagement. The service,
privacy and assessment terms need a separate professional review, which is an
owner decision outside this repository.

Planning revision TS-R2-7CB93BB6-P01. Product base
`8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533`.

## Authorized scope and rules of engagement

No assessment begins until a written scope record exists, the authorizing
party has agreed to it and a staff reviewer has approved it. The record names
an exact target revision. Work outside the record is out of scope even when the
tool can do it.

### Rules

1. **Authority first.** The authorizing party must be entitled to permit
   testing of the target. Record the basis for that authority.
2. **Exact target.** Identify the target by revision and artifact digest, not by
   name alone. A different revision needs a new or amended record.
3. **Approved environment only.** Run campaigns and batches in the assessor's
   own local environment against the artifacts named in the record. Do not
   send transactions to a live cluster. Read-only RPC is allowed only when the
   record lists the cluster and the program IDs.
4. **Listed activities only.** Anything the record does not permit is
   prohibited. The template lists the activities the product can perform so
   that each is permitted or refused on purpose.
5. **Stop on a stop condition.** The assessor pauses and escalates as soon as
   one of the conditions below occurs.
6. **Private records stay private.** Completed records, agreements, contacts
   and customer material live in the approved private system. This repository
   holds only the template and redacted policy or acceptance receipts.

### Scope record template

Copy the block below for each engagement. Replace each placeholder in the
approved private system. Do not commit a completed record here.

```markdown
# Scope record <engagement reference>

| Field | Entry |
| --- | --- |
| Engagement reference | <opaque identifier; no customer name in public material> |
| Record version and date | <version, date> |
| Authorizing party and authority | <role, and the basis for authority over the target> |
| Target program | <program ID or IDs, cluster, loader> |
| Target revision | <source revision> |
| Artifact digest | <SHA-256 of each ELF under test> |
| Dependencies and companions | <programs reached by CPI that are in or out of scope> |
| Approved environment | <assessor-controlled local environment; no live-cluster transactions> |
| Read-only RPC | <none, or the clusters and program IDs that may be read> |
| TokenScope revision | <product revision and component pins used> |
| Runtime and toolchain | <pinned runtime and SBF tool versions> |
| Permitted activities | <campaigns, generic batches, replay, minimization, scan: each listed or struck> |
| Prohibited activities | <everything not listed, plus named exclusions> |
| Property scope | <properties and checks to evaluate, and the reason for each> |
| Exclusions | <behavior and components not assessed> |
| Data handling | <where artifacts live, retention, redaction before sharing> |
| Time window | <start, end> |
| Contacts and escalation | <roles and the agreed channel; no personal data here> |
| Stop conditions | <the defaults below, and any additions> |
| Reviewer disposition | <disposition, reviewer role, date, revision of record> |
| Disclosure terms | <who may learn of findings and when> |
```

### Stop conditions

Pause the work, preserve the saved artifacts and escalate through the agreed
channel when any of the following happens:

- The scope, the authority or the target revision is unclear or no longer
  matches the record.
- The artifact digest of the target differs from the record.
- A request or finding would take the work outside the permitted activities or
  environment.
- An effect appears outside the assessor's local environment.
- The evidence suggests an actively exploitable issue that affects people other
  than the authorizing party, for example funds at risk on a live program. Use
  the escalation and disclosure path in the record and do not publish.
- The work turns up credentials, keys or personal data that the record does not
  cover. Do not copy them. Report their presence through the agreed channel.
- Setup errors or missing applicability evidence make the results unreliable for
  the stated purpose.
- The authorization is withdrawn or expires.
- No reviewer is available to make a decision that the record requires.

### Reviewer disposition

A staff reviewer decides before work starts and again when the scope changes.
Where possible the reviewer is not the assessor. The record carries one of
these dispositions with the reviewer's role, the date and the revision of the
record that was reviewed.

| Disposition | Meaning |
| --- | --- |
| Approved | Work may start within the record as written. |
| Approved with conditions | Work may start once each listed condition is met and noted. |
| Returned for changes | The record is incomplete or unclear. No work starts. |
| Rejected | The engagement is declined. No work starts. |

An approval covers the recorded revision and window only. A new revision, a
wider environment or an added activity needs a new disposition.
