# tokenscope execution plan

Planning revision `TS-R2-7CB93BB6-P01` · 99 owned IDs · 34 proposed batches. [Verified source tree](https://github.com/Zerovant-Labs/tokenscope/tree/99339396d79cbbe2601b8a92f0a85b234a34a6ac).

Own CLI/TUI and the HTTP provider in `crates/tokenscope-cli/src/serve.rs`. M04 alone adopts the Framework and Scan selectors, product lock, fixture manifests and generated Web bytes. M02 owns product FORMAT. For private operations, the public file claim covers a redacted policy or acceptance receipt. The owner selects actual private destinations. The C06 workflow belongs inside that approved private boundary.

Use the repository planning index for the authoritative master register and operator runbook. Each card has one writer. The lead dispatches at most two first-level component workers across the entire project. Within a repository serialize active write claims. Batch numbers identify packets; prerequisites and owner decisions control release of each card.

## Interfaces and acceptance

**ARTIFACT-1 · Persisted campaigns, traces, findings, reports and corpus cases** (Existing schema_version 1). Readers check the artifact kind and its schema_version before interpreting the payload. A campaign contains target, seed and ordered RunRecord entries. A run may lack its trace on setup error. Report.runs contains summaries. Absent optional provenance or applicability remains unknown. Campaign and report IDs retain their existing meaning.

**PROPERTY-1 · Property evidence** (Proposed v1 under A02/Q04/Q06/Q23). Identify the producer namespace (campaign registry or batch check), property ID and version, scope, observation reference, expected outcome, recorded outcome and applicability reason. Keep required, observed, held, violated, inapplicable and missing evidence distinguishable. Existing has_applicable_verdicts is optional: true records at least one applicable verdict, false records none, absent records unknown history. Only required-property records can establish completeness.

**VIEW-1 · Saved evidence projection and sample pack** (Proposed v1 under Q22/A04/Q21/F01). Use distinct campaign, report and batch input kinds and reference original IDs. Encode exact integer quantities as base-10 strings in the display projection, including values above 2^53−1, with sign, units and scale where applicable. Preserve legacy raw input. Distinguish observed, absent, redacted and unavailable. Generic screens read StepObservation/raw fields. Import performs validation and rendering only. F01 supplies checksummed legacy, missing, exact-amount, campaign, report and batch examples.

**PROFILE-1 · Scoped compatibility profile** (Proposed v1 under A03/Q23/X25/X26/X27). Key by profile ID/version, target/binary identity, runtime, declared issuer policy, required properties, scope, exclusions and validity. Dispositions are verified, restricted, unsupported, untested, inconclusive or failed. SC01 observations do not certify behavior. Accept X28 only against the accepted profile and property catalog.

**PROVENANCE-1 · Evidence identity and comparison** (Proposed v1 under E14/E15/F02). Tie saved observations to target/config/ELF/lock, producer revision, runtime identity, profile <ID,version> and limits. Compare only compatible saved inputs. Report mismatches and unknown identity before interpreting differences. E15 carries checksums and redaction state. F02 comparison cannot trigger replay.

**OBSERVATION-1 · Observed coverage and resource measurements** (Proposed v1 under Q14/E17). Bind observed locations to binary/runtime and include truncation and unavailable flags. No denominator is established. Resource fields include units and collection scope. Master determines external limits and enforcement.

**SCAN-V1 · Scanner report carried by HTTP v1** (Existing ScanReport shape. SC01/SC02 document semantics and SC03/SC04 propose fixture set v1.). Preserve ScanStatus wire strings and null/absent distinctions. ProgramProfile carries loader, optional deployment slot and authority, SHA-256 and observed flags. Account presence and embedded bytecode references are observations. A missing autoscan or score yields unavailable evidence. Preserve returned statuses, limitations and eligible comparison scope. SC03 supplies mock success, unknown and unscored payloads plus a digest manifest. SC04 verifies them.

**HTTP-1 · Existing product HTTP provider and Web consumer** (Existing contract v1, unversioned routes). GET / and /index.html return identical HTML. GET /health supplies liveness. GET /api/scan and /api/scan.txt, POST /api/scan and POST /api/sbf-run retain existing shapes. The batch success envelope carries ok, cluster, program_id, output and sarif. OPTIONS returns 204. Keep documented 400/404/405, size limits and local-path restrictions. A future read-only provider change requires master acceptance and a versioned fixture before Web adoption.

**WEB-BUNDLE-1 · Embedded Web bundle** (Existing components.toml manifest_version 1). Web supplies accepted full revision, dist/web.html, its SHA256SUMS and browser receipt. Master verifies the digest before replacing integration/web/web.html and its sidecar. Consume canonical Web source only in Web.

**COMPOSE-1 · Rust component and fixture composition** (Existing components.toml manifest_version 1). Master and Scan consume one canonical Framework URL and full revision. Master pins Scan separately. Fixture revision equals Framework revision. Verify composed product lock, fixture manifest hashes and offline embedded UI digest. Every completed adoption has its own receipt.

**CUSTOMER-1 · Customer evidence and metadata boundary** (Proposed v1 at A06, contingent on O01/O23/A05). Define organization, membership, engagement, consent, revision, evidence, review, remediation, subscription and audit references. Scope access, retention, revocation and recovery to the accepted tenant policy. Use synthetic records for shared examples. W02 requires accepted access and lifecycle evidence. Real infrastructure, authorization and customer evidence stay in the approved private system.

**POLICY-1 · Owner policy and operational receipts** (Planning handoff format 1). Identify decision owner, scope, approval date, affected version and cleared evidence reference. Product liveness and the Docker smoke cannot satisfy service readiness or tenant-isolation acceptance. Actual disclosure, publication, private access and third-party engagement require the designated owner.

Use HANDOFF-1 for each producer receipt: qualified producer and consumer IDs, old and accepted revision, interface version, changed semantics, approved sample digest, verification URL, limits, compatibility/rollback, and reviewer. Each downstream card below lists its exact prerequisites. Review-only items receive no implementation assignment.

## Execution packets

### master-01 · Local application boundary

Assigned writer: **master-coordination**. Queue: A01. Accept and release each deliverable independently.

#### A01 · Shared local application boundary

P0 · architecture · master-coordination. Original checklist assessment: PENDING / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/decisions/local-application-boundary.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`, `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/driver.rs`

**Accept when** Deliver the local boundary decision. Map existing CLI/TUI entry points, artifact validation, projection ownership and side effects. Identify the F01/M01 wait for new evidence.

**Handoff** HANDOFF-1 → `tokenscope:M01`, `tokenscope:E10`, `tokenscope:TUI09`, `tokenscope:TUI10`, `tokenscope:TUI12`, `tokenscope:D13`.

### master-02 · Provider and deployment boundary

Assigned writer: **master-provider**. Queue: A05. Accept and release each deliverable independently.

#### A05 · Local vs hosted service boundary

P0 · architecture · master-provider. Original checklist assessment: PENDING / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/decisions/service-boundary.md` (proposed), `docs/threat-model.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Master owns deployment policy and existing lightweight HTTP provider boundary; protect/disable execution-facing functionality in public deployment. Document liveness vs readiness, authorization and containment requirements. No hosted execution enabled by this backlog.

**Handoff** POLICY-1 → `tokenscope:M03`, `tokenscope:O10`, `tokenscope:O11`, `tokenscope:O12`, `tokenscope:O13`, `tokenscope:O14`, `tokenscope:O18`, `tokenscope:D09`, `tokenscope:D13`, `tokenscope-web:A06`, `tokenscope-web:WEB23`.

### master-03 · Scope and assessment methodology

Assigned writer: **master-operations**. Queue: O01 → O03 → D08. Accept and release each deliverable independently.

#### O01 · Authorized scope and rules of engagement

P0 · operational acceptance · master-operations. Original checklist assessment: PENDING / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/security/assessment-methodology.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Provide a reviewed scope template covering revision, approved environment, authorization, stop conditions and reviewer disposition. Keep completed agreements in the approved private system.

**Handoff** POLICY-1 → `tokenscope:S07`, `tokenscope:S09`, `tokenscope:S16`, `tokenscope:O02`, `tokenscope:O04`, `tokenscope:O06`, `tokenscope:V21`, `tokenscope:D08`, `tokenscope-web:A06`.

#### O03 · Methodology and service boundaries

P0 · operational acceptance · master-operations. Original checklist assessment: PARTIAL / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/security/assessment-methodology.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Publish supported evidence categories, review responsibilities, exclusions and uncertainty. Distinguish compatibility observations from a human assessment.

**Handoff** POLICY-1 → `tokenscope:S07`, `tokenscope:S09`, `tokenscope:S15`, `tokenscope:O24`, `tokenscope:D08`, `tokenscope-web:WEB02`.

#### D08 · Company assessment methodology

P0 · documentation · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O03`, `tokenscope:O01`

**Write claim** `docs/security/assessment-methodology.md` (proposed), `docs/README.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Proposed `docs/security/assessment-methodology.md`; engagement scope, controls, evidence, review, retest and disclosure.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-04 · Release evidence refresh

Assigned writer: **master-release**. Queue: R07 → D02. Accept and release each deliverable independently.

#### R07 · Current release handoff

P0 · delivery · master-release. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:C01`

**Write claim** `docs/release-candidate.md`, `docs/roadmap.md`, `docs/development-status.md`, `README.md`, `SECURITY.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Refresh the release handoff against the selected candidate and recorded baseline. Distinguish local verification, hosted success and actual publication.

**Handoff** POLICY-1 → `tokenscope:R05`, `tokenscope:D02`, `tokenscope-web:WEB02`.

#### D02 · Current release evidence

P0 · documentation · master-release. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:R07`

**Write claim** `docs/release-candidate.md`, `docs/development-status.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** `docs/release-candidate.md`, `docs/roadmap.md`, `README.md`, `docs/development-status.md`, `SECURITY.md`; current hosted success and audit qualification.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-05 · Supported platforms and independent installation

Assigned writer: **master-release**. Queue: R14 → R04 → R19 → V11. Accept and release each deliverable independently.

#### R14 · Supported platform policy

P1 · delivery · master-release. Original checklist assessment: PENDING / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/toolchain.md`, `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** List each supported OS/architecture with exact install evidence. Mark unverified platforms explicitly.

**Handoff** HANDOFF-1 → `tokenscope:R19`, `tokenscope:V11`.

#### R04 · Final macOS archive

P0 · delivery · master-release. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:C01`

**Write claim** `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** For the selected final release revision, record macOS arm64 archive SHA-256, unpacked checksums and doctor output. The migration archive is baseline evidence.

**Handoff** HANDOFF-1 → `tokenscope:R05`, `tokenscope:R19`, `tokenscope:V11`.

#### R19 · Clean-machine onboarding

P1 · delivery · master-release. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:R04`, `tokenscope:R14`

**Write claim** `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Verify an independent installation of the approved archive in a clean environment, run the documented local control, read its report and record the OS and limitations.

**Handoff** HANDOFF-1 → `tokenscope:V11`.

#### V11 · Final OS and install verification

P0 · verification · master-release. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:R04`, `tokenscope:R14`, `tokenscope:R19`

**Write claim** `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Final Linux/macOS release revision, clean machine, checksums and doctor; other OS only when declared supported.

**Handoff** HANDOFF-1 → `tokenscope:R05`.

### master-06 · Product support policy

Assigned writer: **master-release**. Queue: R16. Accept and release each deliverable independently.

#### R16 · Release version/support policy

P1 · delivery · master-release. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:C01`

**Write claim** `docs/component-updates.md`, `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Link the merged component update policy. Record the owner-selected product support window, compatibility guarantees and update procedure. R05 owns actual release publication.

**Handoff** HANDOFF-1 → `tokenscope:D12`.

### master-07 · Public build path

Assigned writer: **master-release**. Queue: C04. Accept and release each deliverable independently.

#### C04 · Separate public CI from private component access

P0 · delivery · master-release. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:C01`, `tokenscope:C02`

**Write claim** `.github/workflows/ci.yml`, `.github/workflows/post-migration.yml`, `Dockerfile`, `scripts/package-evaluation.py`, `scripts/test-evaluation.py`, `docs/distribution-policy.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Master must make public verification use approved frozen public input, not private Git fetch or credentials. Keep snapshot build identity and documentation explicit; test clean anonymous path, including any public Docker build claim.

**Handoff** POLICY-1 → `tokenscope:R20`, `tokenscope:C07`.

### master-08 · Private rehearsal and artifact policy

Assigned writer: **master-release**. Queue: C06 → R20. Accept and release each deliverable independently.

#### C06 · Implement and verify private integration rehearsal

P0 · delivery · master-release. Original checklist assessment: BLOCKED / WAIT.

**Prerequisites** `tokenscope:C05`, `tokenscope:C01`

**Write claim** `docs/distribution-policy.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Obtain C05 authorization, carry out the private rehearsal in the selected environment and pass a redacted receipt to master. Verify exact pins, permitted and denied access, credential cleanup, isolated build and artifact access.

**Handoff** POLICY-1 → `tokenscope:R20`, `tokenscope:C07`.

#### R20 · Private artifact/release policy

P0 · delivery · master-release. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:C01`, `tokenscope:C04`, `tokenscope:C06`

**Write claim** `docs/distribution-policy.md`, `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Describe artifact audiences and retention using C04 and C06 receipts. Confirm public export contains only cleared inputs. PR #14 supplies the exporter and private pipeline design.

**Handoff** HANDOFF-1 → `tokenscope:R05`.

### master-09 · Evaluation demonstration inputs

Assigned writer: **master-release**. Queue: C09. Accept and release each deliverable independently.

#### C09 · Offline evaluation demonstration package

P1 · delivery · master-release. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:C02`, `tokenscope:C01`

**Write claim** `scripts/package-evaluation.py`, `scripts/test-evaluation.py`, `docs/toolchain.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Select only owner-cleared demonstration inputs. Verify checksums and the documented local demonstration from the public package. The closure build already proves offline host compilation.

**Handoff** POLICY-1 → repository lead for acceptance and M04 when a composed input changes.

### master-10 · Supply-chain evidence and governance

Assigned writer: **master-release**. Queue: R15 → O21. Accept and release each deliverable independently.

#### R15 · Build supply-chain evidence

P1 · delivery · master-release. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope-framework:E14`

**Write claim** `scripts/package-release.py`, `.github/workflows/ci.yml`, `docs/release-candidate.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** SBOM, build provenance, release signing/attestation, pinned dependencies and independent checksum verification.

**Handoff** PROVENANCE-1 → `tokenscope:O21`.

#### O21 · Dependency and supply-chain governance

P0 · operational acceptance · master-release. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:R15`, `tokenscope-framework:R12`, `tokenscope-framework:R13`, `tokenscope-scan:SC05`

**Write claim** `docs/dependency-review.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing audit evidence; complete R08–R15, periodic review and policy expiration for exceptions.

**Handoff** POLICY-1 → repository lead for acceptance and M04 when a composed input changes.

### master-11 · Intake and support

Assigned writer: **master-operations**. Queue: O02 → O25. Accept and release each deliverable independently.

#### O02 · Customer onboarding

P0 · operational acceptance · master-operations. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O23`

**Write claim** `docs/security/engagement-intake.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Define agreed intake fields and review criteria for accepting a scoped engagement. Use synthetic examples in documentation.

**Handoff** POLICY-1 → `tokenscope:O25`.

#### O25 · Customer communication and support

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O02`, `tokenscope:O07`

**Write claim** `docs/operations/customer-support.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Publish a support channel and ownership policy after intake and disclosure paths are accepted. Keep customer correspondence private.

**Handoff** POLICY-1 → `tokenscope:O27`.

### master-12 · Review, remediation and delivery

Assigned writer: **master-operations**. Queue: O04 → O06 → O05. Accept and release each deliverable independently.

#### O04 · Finding triage and review

P0 · operational acceptance · master-operations. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope-framework:Q23`

**Write claim** `docs/security/finding-review.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Define reviewer disposition, severity rationale, applicability and evidence references in a synthetic example.

**Handoff** POLICY-1 → `tokenscope:S16`, `tokenscope:O05`, `tokenscope:O06`, `tokenscope-web:WEB18`.

#### O06 · Remediation and retest process

P1 · operational acceptance · master-operations. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O04`

**Write claim** `docs/security/remediation-retest.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Record the conditions for reviewed remediation, separately authorized retest and closure with comparable evidence.

**Handoff** POLICY-1 → `tokenscope:S16`, `tokenscope-web:WEB18`.

#### O05 · Report approval and secure delivery

P0 · operational acceptance · master-operations. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:O04`, `tokenscope:O23`, `tokenscope-framework:Q22`

**Write claim** `docs/security/report-approval.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Define reviewer sign-off, authorized recipient, integrity verification and access-controlled delivery. Use a sanitized receipt for operational acceptance.

**Handoff** POLICY-1 → `tokenscope:S16`, `tokenscope:V21`.

### master-13 · Service isolation and access policy

Assigned writer: **master-provider**. Queue: O10 → O12 → O13 → O14. Accept and release each deliverable independently.

#### O10 · Execution isolation

P0 · operational acceptance · master-provider. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:A05`

**Write claim** `docs/threat-model.md`, `docs/operations/workload-isolation.md` (proposed), `deploy/service/runtime-policy.yaml` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Use the isolated Docker smoke from PR #14 as baseline. Document and independently verify the execution boundary for any separately authorized workload environment. This card covers policy and acceptance.

**Handoff** POLICY-1 → `tokenscope:E19`, `tokenscope:O22`, `tokenscope:V18`.

#### O12 · Network and filesystem policy

P0 · operational acceptance · master-provider. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:A05`

**Write claim** `docs/operations/workload-isolation.md` (proposed), `docs/threat-model.md`, `deploy/service/runtime-policy.yaml` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Use PR #14 as the baseline for benign offline smoke. Document and verify the intended deployment boundary for filesystem, network and artifact privileges.

**Handoff** POLICY-1 → `tokenscope:O22`, `tokenscope:V18`.

#### O13 · Request authentication, quotas and CORS

P0 · operational acceptance · master-provider. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:A05`

**Write claim** `crates/tokenscope-cli/src/serve.rs`, `docs/http-contract.md`, `docs/operations/service-access.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `FORMAT.md`

**Accept when** Current lightweight server does not establish customer-level authorization; explicit origin policy, quotas and service boundary, with denied-access tests.

**Handoff** POLICY-1 → `tokenscope:M03`, `tokenscope:O22`, `tokenscope:V18`, `tokenscope-web:WEB23`.

#### O14 · Secret management

P0 · operational acceptance · master-provider. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:A05`

**Write claim** `docs/operations/secret-management.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** No customer keys in browser, repository, logs or evidence. Controlled storage, rotation and access review.

**Handoff** POLICY-1 → `tokenscope:O20`, `tokenscope:O22`, `tokenscope:D09`.

### master-14 · HTTP provider verification

Assigned writer: **master-provider**. Queue: M03 → D04 → V17. Accept and release each deliverable independently.

#### M03 · Local HTTP boundary verification

P0 · delivery · master-provider. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:A05`, `tokenscope:O13`

**Write claim** `crates/tokenscope-cli/src/serve.rs`, `docs/http-contract.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `FORMAT.md`

**Accept when** Own existing serve.rs provider contract, local safe defaults, deployment restrictions and denied-access/error tests. No customer persistence or new public testing APIs.

**Handoff** HTTP-1 → `tokenscope:V17`, `tokenscope:D04`.

#### D04 · Interface/API documentation

P0 · documentation · master-provider. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:M03`

**Write claim** `docs/reference/interfaces.md` (proposed), `docs/http-contract.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`

**Accept when** Master docs/http-contract.md and Web docs/http-contract-v1.md exist. Extend provider reference and actual new read-only contracts; no invented APIs.

**Handoff** HTTP-1 → `tokenscope:V17`.

#### V17 · API contract tests

P0 · verification · master-provider. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:D04`, `tokenscope:M03`, `tokenscope-scan:SC04`

**Write claim** `crates/tokenscope-cli/tests/http-contract.rs` (proposed), `docs/http-contract.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`

**Accept when** HTTP contract v1 and existing provider tests recorded in master, consumer tests in Web. New read-only contracts and access denial tests pending.

**Handoff** HTTP-1 → repository lead for acceptance and M04 when a composed input changes.

### master-15 · Workload limits and validation

Assigned writer: **master-operations**. Queue: O11 → V18. Accept and release each deliverable independently.

#### O11 · Hard workload limits

P0 · operational acceptance · master-operations. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:A05`, `tokenscope-framework:E17`

**Write claim** `docs/operations/workload-limits.md` (proposed), `deploy/service/resource-limits.yaml` (proposed), `scripts/check-service-limits.py` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing thread/request/socket limits are insufficient; enforce CPU/memory/output/wall-time limits outside workload and test using benign load fixtures.

**Handoff** POLICY-1 → `tokenscope:E19`, `tokenscope:O22`, `tokenscope:V18`.

#### V18 · Service isolation and benign load tests

P0 · verification · master-operations. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:O10`, `tokenscope:O11`, `tokenscope:O12`, `tokenscope:O13`

**Write claim** `docs/operations/workload-isolation.md` (proposed), `docs/operations/workload-limits.md` (proposed), `scripts/check-service-limits.py` (proposed), `scripts/check-service-isolation.py` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Measure resource enforcement, access denial, cancellation, artifact separation and recovery before service launch.

**Handoff** HANDOFF-1 → `tokenscope:O22`.

### master-16 · Service readiness

Assigned writer: **master-operations**. Queue: O18. Accept and release each deliverable independently.

#### O18 · Observability and readiness

P1 · operational acceptance · master-operations. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:A05`

**Write claim** `docs/operations/service-readiness.md` (proposed), `deploy/operations/readiness.yaml` (proposed), `deploy/operations/alerts.yaml` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Current `/health` is liveness only. Add protected readiness, metrics, resource alerts, uptime and incident runbook.

**Handoff** POLICY-1 → `tokenscope-web:WEB17`, `tokenscope-web:WEB20`.

### master-17 · Incident response and operations guide

Assigned writer: **master-operations**. Queue: O20 → D09. Accept and release each deliverable independently.

#### O20 · Incident response and escalation

P0 · operational acceptance · master-operations. Original checklist assessment: UNTOUCHED / WAIT.

**Prerequisites** `tokenscope:O07`, `tokenscope:O14`

**Write claim** `docs/operations/incident-response.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Document role responsibilities and the redacted outcome of an authorized incident exercise. Keep internal contact lists and incident records private.

**Handoff** POLICY-1 → `tokenscope:S17`, `tokenscope:V23`, `tokenscope:D09`.

#### D09 · Operational security runbooks

P0 · documentation · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:A05`, `tokenscope:O14`, `tokenscope:O20`

**Write claim** `docs/operations/incident-response.md` (proposed), `docs/README.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Proposed `docs/operations/`; deployment boundary, access, isolation, retention, incident response, recovery. Keep private operational secrets out of public repository.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-18 · Format adoption and compatibility

Assigned writer: **master-coordination**. Queue: M02 → D12 → D13. Accept and release each deliverable independently.

#### M02 · Master FORMAT and compatibility adoption

P0 · delivery · master-coordination. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope-framework:A02`, `tokenscope-framework:A04`

**Write claim** `FORMAT.md`, `crates/tokenscope-cli/tests/cli.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `docs/http-contract.md`

**Accept when** Update master FORMAT.md and CLI compatibility reference for approved framework/scan schema additions. Framework owns semantics; master owns published product format/exit behavior. Do not duplicate definitions.

**Handoff** HANDOFF-1 → `tokenscope:S15`, `tokenscope:V08`, `tokenscope:D12`.

#### D12 · Changelog and compatibility

P1 · documentation · master-coordination. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:R16`, `tokenscope:M02`

**Write claim** `CHANGELOG.md`, `CONTRIBUTING.md`, `FORMAT.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `docs/http-contract.md`

**Accept when** `CHANGELOG.md`, `CONTRIBUTING.md`, `FORMAT.md`; update per actual delivered change.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### D13 · Architectural decision records

P1 · documentation · master-coordination. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:A01`, `tokenscope:A05`, `tokenscope-framework:A02`, `tokenscope-framework:A03`

**Write claim** `docs/decisions/local-application-boundary.md` (proposed), `docs/decisions/service-boundary.md` (proposed), `docs/decisions/evidence-contract-adoption.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Proposed `docs/decisions/`; document property contract, application boundary, artifact retention and runtime version choices.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-19 · Local import and evidence views

Assigned writer: **master-local-views**. Queue: M01 → TUI10 → TUI11 → D06. Accept and release each deliverable independently.

#### M01 · Master read-only evidence contract adoption

P0 · delivery · master-local-views. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:A01`, `tokenscope-framework:Q21`, `tokenscope-framework:F01`

**Write claim** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-cli/src/evidence_view.rs` (proposed), `crates/tokenscope-cli/tests/cli.rs`

**Read interfaces** `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Consume framework projection for CLI/TUI and saved-artifact views; master owns any reviewed HTTP provider schema and provider tests. No new public execution routes; Web receives versioned sample envelopes. Local import first.

**Handoff** VIEW-1 → `tokenscope:TUI11`, `tokenscope:V09`.

#### TUI10 · Read-only generic campaign import

P0 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:A01`, `tokenscope-framework:F01`

**Write claim** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-tui/src/lib.rs`, `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/driver.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Add an explicitly local import/view path for trusted saved `Campaign` using schema validation. No execution on import. Test generic share-ledger control, legacy artifact, unsupported schema and malformed/oversized data.

**Handoff** VIEW-1 → `tokenscope:TUI02`, `tokenscope:TUI07`, `tokenscope:TUI11`, `tokenscope:TUI12`, `tokenscope:TUI14`, `tokenscope:TUI18`, `tokenscope:D06`.

#### TUI11 · Shared evidence rendering

P0 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:TUI10`, `tokenscope:M01`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Consume same display-safe backend projection as report/web; use `Option` semantics, show missing evidence, exact amounts and scope; snapshot tests compare UI/report interpretations.

**Handoff** VIEW-1 → `tokenscope:TUI01`, `tokenscope:TUI03`, `tokenscope:TUI04`, `tokenscope:TUI05`, `tokenscope:TUI06`, `tokenscope:TUI08`, `tokenscope:TUI15`, `tokenscope:D06`.

#### D06 · TUI user guide

P1 · documentation · master-local-views. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:TUI10`, `tokenscope:TUI11`

**Write claim** `docs/guides/tui.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Proposed `docs/guides/tui.md`; screen meanings, keyboard navigation, local import and evidence limits once implemented.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-20 · Local events, help and cancellation

Assigned writer: **master-local-views**. Queue: E10 → TUI09 → TUI13. Accept and release each deliverable independently.

#### E10 · Cancellation parity

P1 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:A01`, `tokenscope-framework:E09`

**Write claim** `crates/tokenscope-cli/src/commands.rs`, `crates/tokenscope-cli/tests/cli.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing core cooperative cancellation; align local CLI/TUI controls and job status; clearly distinguish incomplete/cancelled artifacts.

**Handoff** HANDOFF-1 → `tokenscope:TUI13`.

#### TUI09 · Help/settings

P1 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:A01`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing settings and shortcuts. Document supported modes, trust boundary, runtime/feature information, cancellation behavior, schema compatibility and effective resource limits.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### TUI13 · Local parallel progress/cancellation

P1 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:E10`, `tokenscope:TUI17`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/runner.rs`, `crates/tokenscope-tui/src/driver.rs`, `crates/tokenscope-tui/tests/tui.rs`, `scripts/check-tui-terminal.py`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Current worker is serial; core has cooperative cancellation. Define ordered event semantics and cancellation state before exposing controls. Preserve terminal restoration and no partial result mislabeling.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-21 · Dashboard and trace layout

Assigned writer: **master-local-views**. Queue: TUI01 → TUI03 → TUI16. Accept and release each deliverable independently.

#### TUI01 · Dashboard

P0 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing campaign progress and totals. Add separate executed, property-verified, inconclusive, failed, rejected, setup-error and cancelled status; scope and provenance banner.

**Handoff** HANDOFF-1 → `tokenscope:TUI16`.

#### TUI03 · Execution

P0 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing steps, escrow snapshots, logs and compute. Render generic observations, raw-account views, statuses, invocation tree (observed only), and exact integer deltas; never use escrow placeholders on generic traces.

**Handoff** HANDOFF-1 → `tokenscope:TUI16`.

#### TUI16 · Robust layout and accessibility

P1 · delivery · master-local-views. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:TUI01`, `tokenscope:TUI03`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Test small and large terminals, long names, wrapping, keyboard navigation, non-color indicators, Unicode, sanitized log rendering.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-22 · Scenario and corpus inspection

Assigned writer: **master-local-views**. Queue: TUI02 → TUI07. Accept and release each deliverable independently.

#### TUI02 · Scenarios

P1 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI10`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing selectable/filterable scenarios. Add read-only inspection of imported generic campaigns; show target, seed, action count, input identity and evidence completeness.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### TUI07 · Corpus

P1 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI10`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/driver.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing list/replay with `load_corpus` and `ReplayCase`. Add metadata inspection, compatibility status and clear identity/relocation notices for trusted local cases. Keep customer artifacts scoped.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-23 · Findings, properties and parity

Assigned writer: **master-local-views**. Queue: TUI04 → TUI06 → V08. Accept and release each deliverable independently.

#### TUI04 · Findings

P1 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing findings list. Add stable IDs, expected/observed values, property applicability, evidence links, review disposition and clear distinction from confirmed exploitability.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### TUI06 · Invariants

P0 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`, `tokenscope-framework:Q23`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing catalog and verdict view. Use actual recorded results where available; do not recompute custom campaign verdicts with a different default registry. Show property scope, not evaluated, missing evidence and optional registered checks.

**Handoff** HANDOFF-1 → `tokenscope:V08`.

#### V08 · New generic applicability parity

P0 · verification · master-local-views. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:TUI06`, `tokenscope:M02`, `tokenscope-framework:Q05`, `tokenscope-framework:Q21`, `tokenscope-web:WEB10`

**Write claim** `crates/tokenscope-cli/tests/cli.rs`, `crates/tokenscope-tui/tests/tui.rs`, `docs/development-status.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Tests for true/false/missing in CLI/TUI/web/JUnit; required property completeness and no misleading green result.

**Handoff** PROPERTY-1 → repository lead for acceptance and M04 when a composed input changes.

### master-24 · Configuration display

Assigned writer: **master-local-views**. Queue: TUI05. Accept and release each deliverable independently.

#### TUI05 · Token configuration

P1 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`, `tokenscope-framework:X26`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing mint/accounts/authority screen. Add explicit observed vs configured vs unavailable fields, extension policy matrix, runtime/binary identity; support generic traces without assumed escrow fields.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-25 · Report export and safe import verification

Assigned writer: **master-local-views**. Queue: TUI08 → TUI18 → V09. Accept and release each deliverable independently.

#### TUI08 · Reports

P0 · delivery · master-local-views. Original checklist assessment: PARTIAL / WAIT.

**Prerequisites** `tokenscope:TUI11`, `tokenscope-framework:Q20`

**Write claim** `crates/tokenscope-tui/src/driver.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Existing export. Expose all five campaign formats and explicit provenance, limitations and redaction status; show unavailable formats honestly.

**Handoff** HANDOFF-1 → `tokenscope:TUI18`.

#### TUI18 · No data loss or hidden side effects

P0 · delivery · master-local-views. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:TUI10`, `tokenscope:TUI08`

**Write claim** `crates/tokenscope-tui/tests/tui.rs`, `crates/tokenscope-tui/src/driver.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Import, selection, filtering, preview and export do not alter source artifacts or start assessment jobs. Explicit confirmation for local destructive actions.

**Handoff** HANDOFF-1 → `tokenscope:V09`.

#### V09 · New UI import and report accuracy

P0 · verification · master-local-views. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:TUI18`, `tokenscope:M01`, `tokenscope-web:WEB21`

**Write claim** `crates/tokenscope-cli/tests/cli.rs`, `crates/tokenscope-tui/tests/tui.rs`, `docs/development-status.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Owned fixtures, schema validation, no side effects, exact large integers, missing fields, malformed documents, legacy artifacts, safe text rendering.

**Handoff** VIEW-1 → repository lead for acceptance and M04 when a composed input changes.

### master-26 · Local developer configuration

Assigned writer: **master-local-views**. Queue: TUI12. Accept and release each deliverable independently.

#### TUI12 · Generic target configuration

P1 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:TUI10`, `tokenscope:A01`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/driver.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Deliver the owner-reviewed, local-only configuration design before enabling the explicitly approved developer operation. Opening an imported artifact must remain read-only.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-27 · Comparison and coverage views

Assigned writer: **master-local-views**. Queue: TUI14 → TUI15. Accept and release each deliverable independently.

#### TUI14 · Comparison view

P1 · delivery · master-local-views. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:TUI10`, `tokenscope-framework:F02`

**Write claim** `crates/tokenscope-tui/src/app.rs`, `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** View two saved authorized assessment revisions, highlight scope/provenance mismatch before comparing verdicts. No replay or mutation triggered by opening the view.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### TUI15 · Coverage evidence view

P2 · delivery · master-local-views. Original checklist assessment: NOT INTEGRATED / WAIT.

**Prerequisites** `tokenscope:TUI11`, `tokenscope-framework:Q14`

**Write claim** `crates/tokenscope-tui/src/ui.rs`, `crates/tokenscope-tui/tests/tui.rs`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Display validated saved observation summaries, binary identity and truncation; disabled/unavailable is not zero. Block until Q14 evidence contract exists.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-28 · Integration scope and catalog

Assigned writer: **master-operations**. Queue: S07 → O24. Accept and release each deliverable independently.

#### S07 · Wallet/custody/integration compatibility

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O03`, `tokenscope-framework:X26`, `tokenscope-scan:X28`

**Write claim** `docs/security/integration-compatibility.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Record human-reviewed compatibility for the explicitly consented integration scope and issuer policy using the accepted profile and metadata handoffs. Keep real engagement materials private.

**Handoff** POLICY-1 → `tokenscope:V21`.

#### O24 · Commercial assessment catalog

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O03`, `tokenscope-framework:X26`

**Write claim** `docs/security/assessment-catalog.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Distinguish compatibility assessment, regression verification, human-led review and monitoring; publish scope/exclusions and quote by effort.

**Handoff** POLICY-1 → repository lead for acceptance and M04 when a composed input changes.

### master-29 · Review and regression policy

Assigned writer: **master-operations**. Queue: S09 → S15. Accept and release each deliverable independently.

#### S09 · Secure development review service

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O03`, `tokenscope:O23`

**Write claim** `docs/security/source-review.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Human-led review of owned/customer-authorized source, architecture and dependencies; documented scope and limitations.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### S15 · Security regression governance

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:M02`, `tokenscope:O03`, `tokenscope-framework:Q05`

**Write claim** `docs/release-candidate.md`, `docs/security/assessment-methodology.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Required property evidence as explicit developer release gate, versioned policy and human review.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-30 · Reviewed retest workflow

Assigned writer: **master-operations**. Queue: S16. Accept and release each deliverable independently.

#### S16 · Assessment/retest service

P0 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O04`, `tokenscope:O05`, `tokenscope:O06`

**Write claim** `docs/security/remediation-retest.md` (proposed), `docs/security/report-approval.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Signed scope, assessment report, reviewer approval, customer remediation and evidence-based retest.

**Handoff** POLICY-1 → `tokenscope:O27`.

### master-31 · Independent platform acceptance

Assigned writer: **master-verification**. Queue: V19 → O22 → V24. Accept and release each deliverable independently.

#### V19 · Evidence retention and redaction tests

P0 · verification · master-verification. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope-framework:Q22`, `tokenscope-web:O15`, `tokenscope-web:O16`

**Write claim** `docs/security/evidence-handling.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Confirm scoped downloads, correct redaction, retention/deletion and integrity.

**Handoff** HANDOFF-1 → `tokenscope:O22`.

#### O22 · Independent platform security review

P0 · operational acceptance · master-verification. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:O10`, `tokenscope:O11`, `tokenscope:O12`, `tokenscope:O13`, `tokenscope:O14`, `tokenscope:V18`, `tokenscope:V19`, `tokenscope-web:O09`, `tokenscope-web:O15`, `tokenscope-web:O16`, `tokenscope-web:O17`

**Write claim** `docs/operations/platform-review.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Obtain an independent review of the agreed access, containment, data and operational boundaries. Record a cleared disposition and outstanding actions.

**Handoff** POLICY-1 → `tokenscope:E19`, `tokenscope:V24`.

#### V24 · Independent review of hosted platform

P0 · verification · master-verification. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:O22`

**Write claim** `docs/operations/platform-review.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** External reviewer signs off agreed service boundary and remaining risks; not implied by green CI.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-32 · Incident and recovery exercise

Assigned writer: **master-operations**. Queue: S17 → V23. Accept and release each deliverable independently.

#### S17 · Incident readiness review

P2 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:O20`, `tokenscope:O23`

**Write claim** `docs/operations/incident-response.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Customer-specific governance, monitoring, incident communication and response playbooks; advisory service, not automatic intervention.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

#### V23 · Operational incident and recovery drill

P1 · verification · master-operations. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:O20`, `tokenscope-web:O19`

**Write claim** `docs/operations/recovery-drill.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Test staff response, backup restore, access revocation and customer communication.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

### master-33 · Consented pilot handoff

Assigned writer: **master-operations**. Queue: V21 → O26 → O27. Accept and release each deliverable independently.

#### V21 · Independent external pilot

P1 · verification · master-operations. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:O01`, `tokenscope:O05`, `tokenscope:S07`, `tokenscope:O23`

**Write claim** `docs/security/pilot-acceptance.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Obtain consent and complete the agreed independent pilot using approved control workflows. Record only a cleared summary with a reviewer and revision.

**Handoff** HANDOFF-1 → `tokenscope:O26`, `tokenscope:O27`.

#### O26 · Independent adoption evidence

P1 · operational acceptance · master-operations. Original checklist assessment: VERIFY / WAIT.

**Prerequisites** `tokenscope:V21`

**Write claim** `docs/security/pilot-acceptance.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Record an owner-cleared summary of consented adoption evidence, with scope and observable outcomes.

**Handoff** POLICY-1 → repository lead for acceptance and M04 when a composed input changes.

#### O27 · Paid pilot and operational handoff

P1 · operational acceptance · master-operations. Original checklist assessment: PENDING / WAIT.

**Prerequisites** `tokenscope:S16`, `tokenscope:V21`, `tokenscope:O25`

**Write claim** `docs/security/pilot-acceptance.md` (proposed)

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** In the approved private engagement system record the agreed pilot scope, delivery disposition, commercial acceptance and follow-up. Publish only an owner-cleared summary.

**Handoff** POLICY-1 → repository lead for acceptance and M04 when a composed input changes.

### master-34 · Changed documentation and examples

Assigned writer: **master-documentation**. Queue: D14. Accept and release each deliverable independently.

#### D14 · Link and example verification

P1 · documentation · master-documentation. Original checklist assessment: PARTIAL / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `docs/README.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Check links and local example references affected by the delivered changes. Reuse the historical 287-link migration receipt.

**Handoff** HANDOFF-1 → repository lead for acceptance and M04 when a composed input changes.

## Separate gates and evidence records

- **R01 · Workspace build, tests, lint** (P0, accepted evidence; checklist DONE). Use the migration and hosted CI receipts for 302 Framework, 24 Scan and 47 product default tests. Count nine opt-in executions separately and preserve existing hosted gates. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **R02 · Release command and terminal checks** (P0, accepted evidence; checklist DONE). 65 checks, PTY restoration, fixture builds; preserve. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **R03 · Linux archive** (P0, accepted evidence; checklist DONE). Verified Linux x86-64 archive at cutover; no official release identified. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **R05 · Versioned public release** (P0, owner decision; checklist OWNER). Maintainer selects tag/version; publish approved artifacts, checksums, scope, and release notes after gates. No release currently identified. Prerequisites: `tokenscope:R04`, `tokenscope:R06`, `tokenscope:R07`, `tokenscope:R20`, `tokenscope:V11`, `tokenscope:C02`, `tokenscope:C03`. Write claim: none.

- **R06 · Private vulnerability reporting** (P0, owner decision; checklist OWNER). Enable GitHub private reporting, confirm monitored contact and response owner; record actual setting. Downstream: `tokenscope:R05`, `tokenscope:O07`. Write claim: none.

- **R09 · Stable host audit policy** (P0, accepted evidence; checklist DONE). Reuse successful composed audit evidence and the documented scope of the stable-host exception. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Downstream: `tokenscope-framework:R10`, `tokenscope-framework:R13`. Write claim: none.

- **R17 · Distinct non-escrow acceptance** (P0, accepted evidence; checklist DONE). Synthetic share-ledger faulty/corrected pair tested using real SBF, custom invariant, deterministic reports/replay/corpus. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Downstream: `tokenscope-framework:S03`. Write claim: none.

- **R18 · Documentation restructuring** (P1, accepted evidence; checklist DONE). docs index, concise README, developer guide, scope/format docs; synchronize current status under R07. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **C01 · Review and merge PR 14** (P0, accepted evidence; checklist PR-VERIFIED). PR #14 merged at 99339396d79cbbe2601b8a92f0a85b234a34a6ac. Its merge tree matches the reviewed tip and all four post-merge workflows succeeded. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114222). Downstream: `tokenscope:R04`, `tokenscope:R07`, `tokenscope:R16`, `tokenscope:R20`, `tokenscope:C03`, `tokenscope:C04`, `tokenscope:C06`, `tokenscope:C09`, `tokenscope:C10`. Write claim: none.

- **C02 · Approve public evaluation scope and license** (P0, owner decision; checklist OWNER). Choose already-public evaluation baseline, redistribution allowlist, licenses and retention. Previously public source remains public in historical commits. No automatic source export. Downstream: `tokenscope:R05`, `tokenscope:C03`, `tokenscope:C04`, `tokenscope:C09`. Write claim: none.

- **C03 · Publish and verify durable evaluation distribution** (P0, owner decision; checklist OWNER). After approval, publish frozen source/checksums/licenses at durable anonymous location (recommended master GitHub Releases), verify independent anonymous retrieval and credential-free host build. CI artifact is temporary review candidate, not public release. Prerequisites: `tokenscope:C01`, `tokenscope:C02`. Downstream: `tokenscope:R05`, `tokenscope:C07`. Write claim: none.

- **C05 · Select private integration boundary and provision App** (P0, owner decision; checklist OWNER). Owner approves private environment/access and dedicated least-privilege GitHub App. No new repository or credentials without authorization. Do not grant public PRs private access. Downstream: `tokenscope:C06`. Write claim: none.

- **C07 · Visibility cutover with post-change verification** (P0, owner decision; checklist OWNER). Only after C03/C04/C06 and owner approval, change three components to private in controlled cutover; verify actual private component fetch and public snapshot build, private artifact access, rollback on failure. Never publish private work to fix public build. Prerequisites: `tokenscope:C03`, `tokenscope:C04`, `tokenscope:C06`. Write claim: none.

- **C08 · Repository governance and branch rules** (P1, owner decision; checklist OWNER). Owner selects enforceable rules appropriate to GitHub plan across all four repos; required checks/review, no forced history rewrite. Each repo maintains local checks; master records settings evidence. Write claim: none.

- **C10 · Adopt PR 14 verified closure evidence** (P0, accepted evidence; checklist PR-VERIFIED). The master register records the merged update policy, Docker check, evaluation exporter, and credential-free host build. Record C10 as adopted with this planning receipt. The evidence applies to the exact closure candidate and preserved component pins. Prerequisites: `tokenscope:C01`. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114222). Write claim: none.

#### M04 · Composed revision adoption and evidence ledger

P0 · recurring integration · master-integration-lead. Original checklist assessment: PENDING / READY FOR ASSIGNMENT.

**Prerequisites** None in the approved index.

**Write claim** `integration/components.toml`, `crates/tokenscope-cli/Cargo.toml`, `crates/tokenscope-tui/Cargo.toml`, `Cargo.lock`, `integration/web/web.html`, `integration/web/SHA256SUMS`, `integration/fixtures/SHA256SUMS`, `integration/fixtures/anchor-darwin-arm64.SHA256SUMS`, `integration/fixtures/anchor-linux-x86_64.SHA256SUMS`, `docs/development-status.md`

**Read interfaces** `crates/tokenscope-cli/src/lib.rs`, `crates/tokenscope-cli/src/serve.rs`, `FORMAT.md`, `docs/http-contract.md`

**Accept when** Accept a tested component revision, record compatibility and artifact hashes, align selectors/lock/manifests and verify the composed candidate before accepting the next component update.

**Handoff** COMPOSE-1 → repository lead for acceptance and M04 when a composed input changes.

- **E19 · Reserved item for owner review** (P3, deferred research; checklist UNTOUCHED). Retain the ID, priority and prerequisites. A separate owner decision is required before a worker can receive a research brief. Prerequisites: `tokenscope:O10`, `tokenscope:O11`, `tokenscope:O22`. Write claim: none.

- **TUI17 · Terminal restoration** (P0, accepted evidence; checklist DONE). Reuse the passing PTY verification and require it after future event or driver changes. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Downstream: `tokenscope:TUI13`. Write claim: none.

- **O07 · Responsible disclosure policy** (P0, owner decision; checklist OWNER). Monitored private reporting, assigned incident contact, acknowledgment/response process and disclosure coordination. Prerequisites: `tokenscope:R06`. Downstream: `tokenscope:O20`, `tokenscope:O25`, `tokenscope-web:WEB02`. Write claim: none.

- **O23 · Service terms, privacy and assessment agreement** (P0, owner decision; checklist OWNER). Owner obtains appropriate review and approves a scope, privacy and terms policy. Keep negotiation and signed records private. Downstream: `tokenscope:S09`, `tokenscope:S17`, `tokenscope:O02`, `tokenscope:O05`, `tokenscope:V21`, `tokenscope-web:A06`, `tokenscope-web:O16`. Write claim: none.

- **V01 · Hosted workspace regression** (P0, accepted evidence; checklist DONE). Master 47 baseline tests and component CI; original aggregate 373 preserved per migration ledger. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **V03 · Release behavior** (P0, accepted evidence; checklist DONE). 65/65; `scripts/release-check.sh`. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **V04 · Terminal restoration** (P0, accepted evidence; checklist DONE). PTY script and hosted test; preserve after TUI changes. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **V05 · Synthetic non-escrow controls** (P0, accepted evidence; checklist DONE). `commands/share_ledger_acceptance.rs`, CLI integration and fixture sources; recorded hosted success. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.

- **D01 · Documentation index and concise README** (P1, accepted evidence; checklist DONE). Existing `docs/README.md`; preserve navigation and old public links. [Accepted evidence](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md). Write claim: none.
