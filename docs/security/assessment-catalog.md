# Assessment catalog

The kinds of work TokenScope evidence can support, what each delivers, what it excludes and how
effort is estimated. **This is a catalog draft, not an offer, a price list or a contract.** Nothing
here is on sale until the owner accepts it and the open items below are decided. The
[assessment methodology](assessment-methodology.md) governs authorization, execution, evidence,
review and disclosure for every entry.

Planning revision TS-R2-7CB93BB6-P01. Product base `c94da61f4ebaa83d1394c7385aef75da0765e411`.

## Readiness at a glance

*Implemented* means the product or a pinned component does that technical part today.
*Needs operational acceptance* means the service around it cannot yet be delivered as described.

| Service | Technical capability | Service readiness |
| --- | --- | --- |
| Regression verification | Implemented: `run`, `replay --against`, `corpus replay`, saved comparison in the Framework | Needs operational acceptance: delivery procedure and terms |
| Compatibility assessment | Partly implemented: contracts and libraries exist, **no product command produces a disposition** | Needs operational acceptance: reviewed tooling, an authorized pilot and terms |
| Human-led review | Implemented inputs only: findings, saved evidence, review procedure | Needs operational acceptance: named reviewers, reporting channel, delivery and terms |
| Monitoring | Not implemented as a service. Scan can compare two saved metadata observations as a library function | **Not offered** |

## Services

### Regression verification

Re-run a declared set of cases against a new revision of the same program and report what changed.

- **Supported scope:** the built-in escrow targets and registered generic targets, with declared
  checks and saved cases, in the assessor's local environment.
- **Deliverables:** the saved campaigns, per-case outcome and provenance comparison, violated
  invariant IDs, unresolved and setup-error cases listed separately, and the stated limits.
- **Excluded:** new properties not agreed in the scope record, behavior outside the declared cases,
  correction of any issue, and release approval.

### Compatibility assessment

A reviewed judgment about whether listed integration flows behave as expected with a mint and issuer
policy, following the [integration compatibility methodology](integration-compatibility.md).

- **Supported scope:** campaign-scope PROFILE-1 declarations on the pinned runtime, single
  binaries named by SHA-256, and extension behavior the pinned inventory supports.
- **Deliverables:** the declarations and their digests, saved evidence, a flow-by-flow table with
  untested, unsupported and inconclusive entries, the disposition with exclusions, and the
  reviewer's decision.
- **Excluded:** certification, batch-scope dispositions, confidential transfers, live-cluster
  transactions, wallet or front-end code, key custody and operations.

### Human-led review

A person judges named properties of a named revision, using tool observations as inputs.

- **Supported scope:** what the scope record names. Methods beyond the tool are listed there.
- **Deliverables:** the report described in
  [report approval](assessment-methodology.md#6-report-approval), with each finding's severity
  rationale and uncertainty, and [retest](remediation-retest.md) dispositions when retested.
- **Excluded:** a full audit, a statement that the program is safe, economic design, off-chain
  systems and anything the record does not name.

### Monitoring

Not offered. No hosted service watches programs, and no alerting, retention or on-call process
exists. A saved metadata comparison says only what differs between two observations someone
collected. Offering monitoring needs an accepted service design, an operator, a retention policy
and tenant boundaries first.

## Excluded from every service

Exploitation of live systems, transactions on a live cluster, targets without recorded authority,
denial of service, social engineering, guarantees of security or compliance, and source-to-deployed
binary attestation. [Methodology exclusions](assessment-methodology.md#exclusions)

## Quotation by effort

Quotes are estimated from the work in the agreed scope record. **No rates, prices, turnaround
times or customer results are stated here**, and none should be inferred. Rates and terms are owner
decisions.

### Estimate

Estimate each item in person-days, from the scope record, before quoting:

| Item | What drives it |
| --- | --- |
| Scope and authorization | Number of targets and parties, clarity of authority |
| Intake and environment | Number of binaries and companion programs, whether fixtures or specs exist |
| Property design | Number of flows and properties, how many need new generic checks |
| Execution and reproduction | Number of cases, replay and minimization of each finding |
| Triage and review | Number of observations, and independent reviewer time |
| Reporting and delivery | Report audiences, redaction needs |
| Retest | Number of corrected findings, whether evidence stays comparable |

```text
effort = scope + intake + properties + execution + triage + reporting
review = independent reviewer days, quoted separately and never zero
quote  = (effort + review) × agreed rate + stated contingency
```

A quote states the estimate per item, the assumptions, the contingency and what triggers a new
estimate: a new revision, an added target or property, a failed intake or a stop condition.
Tool run time is not effort and is not a measure of thoroughness.

## Open items before anything is offered

| Item | Owner decision |
| --- | --- |
| Acceptance of this catalog and of the methodology | Open |
| Terms, privacy and service review by a qualified professional | Open |
| Private vulnerability reporting channel, response owner and disclosure policy | Open |
| Report delivery and integrity procedure | Open |
| Rates and contingency policy | Open |
| An authorized pilot accepted end to end | Open |
