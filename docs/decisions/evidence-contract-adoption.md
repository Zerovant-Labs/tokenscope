# D13 · Architectural decisions and evidence contract adoption

This record consolidates the product's architectural decisions for master-18 /
D13 under planning revision TS-R2-7CB93BB6-P01. It lists each decision, the
immutable producer reference it relies on, and what the product has adopted. It
adds no new decision and changes no behavior.

Base: product `main` at `843a1730c68032234f58263f91a3ede4e5f4205e`. Component
pins are unchanged from [`integration/components.toml`](../../integration/components.toml):
Framework and fixtures `23cb3df`, Scan `3a15ee1`, Web `11f9bc5`.

## Reading the status columns

- **Component-level** means a producer repository has merged the work on its
  own default branch. It says nothing about the product.
- **Adopted** means the product pins a revision that contains the work and has
  recorded consumer acceptance. Only M04 changes a pin, one component change at
  a time. No such adoption has happened for anything below marked not adopted.
- A link names an exact revision. A branch name is never a reference.

## Decision index

| Decision | Owner | Record | Status |
| --- | --- | --- | --- |
| A01 · Local application boundary | Master | [local-application-boundary.md](local-application-boundary.md) | Merged in product PR 16. Owner acceptance pending. |
| A05 · Local and hosted service boundary | Master | [service-boundary.md](service-boundary.md) | Merged in product PR 17. Owner acceptance pending. |
| A02 · PROPERTY-1 property evidence contract | Framework | [Framework spec at `33281b7`](https://github.com/Zerovant-Labs/tokenscope-framework/blob/33281b7e5d52af479b2a6c907ebb6e3cbe14187c/docs/specifications/property-evidence.md) | Component-level. Merged in Framework PR 3. Not adopted. |
| A03 · PROFILE-1 compatibility profile | Framework | [Framework spec at `07b7e46`](https://github.com/Zerovant-Labs/tokenscope-framework/blob/07b7e466d457e9f148f09a7badb3b2f355d174fd/docs/specifications/compatibility-profile.md) | Component-level. Merged in Framework PR 6. Not adopted. |

The two product decisions are merged documents. Their HANDOFF-1 and POLICY-1
acceptance receipts are recorded separately. None is recorded here.

## Property contract

**Producer.** Framework owns the meaning of a property evaluation. PROPERTY-1
identifies a property by the tuple producer namespace (`campaign_registry` or
`batch_check`), property ID and definition version. It keeps required,
observed, held, violated, inapplicable and missing evidence distinct. It reads
the legacy `has_applicable_verdicts` flag as follows: `true` means at least one
applicable verdict, `false` means none, and absent means unknown history. Only
a required-property record can establish completeness. [Spec at the merge
revision](https://github.com/Zerovant-Labs/tokenscope-framework/blob/33281b7e5d52af479b2a6c907ebb6e3cbe14187c/docs/specifications/property-evidence.md)

**Compatibility profile.** PROFILE-1 declares a scoped assessment: target and
binary, runtime, issuer policy, required properties, exclusions and validity.
Its dispositions are verified, restricted, unsupported, untested, inconclusive
and failed. Scanner observations alone supply no required-property coverage.
[Spec at the merge revision](https://github.com/Zerovant-Labs/tokenscope-framework/blob/07b7e466d457e9f148f09a7badb3b2f355d174fd/docs/specifications/compatibility-profile.md)

**Product decision.** The product keeps reading and writing ARTIFACT-1,
schema v1, exactly as [FORMAT.md](../../FORMAT.md) documents. It consumes no
PROPERTY-1 or PROFILE-1 record. It makes no completeness, coverage or
compatibility claim from either contract. Both specs let a consumer return to
its existing reader by using the original saved bytes, so adopting them later
needs no data migration.

| Contract | Component-level | Adopted by the product |
| --- | --- | --- |
| PROPERTY-1 v1 | Specified in Framework PR 3. Later Framework PRs 4, 5, 7, 8 and 9 on the same default branch carry related work (required properties and redaction, a projection and sample pack, reporting policy and batch evidence, provenance, portable evidence). This record has not reviewed them. | No. The pin is `23cb3df`, which predates them. |
| PROFILE-1 v1 | Specified and implemented in Framework PR 6. | No. The pinned Scan revision predates it, and no profile is declared for any target. |
| VIEW-1 saved-evidence projection | Related Framework work exists. Its accepted sample pack is what the [local boundary decision](local-application-boundary.md) waits for. | No. Product import is not implemented. |

Adoption order stays as the [contract catalog](../planning/contracts.md) sets
it: an accepted producer receipt, consumer acceptance against checksummed
samples, then M04 for one component change at a time. Every adopted change keeps
the previous pins and digests for a normal revert.

## Application boundary

[A01](local-application-boundary.md) holds. Master owns command selection,
local input and output, presentation and the HTTP provider. Framework owns
artifact types, validation semantics and evidence projections. Viewing saved
evidence parses, projects and renders. It never starts a run, a worker, an RPC
call, a replay or a file write. Those are explicit operations.

[A05](service-boundary.md) holds. `tokenscope serve` is a local tool. No hosted
execution is enabled, `POST /api/sbf-run` stays off any public listener, and
liveness is not readiness.

## Artifact retention

The product keeps no artifact store. Retention is a property of where an
artifact lives.

| Artifact | Retention today |
| --- | --- |
| Saved campaigns, traces, reports and corpus cases | Files the user writes. The product never deletes them. Readers apply the 32 MiB and nesting limits in [FORMAT.md](../../FORMAT.md#limits) and reject an unsupported `schema_version`. |
| Old schema v1 files | Keep their original interpretation. Missing optional fields read as unknown. A newer contract does not rewrite them. |
| Regression corpus cases | Checked-in fixtures in the owning repository. |
| CI archives and review artifacts | GitHub Actions artifacts. The CI archive uses the repository default retention. The closure workflow sets 30 days. They are review artifacts, not releases. [Distribution policy](../distribution-policy.md) |
| Engagement evidence, scope records and findings | The approved private system, under the retention in each scope record. Never this repository or public CI. [Methodology](../security/assessment-methodology.md#4-evidence-handling) |

No retention period is promised to users for local files or for hosted data. A
hosted service needs its own tenant retention policy first, which the customer
boundary owns.

## Runtime version choices

The product verifies against one pinned runtime. A different runtime can change
results, so these are decisions with a recorded owner and evidence, not
defaults.

| Choice | Value | Source |
| --- | --- | --- |
| Rust toolchain | 1.99.0, declared minimum 1.97 | [`rust-toolchain.toml`](../../rust-toolchain.toml), [`Cargo.toml`](../../Cargo.toml) |
| SBF builder and tools | `cargo-build-sbf` 4.5.0, platform-tools v1.58 | [Toolchain](../toolchain.md#prerequisites) |
| SVM and bundled program | Mollusk 0.16.2 with its bundled Token-2022 program | [`Cargo.lock`](../../Cargo.lock) |
| Token-2022 interface | 3.1.2 | [`Cargo.lock`](../../Cargo.lock) |
| Component and fixture revisions | The three pins above, with one Framework identity across Scan and product | [Component updates](../component-updates.md) |

Replay across historical runtimes is deferred. [Roadmap](../roadmap.md#original-advanced-items)
Changing any value is a pin change. It needs the producer's evidence, the
consumer's acceptance and the update procedure, then M04. A planned profile
would record the runtime and its lock digest explicitly. That is a PROFILE-1
capability and is not available.

## Not decided here

- Owner acceptance of A01 and A05, and any HANDOFF-1 acceptance of Framework
  A02 and A03.
- Adoption of any Framework or Scan change, which waits for M04.
- Format adoption (M01, M02) and local import in the TUI.
- Any release candidate, tag or publication.

## HANDOFF-1

Producer `tokenscope:D13` hands this record to the repository lead for
acceptance. M04 is needed only when a composed input changes, and none does
here. Reverting the document withdraws the consolidation without changing
executable behavior.
