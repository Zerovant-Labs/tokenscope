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

## Methodology and service boundaries

TokenScope produces observations about declared checks, run locally against a
pinned runtime. A person turns those observations into an assessment. This
section says which evidence exists, who is responsible for each step and what
the evidence cannot say.

### Supported evidence categories

| Category | Produced by | Supports | Does not support |
| --- | --- | --- | --- |
| Declared-property campaigns | `run`, `replay`, `minimize` and `corpus` against the built-in escrow targets and registered generic targets | Whether a declared invariant held or was violated on the observed state of the explored inputs, with the recorded outcome and applicability. [Format](../../FORMAT.md) | Coverage of the whole input space. Guided generation explores declared prefixes or input-space dimensions. |
| Generic batch checks | `sbf-run` with a declared spec | Observed account fields, declared checks and the findings and SARIF they produce for the declared calls. | Behavior outside the declared calls, accounts and checks. |
| Replay and minimization | `replay --against`, `minimize` | Whether a saved case reproduces its provenance, outcome and violated invariant IDs, and a shorter case with the same finding. | Reproduction on a different binary or provisioning. A mismatch is reported, not interpreted away. |
| Scan observations | `scan` through read-only RPC | Observed loader and upgrade authority metadata, program hashes, account presence and AutoScan fee comparisons for supported layouts. A comparison with no applicable inputs is unscored. | Proof of safe or unsafe behavior. A missing observation is unknown, not zero or false. |
| Provenance records | Saved campaigns and reports | The ELF hash, configuration fingerprint and product revision tied to an observation. | Source-to-deployed binary attestation, which is deferred. [Roadmap](../roadmap.md#original-advanced-items) |

A finding is an invariant violation on observed state. It is not proof of
exploitability. A campaign with zero applicable verdicts supplies execution
evidence only. A missing applicability flag leaves the history unknown.
[Threat model](../threat-model.md#where-results-can-be-wrong)

### Responsibilities

| Role | Responsibility |
| --- | --- |
| Tooling | Executes declared inputs, records observations and reports outcomes. It makes no judgment about intent, severity in context or exploitability. |
| Assessor | Selects the properties and inputs, checks that setup succeeded and that each property applied, interprets the observations, and writes the limits. |
| Reviewer | Confirms the severity rationale, the evidence and the applicability for each finding, and that the report claims no more than the evidence shows. The reviewer is independent of the assessor where possible. |
| Authorizing party | Owns the target, the scope and the correction of any issue. |

### Compatibility observation, human assessment and full audit

These three are different products. Do not describe one as another.

- **Compatibility observation.** What the tool observed about a program in a
  recorded scope: a loader, a hash, a fee comparison, a replayed case. It is
  evidence for a reader to weigh. Scan observations do not certify behavior.
  The scoped compatibility profile that would name a verified disposition is a
  proposed contract and is not available. [PROFILE-1](../planning/contracts.md#profile-1--scoped-compatibility-profile)
- **Human assessment.** A reviewed judgment about named properties of a named
  revision, with its reasoning, limits and uncertainty stated. It uses
  observations as inputs and is the only place a severity rationale is made.
- **Full audit.** A broad review of design, code, economics, operations and
  off-chain components. TokenScope does not provide it and this methodology
  does not claim it.

### Exclusions

The pinned model omits live validator signature verification, consensus,
transaction fee and blockhash handling, and upgrade history. It does not cover
confidential transfers or full TokenMetadata account contents.
[Extension coverage limits](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md#not-supported-no-claim-is-made)

The roadmap records these as deferred or partial: replay across historical
runtimes and upgrade histories, whole-program call graphs, source-to-deployed
binary attestation, enforced compute-regression budgets and distributed
fuzzing. [Roadmap](../roadmap.md#original-advanced-items)

An assessment using this methodology also excludes off-chain components,
front ends, key custody and operations, economic and incentive design, social
engineering and denial of service, unless the scope record names them and a
separate method covers them.

### Uncertainty

State these in every report:

- No finding does not mean safe. It means no declared check failed on the
  explored inputs.
- Coverage has no denominator. Observed locations do not establish how much of
  a program was exercised.
- Results depend on the pinned runtime, the provisioned state and the declared
  properties. A different runtime or state can change them.
- A setup error stops before invariant checks and is not a property result.
- Replay on different bytes or provisioning shows a provenance mismatch.
  Compare the semantic result and the build identity separately.
- Seeds, specs and revisions are recorded so a reader can repeat the run, not
  to imply the run was complete.

### Service boundaries

Assessment work runs on the assessor's own infrastructure with the local CLI.
The product's HTTP provider is a local tool. It is not the delivery channel for
assessment work and no hosted assessment service is enabled. The
[service boundary](../decisions/service-boundary.md) sets what a deployment
beyond the local machine needs, and keeps execution of target code off any
public listener. Customer evidence and findings never pass through a public
deployment.

### Planned, not available

Framework, Scan and Web are under independent development. Nothing below is
part of this methodology until its producer has accepted it and the product
has adopted it. The [contract catalog](../planning/contracts.md) lists each
with its owner.

| Capability | State |
| --- | --- |
| Scoped compatibility profile (PROFILE-1) | Proposed Framework contract. Not available. |
| Property evidence and applicability catalog (PROPERTY-1) | Proposed Framework contract. Not available. |
| Saved-evidence projection and local import (VIEW-1) | The [local boundary decision](../decisions/local-application-boundary.md) exists. Import waits for accepted Framework samples. |
| Customer evidence and engagement service (CUSTOMER-1) | Proposed. Waits for owner policy and the Web service design. |
