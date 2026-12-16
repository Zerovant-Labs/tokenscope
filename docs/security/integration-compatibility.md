# Integration compatibility methodology

How a person decides whether a wallet, custody system or other integration is compatible with a
Token-2022 program and an issuer's policy, within a declared scope. It is a methodology with
synthetic examples. **It certifies nothing, records no assessment of a real deployment and
authorizes no work.** The [assessment methodology](assessment-methodology.md) governs scope,
authorization, evidence handling and review, and all of it applies here.

Planning revision TS-R2-7CB93BB6-P01. Product base `c94da61f4ebaa83d1394c7385aef75da0765e411`.
Framework and fixtures `df4d6e09471a72a64b0621bd55d1bf4a126cff58`, Scan
`ca429554cfc4ffd270457cdb3877fe0850f3baea` ([component manifest](../../integration/components.toml)).

## Contracts this method uses

Framework owns their meaning. This method adds no status and changes no rule.

| Contract | What it supplies | Reference |
| --- | --- | --- |
| Issuer policy profile (X27) | The issuer's declared extension stances, supported binaries and runtimes, required checks, exclusions and validity | [PROFILE-1 specification](https://github.com/Zerovant-Labs/tokenscope-framework/blob/df4d6e09471a72a64b0621bd55d1bf4a126cff58/docs/specifications/compatibility-profile.md#issuer-policy-profiles-x27) |
| PROFILE-1 | The scoped declaration and its disposition | [Specification](https://github.com/Zerovant-Labs/tokenscope-framework/blob/df4d6e09471a72a64b0621bd55d1bf4a126cff58/docs/specifications/compatibility-profile.md) |
| PROPERTY-1 | Which required properties held, were violated, inapplicable, missing or unknown | [Specification](https://github.com/Zerovant-Labs/tokenscope-framework/blob/df4d6e09471a72a64b0621bd55d1bf4a126cff58/docs/specifications/property-evidence.md) |
| Extension inventory and matrix (X25, X26) | What is supported, prohibited, inconclusive or untested on the pinned ELF | [Supported behavior](https://github.com/Zerovant-Labs/tokenscope-framework/blob/df4d6e09471a72a64b0621bd55d1bf4a126cff58/docs/supported-extensions.md) |
| Scoped compatibility report (X28) | A report that binds reviewed X27 and PROFILE-1 bytes to saved evidence | [Scan source](https://github.com/Zerovant-Labs/tokenscope-scan/blob/ca429554cfc4ffd270457cdb3877fe0850f3baea/crates/tokenscope-scan/src/lib.rs) |

### What the product can and cannot do today

- The product's commands (`run`, `replay`, `sbf-run`, `scan`, `view`) **do not attach a PROFILE-1
  declaration or required properties to a run, and none produces a disposition.** `view` and the
  terminal UI display required-property records when a saved campaign already carries them.
- Producing required-property evidence and a disposition means using the Framework and Scan
  libraries at the pinned revisions (`PropertyRequirements::from_profile`,
  `Engine::with_property_requirements`, `Campaign::assess_compatibility_profile`,
  `tokenscope_scan::compatibility_report`). Treat such tooling as part of the assessment: record its
  source and revision, and review it.
- Scan observations (SCAN-V1) and AutoScan scores are separate observations. They supply no
  required-property coverage and no disposition.
- Extension stances in an issuer policy are **not evaluated automatically**. A person checks them.

## Before starting

1. A [scope record](assessment-methodology.md#scope-record-template) exists, the participating
   integration's owner has consented and a reviewer has approved it.
2. The record also names: the integration type, the user flows in scope, the issuer policy bytes
   and their SHA-256, the extensions declared, every program binary by SHA-256, and the runtime.
3. Customer material stays in the approved private system. Only synthetic examples appear here.

## Method

1. **List expected user flows.** For each, state who signs, which accounts move and what the user
   expects to happen, including what should be refused.
2. **Map each flow to properties.** Use exact identities (namespace, property ID, definition
   version). A flow with no property that expresses its expectation is recorded as **untested**, not
   dropped.
3. **Declare the issuer policy** as an X27 profile. Check each extension stance by hand against the
   mint's actual extensions. A required stance with no matching check is an unevidenced declaration.
4. **Look up each extension and combination** in the X25 inventory and X26 matrix:
   - *Supported* covers only the behavior a test exercises.
   - *Accepted* in the matrix means the mint initialized. It says nothing about how transfers, fees,
     hooks or authorities behave together.
   - *Prohibited*, *inconclusive* and *untested* combinations are stated as such in the record.
     Every combination of three or more extensions outside the named sets is untested.
   - Confidential transfers are not supported. No claim is made.
5. **Bind** the policy to the exact target and runtime. A binding failure means the binary or
   runtime is outside the policy: record **unsupported** for that policy.
6. **Produce evidence** in the approved local environment, with requirements attached.
7. **Assess** at a stated time, inside the validity window.
8. **Review.** A reviewer checks setup, applicability, identity mismatches, exclusions and every
   flow, as in [triage and review](finding-review.md), and records the decision. The tool's
   disposition is an input to that decision.

## Dispositions and what may be said

| Disposition | Evidence | May be said |
| --- | --- | --- |
| `verified` | Every required position accounted for, at least one applicable verdict held | "Observed compatible for the listed flows, within this scope" |
| `restricted` | The same, with explicit exclusions | The same sentence, followed by every exclusion |
| `unsupported` | The producer records that it cannot evaluate the scope | "Not supported by this assessment" |
| `untested` | The producer records the scope as not assessed | "Not tested" |
| `inconclusive` | Unresolved evidence or identity, outside validity, or no applicable required verdict | "Not determined", with the reason |
| `failed` | A required position was violated | "An expectation was not met", with the finding and its review |

Only `verified` and `restricted` describe observed compatibility. No disposition says the
integration is safe, audited or certified, and none extends beyond the declared binary, runtime,
policy, scenarios and window. Exploitability needs separate evidence.

## Synthetic worked example

Everything here is invented to show the method. No program, issuer or wallet is being described.

**Declared assumptions.** A synthetic custody wallet holds a synthetic mint with
`TransferFeeConfig` (2%) and `Pausable`. The issuer policy requires the fee, permits pause and
prohibits `PermanentDelegate`. One binary and one runtime version are supported. Single deposits
and withdrawals are in scope. Batch transfers are excluded.

| Flow and expectation | Property | What the evidence showed | Recorded as |
| --- | --- | --- | --- |
| Deposit 1,000: the credit equals the 980 received | `INV-ACCT-001` | Held at every required position | Observed compatible |
| A paused mint refuses the deposit and changes nothing | `INV-PAUSE-001` | Held, rejection expected and observed | Observed compatible |
| Withdrawal never leaves recorded liability above vault assets | `INV-SOLV-001` | Required position has no saved step | Inconclusive: evidence missing |
| Fee change at an epoch boundary | none declared | No property expresses the wallet's expectation | Untested |
| Confidential deposit | none | Outside what the framework supports | Unsupported |
| Batch transfer | none | Excluded by declaration | Restriction, reported with the result |

The overall disposition is **inconclusive**, because a required position is unresolved. The two
held flows do not make the integration compatible. Had every required position held, the result
would be **restricted**, naming the batch exclusion. Had `INV-ACCT-001` been violated, it would be
**failed**, whatever else was missing.

The `PermanentDelegate` stance is checked by hand: the mint's extension list is compared with the
policy, and the comparison and its source are recorded.

## Review record template

Keep completed records private.

```markdown
# Compatibility review <opaque reference>

| Field | Entry |
| --- | --- |
| Scope record | <reference and version> |
| Integration type and flows | <list> |
| Issuer policy profile | <ID, version, SHA-256> |
| PROFILE-1 declaration | <ID, version, SHA-256> |
| Programs, runtime, lock | <SHA-256 values and versions> |
| TokenScope and tooling revisions | <product, components, assessment tooling> |
| Evidence | <artifact SHA-256 values> |
| Extension stances checked by hand | <extension, stance, observed, source> |
| Disposition and assessment time | <tool disposition, time> |
| Untested, unsupported, inconclusive | <each with its reason> |
| Exclusions | <each with its reason> |
| Reviewer decision | <decision, reviewer role, date> |
```

## Status and limits

| Item | State |
| --- | --- |
| This methodology | Drafted. Owner and reviewer acceptance pending. |
| A human-reviewed assessment of a participating integration | **None recorded.** It needs an authorized participant, consent and a reviewer. |
| Product command producing dispositions | Not available. |
| Batch-scope assessment | Declarations validate, but no evaluator exists. |

The method inherits every limit of the
[assessment methodology](assessment-methodology.md#exclusions) and of the pinned runtime.
