# Shared interface and handoff catalog

Revision **TS-R2-7CB93BB6-P01**. Existing versions below identify actual contracts at the pinned revisions. Proposed versions name deliverables for producer decisions. A consumer may use labeled mocks during design. Production interpretation waits for an accepted producer handoff and compatible sample.

## HANDOFF-1 · Planning handoff record

Planning format 1. **Ownership** All four repository leads.

Producers retain the exact tested commit and a safe evidence reference. Record producer and consumer qualified IDs, base and accepted SHA, contract/version, changed fields or policy, sample SHA-256, verification URL, caveats, compatibility/rollback and reviewer disposition. A missing required field leaves the consumer waiting.

## ARTIFACT-1 · Persisted campaigns, traces, findings, reports and corpus cases

Existing schema_version 1. **Ownership** Framework owns semantics. Master publishes product FORMAT and exit codes..

Readers check the artifact kind and its schema_version before interpreting the payload. A campaign contains target, seed and ordered RunRecord entries. A run may lack its trace on setup error. Report.runs contains summaries. Absent optional provenance or applicability remains unknown. Campaign and report IDs retain their existing meaning.

## PROPERTY-1 · Property evidence

Proposed v1 under A02/Q04/Q06/Q23. **Ownership** Framework → master and Web.

Identify the producer namespace (campaign registry or batch check), property ID and version, scope, observation reference, expected outcome, recorded outcome and applicability reason. Keep required, observed, held, violated, inapplicable and missing evidence distinguishable. Existing has_applicable_verdicts is optional: true records at least one applicable verdict, false records none, absent records unknown history. Only required-property records can establish completeness.

## VIEW-1 · Saved evidence projection and sample pack

Proposed v1 under Q22/A04/Q21/F01. **Ownership** Framework → master M01/TUI10 and Web W01/WEB05/WEB06.

Use distinct campaign, report and batch input kinds and reference original IDs. Encode exact integer quantities as base-10 strings in the display projection, including values above 2^53−1, with sign, units and scale where applicable. Preserve legacy raw input. Distinguish observed, absent, redacted and unavailable. Generic screens read StepObservation/raw fields. Import performs validation and rendering only. F01 supplies checksummed legacy, missing, exact-amount, campaign, report and batch examples.

## PROFILE-1 · Scoped compatibility profile

Proposed v1 under A03/Q23/X25/X26/X27. **Ownership** Framework → Scan X28 and product/Web consumers.

Key by profile ID/version, target/binary identity, runtime, declared issuer policy, required properties, scope, exclusions and validity. Dispositions are verified, restricted, unsupported, untested, inconclusive or failed. SC01 observations do not certify behavior. Accept X28 only against the accepted profile and property catalog.

## PROVENANCE-1 · Evidence identity and comparison

Proposed v1 under E14/E15/F02. **Ownership** Framework → master release/TUI and Web.

Tie saved observations to target/config/ELF/lock, producer revision, runtime identity, profile <ID,version> and limits. Compare only compatible saved inputs. Report mismatches and unknown identity before interpreting differences. E15 carries checksums and redaction state. F02 comparison cannot trigger replay.

## OBSERVATION-1 · Observed coverage and resource measurements

Proposed v1 under Q14/E17. **Ownership** Framework → TUI15, WEB15 and O11.

Bind observed locations to binary/runtime and include truncation and unavailable flags. No denominator is established. Resource fields include units and collection scope. Master determines external limits and enforcement.

## SCAN-V1 · Scanner report carried by HTTP v1

Existing ScanReport shape. SC01/SC02 document semantics and SC03/SC04 propose fixture set v1.. **Ownership** Scan produces. Master wraps. Web consumes..

Preserve ScanStatus wire strings and null/absent distinctions. ProgramProfile carries loader, optional deployment slot and authority, SHA-256 and observed flags. Account presence and embedded bytecode references are observations. A missing autoscan or score yields unavailable evidence. Preserve returned statuses, limitations and eligible comparison scope. SC03 supplies mock success, unknown and unscored payloads plus a digest manifest. SC04 verifies them.

## HTTP-1 · Existing product HTTP provider and Web consumer

Existing contract v1, unversioned routes. **Ownership** Master serve.rs → Web.

GET / and /index.html return identical HTML. GET /health supplies liveness. GET /api/scan and /api/scan.txt, POST /api/scan and POST /api/sbf-run retain existing shapes. The batch success envelope carries ok, cluster, program_id, output and sarif. OPTIONS returns 204. Keep documented 400/404/405, size limits and local-path restrictions. A future read-only provider change requires master acceptance and a versioned fixture before Web adoption.

## WEB-BUNDLE-1 · Embedded Web bundle

Existing components.toml manifest_version 1. **Ownership** Web → master M04.

