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
  The scoped compatibility profile that names a verified disposition is a
  Framework contract at the pinned revision. A declared run reports
  declared-scope satisfaction and campaign disposition. Neither is that
  compatibility disposition, and no product command produces one. [PROFILE-1](../planning/contracts.md#profile-1--scoped-compatibility-profile)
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

### Adopted contracts and what is still planned

The pinned components ([component manifest](../../integration/components.toml))
carry the contracts below. Adopted means the product pins a revision that
contains the work. It does not mean a product command applies it.

| Capability | State |
| --- | --- |
| Scoped compatibility profile (PROFILE-1) | `tokenscope declaration` validates one and `run --declaration` records against it. No product command produces a compatibility disposition: runtime, issuer and target context are not observed. |
| Property evidence and applicability (PROPERTY-1) | `run --declaration` records required properties, with their definition versions, for the two built-in escrow controls. Other runs record none. `view` and the terminal UI display them. |
| Declared scope and campaign disposition | `report --declaration` reports the two separately. Neither is a human assessment. [Format](../../FORMAT.md#required-property-declarations) |
| Saved-evidence projection and local import (VIEW-1) | Available: `tokenscope view` and `tokenscope tui --import`, read-only. [TUI guide](../guides/tui.md) |
| Customer evidence and engagement service (CUSTOMER-1) | Proposed. Waits for owner policy and the Web service design. |

## Engagement methodology

This is the sequence for an authorized engagement. Each step names its
controls and the evidence it leaves. Later procedures that other tasks own are
marked pending and are not described here.

### 1. Scope

Complete and approve a [scope record](#scope-record-template) before any work.
Controls: authority, exact revision and digest, approved environment, listed
activities and the reviewer disposition. Evidence: the approved record, held in
the private system.

### 2. Intake and preparation

- Receive the target artifacts through the channel named in the record.
- Compare each artifact digest with the record. A mismatch is a stop condition.
- Record the product revision, the component pins and the pinned runtime and
  SBF tool versions. Use the [verified toolchain](../toolchain.md).
- Run `tokenscope doctor` in the assessment environment. Treat a failure as a
  stop condition until it is explained.

### 3. Execution controls

- Work only in the permitted activities and environment. Make no live-cluster
  transactions and make read-only RPC requests only for listed clusters and
  program IDs.
- Run target bytecode in a disposable environment with no network and no
  secrets. The product executes target code in-process and does not isolate it.
  The [service boundary](../decisions/service-boundary.md) sets the
  containment a shared service would need.
- Record the seed, spec, configuration and options for every run.
- Keep deliberately faulty fixtures in local tests. Never deploy them.
- Do not use the public hosted scanner or a shared deployment for engagement
  work.

### 4. Evidence handling

- Keep saved campaigns, traces, reports and corpus cases unmodified. They are
  [schema v1](../../FORMAT.md) artifacts.
- Record the SHA-256 of each artifact in an evidence manifest with its run
  options, tool revision and the record it belongs to.
- Hold artifacts, the manifest and reviewer notes in the approved private
  system under the retention in the record.
- Redact before sharing, and record what was redacted. Do not put customer
  evidence, target code or findings in this repository, in public CI or in a
  public code-scanning upload. Public examples use synthetic data only.

### 5. Triage and review

For each result the assessor and reviewer check, in order:

1. Setup succeeded and the run reached its checks.
2. The property was applicable. A pass without an applicable verdict is
   execution evidence only.
3. The case reproduces by replay against the same ELF and spec, and minimizes
   to a shorter case with the same finding.
4. The violation is a defect in the target and not an over-strict property, a
   fixture problem or a provisioning gap. [Threat model](../threat-model.md#where-results-can-be-wrong)
5. The severity rationale is the reviewer's and rests on the evidence. The
   tool's severity bucket is an input to it. Exploitability needs separate
   evidence.

Reports and messages do not say a program is secure, safe, audited or
guaranteed. They state the revision, the properties, the inputs and the limits.

### 6. Report approval

A report names the scope record, target revision and digests, TokenScope
revision, methodology version, properties evaluated, results (held, violated,
inapplicable, unknown and unsupported), limitations, reviewer and report
version. The reviewer approves it before delivery. Secure delivery and
integrity verification are a pending procedure. Until it exists, deliver only
through the channel agreed in the record.

### 7. Remediation and retest

The authorizing party owns every correction. A retest is a new assessment of a
new revision. It needs a new or amended scope record and a new disposition.

- Compare the new run with the saved evidence for the same target and
  configuration. Use `replay --against` only when the ELF and spec match.
  Otherwise report the provenance mismatch and treat the result as new.
- Record one disposition per finding: resolved for the revision and properties
  tested, not reproduced, unresolved or not retested. None of these is a clean
  bill for the program.
- The detailed retest procedure is pending.

### 8. Disclosure

- Findings and the engagement itself are confidential to the authorizing party.
  TokenScope does not disclose them, or the customer's identity, without
  written agreement. A public statement about results needs the customer's
  approval and a reviewer check.
- Do not take an issue found in someone else's program, outside the scope
  record, further than the stop conditions allow. Follow that project's
  disclosure process.
- Vulnerabilities in TokenScope itself follow the [security policy](../../SECURITY.md).
  The confirmed private reporting channel and response owner, and the response
  and disclosure policy, are owner decisions that remain open at this
  revision. This methodology defines no channel beyond the one each scope
  record agrees.

### Records and where they live

| Record | Location |
| --- | --- |
| Completed scope record, agreements and contacts | Approved private system |
| Saved artifacts, evidence manifest and reviewer notes | Approved private system |
| Delivered report | Authorizing party and the approved private system |
| This methodology and the scope template | This repository |
| Redacted policy or acceptance receipts | This repository, once the owner clears them |

### Open decisions and pending procedures

| Item | State |
| --- | --- |
| Terms, privacy and service review | Owner decision with professional review. This document is not legal terms. |
| Private vulnerability reporting channel and response owner | Owner decision, open. |
| Response and disclosure policy | Owner decision, open. |
| Triage, report delivery and retest procedures | Pending. This section sets their requirements only. |
| Customer evidence and engagement service | Proposed. Waits for owner policy and the Web service design. |

## Regression governance (developer releases)

Policy **RG-1**, version 1.0, planning revision TS-R2-7CB93BB6-P01. It governs
what a maintainer needs before calling a TokenScope revision, or a program
revision checked with it, ready for release. It publishes nothing, approves no
release and accepts no risk by itself. A change to any rule below needs a new
policy version and a reviewed change to this document.

### Declare before testing

Before the evidence is produced, the release record names:

1. The exact revision, artifact digests, component pins and runtime.
2. The **required properties** as PROPERTY-1 identities (producer namespace,
   property ID, definition version), with the scope and positions each covers.
3. The saved regression cases that must be replayed.
4. Exclusions, each with a reason.
5. The approver, who is a named person and, where possible, not the author.

Changing the required set after seeing results needs a new record and a stated
reason. The earlier record is kept.

### Required property evidence

Each required position takes exactly one state.
[PROPERTY-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/df4d6e09471a72a64b0621bd55d1bf4a126cff58/docs/specifications/property-evidence.md)

| State | Gate result |
| --- | --- |
| Held, on an applicable check | Satisfies the position. |
| Inapplicable, with an evidenced reason and declared permission to exclude | Satisfies the position. It adds no held check. |
| Violated | **Blocks.** |
| Missing, unknown, redacted or unavailable | **Incomplete. Blocks.** |
| Untested, unsupported or inconclusive | **Incomplete. Blocks.** |

A property is complete only when `held + violated + excluded = required` for a
non-empty declaration. A scope with no applicable held check is not evidence of
anything.

These are never evidence that the gate passed: exit code `0`, a `pass` outcome,
`has_applicable_verdicts: true`, an absent finding, a scan score, a JUnit or
SARIF file, or a green CI run on its own.

### Release acceptance criteria

All of these, for the same revision:

1. Required hosted workflows passed on the exact revision. A skipped, absent or
   pending job is not a pass.
2. Every required position satisfies the table above.
3. Every saved regression case matches its expectation. Setup errors and
   provenance mismatches are failures to produce evidence, not passes.
4. Component pins, lock digest and Web bundle digest match the
   [component manifest](../../integration/components.toml).
5. Each dependency advisory has a recorded disposition with an owner and, for an
   exception, an expiry.
6. Format, command and exit code changes are documented in
   [FORMAT.md](../../FORMAT.md), and older artifacts still read as documented.
7. Open findings are fixed and retested, or listed as residual risk.
8. A rollback is described.

### Incomplete evidence and residual risk

Incomplete evidence blocks. The options are to produce the evidence, narrow the
declared scope through a new record, or ask the approver for an exception.

An exception is written, names the position or criterion, states the residual
risk and who carries it, gives an expiry and the follow-up owner, and is signed
by the approver. A violated required property cannot be excepted under this
policy. Silence, a passed deadline, a merged pull request or an automated job is
not approval. An expired exception blocks again.

### Human approval

The approver records **approved**, **returned** or **rejected**, with the date
and the record version. Approval covers that revision only. Tooling and
assistants may assemble the record. They do not approve it or accept a risk.
Publishing, tagging and visibility changes remain separate owner decisions.

### What the product can check today

| Step | Today |
| --- | --- |
| Replay saved cases | `tokenscope corpus replay --all`, `replay --against`. The [RG-1 cases](rg1-regression-cases.md) name the saved cases for `0.2.0`. |
| Required-property evidence | `tokenscope run --target <escrow> --declaration <file>` records it during execution, for the built-in escrow targets. |
| Strict policy for incomplete passes | `tokenscope report <id> --format junit --junit-policy require-complete-evidence`, with `--declaration` for the declared scope. It is opt-in; `legacy` stays the default. |
| Reading recorded evidence | `tokenscope view`, `tokenscope tui --import`. |

The product records and reports this evidence. It does not decide the gate. An exit code is not the
result: read the declared scope, the campaign disposition and every run that did not pass, and have
the approver decide. [Commands and results](../../FORMAT.md#required-property-declarations). A release that
cannot produce the evidence is incomplete under RG-1.