Web supplies accepted full revision, dist/web.html, its SHA256SUMS and browser receipt. Master verifies the digest before replacing integration/web/web.html and its sidecar. Consume canonical Web source only in Web.

## COMPOSE-1 · Rust component and fixture composition

Existing components.toml manifest_version 1. **Ownership** Framework → Scan → master. Web is independently pinned..

Master and Scan consume one canonical Framework URL and full revision. Master pins Scan separately. Fixture revision equals Framework revision. Verify composed product lock, fixture manifest hashes and offline embedded UI digest. Every completed adoption has its own receipt.

## CUSTOMER-1 · Customer evidence and metadata boundary

Proposed v1 at A06, contingent on O01/O23/A05. **Ownership** Web owns service and consumer. Master owns policy and operational acceptance..

Define organization, membership, engagement, consent, revision, evidence, review, remediation, subscription and audit references. Scope access, retention, revocation and recovery to the accepted tenant policy. Use synthetic records for shared examples. W02 requires accepted access and lifecycle evidence. Real infrastructure, authorization and customer evidence stay in the approved private system.

## POLICY-1 · Owner policy and operational receipts

Planning handoff format 1. **Ownership** Owner or operating repository → named consumers.

Identify decision owner, scope, approval date, affected version and cleared evidence reference. Product liveness and the Docker smoke cannot satisfy service readiness or tenant-isolation acceptance. Actual disclosure, publication, private access and third-party engagement require the designated owner.

## Interface evidence at the planning baseline

| Boundary | Producer | Consumer and compatibility condition |
| --- | --- | --- |
| Saved evidence | [Model trace](https://github.com/Zerovant-Labs/tokenscope-framework/blob/e3e7ebfea92b641f6022a867dc7e0bd819cb0a27/crates/tokenscope-model/src/trace.rs) and [Report](https://github.com/Zerovant-Labs/tokenscope-framework/blob/e3e7ebfea92b641f6022a867dc7e0bd819cb0a27/crates/tokenscope-report/src/lib.rs) | [Product format](https://github.com/Zerovant-Labs/tokenscope/blob/99339396d79cbbe2601b8a92f0a85b234a34a6ac/FORMAT.md) accepts the documented v1 shapes. Restoring a generic trace requires its recorded generic observations. |
| Scanner | [ScanReport](https://github.com/Zerovant-Labs/tokenscope-scan/blob/52e6d1d44b71eae9c197960a81f383e6d0fdb812/crates/tokenscope-scan/src/lib.rs) and [AutoscanReport](https://github.com/Zerovant-Labs/tokenscope-scan/blob/52e6d1d44b71eae9c197960a81f383e6d0fdb812/crates/tokenscope-scan/src/autoscan.rs) | Preserve returned meaning in HTTP and browser views. A missing optional observation is distinct from zero, false or an empty result. |
| HTTP and embedded UI | [Actual provider contract](https://github.com/Zerovant-Labs/tokenscope/blob/99339396d79cbbe2601b8a92f0a85b234a34a6ac/docs/http-contract.md) | [Web v1 contract](https://github.com/Zerovant-Labs/tokenscope-web/blob/30b4ca1334ba659ae47a0c058b00219bfd1c160a/docs/http-contract-v1.md) and [mock payloads](https://github.com/Zerovant-Labs/tokenscope-web/blob/30b4ca1334ba659ae47a0c058b00219bfd1c160a/tests/http-v1.json) supply baseline shapes. |
| Composition | [Product integration manifest](https://github.com/Zerovant-Labs/tokenscope/blob/99339396d79cbbe2601b8a92f0a85b234a34a6ac/integration/components.toml) | Framework and fixture revision `23cb3df2979ba32e4228f3223f372510533dfd6b`, Scan `3a15ee1763fb1b9deeea8cc3ba98ded84578932b`, Web `11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8`. Web SHA-256 `39b160d8eb7c3f861a011b024ee61e4a2f31334c0c066b56a50b336839268b22`. Main heads and consumption pins have distinct roles. |

## Acceptance sequence

1. Producer proposes semantics and compatibility, runs the approved verification in its own repository during implementation, and hands off an immutable revision and safe sample digest.
2. Consumer checks the sample covers applicable, missing, unsupported, malformed and legacy states relevant to that interface. It records its own acceptance, including integer round trips and absence handling where relevant.
3. The master lead admits the component through M04 once the verified revision, consumer evidence and rollback revision agree. Later incompatible changes require another explicit handoff. Schema versions on old artifacts retain their original interpretation.

The [edge list](dependencies.tsv) gives exact producer and consumer task IDs. Additional integration receipts, such as a generated Web bundle for M04 or operational acceptance after Web W02, are recurring handoffs. They do not add reverse Rust dependencies or change the 340 approved task edges.
