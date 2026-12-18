# TokenScope release candidate

Status as of 2026-12-17, after publication of `v0.2.0`. Read each claim under its label.

| Label | What it covers | State |
| --- | --- | --- |
| [Qualification candidate](#qualification-candidate-020) | The nominated revision `5a3b421`, its evidence and what blocks it | Approved and published as a prerelease. |
| [Qualification packet](#qualification-packet-r04-r19-v11) | The R04, R19 and V11 procedure | R04 accepted. R19 and V11 excepted for this candidate. |
| Historical evidence | Every later section about `8d5dbb2`, `a6a52e0` or earlier | Recorded at its own revision. Not re-run. It does not carry to the latest product. |
| Publication | A GitHub Release, a tag chosen for release, or a published binary or archive | [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0), prerelease. |

**Published** on 2026-12-17 as [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0), an early evaluation prerelease, with independent
verification excepted. `b3df807` is [historical](#historical-candidate-b3df807).

## Qualification candidate 0.2.0

Nominated under TS-R2-7CB93BB6-P01: [`5a3b421`](https://github.com/Zerovant-Labs/tokenscope/commit/5a3b421a046dde861898eac5365467e1f5073d92), version `0.2.0`. **Approved and published as a
prerelease. It is not signed or independently verified.**

| Frozen input | Value |
| --- | --- |
| Framework and fixtures | `c263de2231d70c2d06ce0b5377e0b88d6203db20` |
| Scan | `67fa1ef823a8632b72737a6acc486c8cb65b13ed` |
| Web and embedded page | `bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777`, SHA-256 `4591a81c5f01190ece41d5b2bd46e11e12bfc6d5d6d714c888f4cbe16f55524d` |
| Product `Cargo.lock` SHA-256 | `7866949f938452b85175ba221aa5cf1392bd73d63efd87c95886bacaa08661eb` |
| Toolchain | Rust `1.99.0` (declared minimum `1.97`), `cargo-build-sbf` `4.5.0`, platform-tools `v1.58` |

A change to any of these inputs needs a new candidate.

### Hosted evidence on this revision

| Evidence | Result |
| --- | --- |
| [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/50036049687) | Lint, 188 tests, 65 of 65 release checks, packaging and the dependency audit passed. Both conditional exceptions applied. |
| [Container and evaluation source](https://github.com/Zerovant-Labs/tokenscope/actions/runs/50036049661) | Passed. Evaluation archive SHA-256 `ae633691848206203be8d2268060c4fcec03c4cf522821eb88fbdf9b9935a7f7`, 20,215 content checksums, provenance `c63192a29da3ce9c4c43ca09e3194e4e76b0f2b29e99c76d1f4899d4d862d08f`. |
| [Live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/50036049875) and [invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/50036049768) | Passed. The live demo includes the SC02 scan case. |

### Archives

All sidecars and content checksums matched. Both are **generated and unsigned**: nothing proves who
built them.

| File | SHA-256 |
| --- | --- |
| `tokenscope-linux-x86_64.tar.gz` (CI artifact, not run locally) | `6a69d7bd314c386ad92429dd35feb7271fba2641de0489fdbf80cd25fa25e03e` |
| `tokenscope` inside it | `c0cc7184b744a281d0278e8e437f479d1b152b92c086add0c5a2c5468b7b177c` |
| `tokenscope-darwin-arm64.tar.gz` | `d84a6c2c04f8e209d6b3fd22b518c93801eee1270bcb6f93547693a1b2340b54` |
| `tokenscope` inside it | `86ae5aa675f6db82991f4d373d323a5dbf7bb96e5cda06732444cd9a950cc46e` |

### R04: macOS arm64

**Accepted by the owner** for this candidate and its archive `d84a6c2c…0b54` only. Built
natively on an Apple M2, macOS 27.3, from a fresh checkout with a new target directory and newly
built fixtures; toolchains and download cache were the development machine's. 65 of 65 release
checks passed. From an empty directory and environment:

- `doctor`: `environment OK`.
- Vulnerable escrow core suite: exit `1`, 14 runs, 8 violations. The report names `INV-ACCT-001`
  and `INV-SOLV-001`.
- Corrected escrow core suite: exit `0`, 14 runs, 0 violations.
- The two saved corpus cases replayed with 0 mismatches.
- The three RG-1 declarations: each declared scope `satisfied`, each strict report exit `1` for the
  expected negative controls.

### R19 and V11: excepted for this candidate, not met

No independent verifier or clean environment was used. The owner reports verifying the candidate
personally, which is **self-verification**, with no recorded platforms or outputs, and authorized an
exception for `5a3b421` only. [Record](release-approval-0.2.0.md#exception-independent-verification-r19-v11).

## Release acceptance gate (RG-1)

[RG-1](security/assessment-methodology.md#regression-governance-developer-releases) 1.0, for
`5a3b421`. [Frozen scope, judgement rule and cases](security/rg1-regression-cases.md).

| RG-1 criterion | State |
| --- | --- |
| Declared revision, properties, cases, approver | Revision nominated. Scope frozen before evaluation. Cases registered. Designated approver **Ayush Verma** |
| Hosted workflows on the exact revision | Passed |
| Required-property evidence | From the archived macOS binary: 14 scenarios, 120 positions, 60 held, 60 excluded with a reason, none missing or violated; `declared_scope` `satisfied` |
| Regression cases | Two corpus cases, the SC02 scan case, the RG-1 tests and Scan's two tests passed |
| Pins, lock and bundle digests | Match the manifest |
| Dependency advisory disposition | Accepted by the approver for `0.2.0` only; exceptions expire 2027-03-15 |
| Format and compatibility documentation | [`FORMAT.md`](../FORMAT.md) covers check outcomes, declarations and producer versions |
| Open findings and residual risk | Listed below; accepted by the approver for `0.2.0` |
| Rollback | Described below |
| Independent verification (R19, V11) | **Excepted** for this candidate only; not met |
| Human approval | **Approved** by Ayush Verma, 2026-12-17; its condition B3 cleared the same day |

**Result: the evidence criteria are met for the declared scope, with independent verification
excepted. Approved; B3 is cleared. [Approval record](release-approval-0.2.0.md#approval-record).**

### Dependency dispositions

| Item | Disposition today |
| --- | --- |
| `RUSTSEC-2026-0620`, `curve25519-dalek` 4.1.3 | Conditional development exception, expires 2027-03-15. Stable builds do not select the affected backend. |
| `RUSTSEC-2026-0387`, `crypto-bigint` 0.5.5 | Conditional development exception, expires 2027-03-15. No compatible fix. |
| `bincode`, `derivative`, `libsecp256k1`, `paste` | Unmaintained, warnings only. No ignore. |

The approver [accepted these dispositions](release-approval-0.2.0.md#dependency-dispositions-for-this-release)
for `0.2.0` only. Paths, applicability and mitigations are in the [register](dependency-review.md#unresolved-advisory-register).

### Residual risks

1. **Uneven coverage inside `satisfied`.** Of 20 positions per property, held: `INV-SOLV-001` 17,
   `INV-CUST-001` 15, `INV-ACCT-001` 12, `INV-CONS-001` 12, `INV-ATOM-001` 3, `INV-AUTH-001` **1**.
   The rest are excluded and were not evaluated.
2. **Scope.** The built-in corrected escrow only. Nothing about other programs or generic targets.
3. **Exit codes.** The strict report exits `1` for a good build too. Read `declared_scope` and the
   runs that did not pass.
4. **Capture limits** for generic `INV-AUTH-001`, `INV-ATOM-001` and custom adapters ([below](#explicit-limitations)).
5. **Version label.** Reports name `tokenscope 0.1.0`, the Framework producer, for product `0.2.0`.
6. **Provenance** is unsigned and unattested.
7. **Dependencies** above.
8. **No independent review** of the component acceptances behind these pins.
9. **Operations.** No memory ceiling or isolation for generic execution; the HTTP provider is not
   accepted for production.

### Rollback

To withdraw `v0.2.0`, mark the GitHub prerelease as withdrawn in its notes, keep users on a source
build and record the withdrawal here. Reverting M04-9 with its export approval restores
Framework `50425c1` and Scan `e1f3606`, and RG-1 evidence is then incomplete again. Never move a tag.
Saved campaigns are not rewritten by either direction.

## Qualification packet: R04, R19, V11

### Explicit limitations

These hold for any `0.2.0` candidate on these pins.
[Framework specification](https://github.com/Zerovant-Labs/tokenscope-framework/blob/c263de2231d70c2d06ce0b5377e0b88d6203db20/docs/specifications/property-evidence.md#reasons-for-inapplicability)

- **Generic `INV-AUTH-001`** can report `held` for a rejected step whose observation and raw state
  were not captured.
- **Generic `INV-ATOM-001`** can report `held` from raw state alone.
- **Custom adapters.** The built-in generic adapter captures both. A consumer of traces from any
  other producer must check that they are present; a `held` verdict alone does not show it.
- **Generic definitions that do not exist**, such as `INV-CONS-001` on a generic trace, record no
  reason and can never count as excluded. A flow that was never observed records none either.
- **Excluded positions were not evaluated.** The `0.2.0` scope is the built-in escrow only; its
  results say nothing about generic targets.

### Open after publication

- Independent [R19 and V11](security/independent-verification.md): excepted, not met.
- C02, C03, C04, C06 stay open. R20 is waived for this candidate only.

### Build attestation

GitHub artifact attestations are the preferred provenance. For a public repository they are signed
through Sigstore's public instance and **written to a public, immutable transparency log**, so
enabling them is irreversible for every build attested.
[GitHub documentation](https://docs.github.com/en/actions/concepts/security/artifact-attestations)
The CI job would need `id-token: write` and `attestations: write`. Nothing is enabled.

### Before any release

Run `python3 scripts/check-dependency-review.py --strict`. It fails when the dependency review is more than 90 days old or `Cargo.lock` changed since the last recorded review, and a release waits for a recorded review. Verify the signed release directory with `scripts/sign-release.py verify` and the expected values, and qualify the archive on a clean machine ([procedure](security/clean-machine-qualification.md)).

### Version

`0.2.0` is the owner's selected version. The existing `v0.1.0` tag stays where it is.

## Support and update policy

The owner-approved [product support and update policy](component-updates.md#product-support-and-update-policy)
applies from the first release. It selects no tag, publishes nothing and claims no platform as
qualified: Linux x86-64 and macOS arm64 still need final qualification (R04, R19, V11).

## Historical candidate b3df807

> **Historical. Superseded by [the current candidate](#qualification-candidate-020).** Do not qualify
> or release it. Its evidence is kept as recorded.

Nominated under TS-R2-7CB93BB6-P01: [`b3df807`](https://github.com/Zerovant-Labs/tokenscope/commit/b3df8076ffaad3b9973ca4f560e30aba7a6c1424), version `0.2.0`. **It is not released and it has not
passed the release gate.** No tag exists for it.

| Frozen input | Value |
| --- | --- |
| Framework and fixtures | `50425c1d1cfd5f2bbed8545c1249974d32f16942` |
| Scan | `e1f3606511857ab740e94c6892b50adba7cc9946` |
| Web and embedded page | `bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777`, SHA-256 `4591a81c5f01190ece41d5b2bd46e11e12bfc6d5d6d714c888f4cbe16f55524d` |
| Product `Cargo.lock` SHA-256 | `d9fb11ebb853ad3ff348c01856b19e51e2936905335ed3a1614057bcd2b31b3b` |
| Toolchain | Rust `1.99.0` (declared minimum `1.97`), `cargo-build-sbf` `4.5.0`, platform-tools `v1.58` |

A change to any of these inputs needs a new candidate.

#### b3df807: Hosted evidence on this revision

| Evidence | Result |
| --- | --- |
| [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49928037931) | Lint, 183 tests, 65 of 65 release checks, packaging, `doctor` after extraction, terminal restoration and the dependency audit passed. Both conditional exceptions applied; four unmaintained warnings. |
| [Container and evaluation source](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49929363651) | Passed, dispatched by hand because the path filter did not select the nominating commit. Evaluation archive SHA-256 `e1e8c443ab48422b1f4ab9fe1e299b5a1b10265966df55820c3ebdbe59159edb`, 20,188 content checksums. |
| [Live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49928037672) and [invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49928038112) | Passed. |

#### b3df807: Archives

All sidecars and content checksums matched. Builds are **generated and unsigned**: nothing proves
who built them, and no attestation was published.

| File | SHA-256 |
| --- | --- |
| `tokenscope-linux-x86_64.tar.gz` (CI artifact, not run locally) | `baf139a6b5bf6df1a03ee27090f19ba9acc40031abc8badce412a80a04b2c788` |
| `tokenscope` inside it | `387eeed753899d5a0659fdb1bc2f3dd5667bf5a1a2c65527a3b2483e4139e48c` |
| `tokenscope-darwin-arm64.tar.gz` (R04 build) | `1919aee4a7106c0bfd4c07b62640f75811243061ceb47e6fbdd9c8ce7021d2e0` |
| `tokenscope` inside it | `7309da6c749ad9391c0600f52b5df11a5db199b925133ed993664c45ae2c0b39` |

#### b3df807: R04: macOS arm64

Built natively on an Apple M2, macOS 27.3, from a fresh checkout of the candidate with a new
target directory and fixtures built by `scripts/bootstrap-components.py`. Cargo's download cache
and the toolchains were the development machine's. 65 of 65 release checks passed. From an empty
directory and environment:

- `doctor`: `environment OK`, including real Token-2022 execution.
- Vulnerable escrow core suite: exit `1`, 14 runs, 8 violations, 0 setup errors.
- Corrected escrow core suite: exit `0`, 14 runs, 0 violations, 0 setup errors.

#### b3df807: R19 and V11: not done

No independent verifier or clean environment has been used. The archives, checksums, SBOM,
provenance and instructions are collected in the owner's local evidence folder
`release-0.2.0-b3df807`, `SHA256SUMS`
`e99418839aaff064b9ad9f719383e40d96cc9a04e9599b25ed83c32514d4c06d`.

### b3df807 gate record

A release candidate is accepted only under the
[regression governance policy](security/assessment-methodology.md#regression-governance-developer-releases),
RG-1 version 1.0.

#### b3df807: Proposed declaration

**Proposed, not approved.** Scope: the corrected escrow (`demo-escrow-corrected`, ELF
`ab852f66…31df1e71d`), core suite with no generated scenarios. Required properties: all six core
invariants, definition `tokenscope-framework/escrow/v1`, inapplicable positions allowed. Because a
declaration applies the same step positions to each scenario, record 3 has one file per scenario
length.

| Record | SHA-256 | Outcome |
| --- | --- | --- |
| 1 | `37dd0e0f3843b9aa2a03ec7572de89c5c92a8658b7374b211b91e3c5731211be` | Invalid: validity began a day late in UTC (`outside_validity_window`) |
| 2 | `019a9eb5eb04632dd43dfc3eb0898a7e8087e3226da9415a7ba45c23720b93f6` | Invalid: scenario numbers were declared as step positions |
| 3, one step (9 scenarios) | `b83616fb79b85b63ec8a1c09b6138e4a9f11bcdb76652a04215793c2b4136a58` | `incomplete`, `not_accepted` |
| 3, two steps (4) | `3d75fbf18f9dd88236681de3db5bfa6ac7e28da387245403566bcbd307ec9c05` | `incomplete`, `not_accepted` |
| 3, three steps (1) | `b5174d6d85db292fe423fd345c26b2c8133c83bfe84380069e97411db88f0c71` | `incomplete`, `not_accepted` |

The property set and permissions did not change between records. Records 1 and 2 were replaced
for the stated errors. The control campaigns had already run for R04, so their pass or fail
outcomes were known before record 1.

**Why record 3 is incomplete.** Of 120 required positions, 60 held, none was violated or missing,
and 60 were inapplicable **with no recorded reason**. The pinned Framework counts an inapplicable
position only when a reason is recorded, and RG-1 asks for an evidenced reason. **Decided:** record the reasons in
Framework and adopt it, without narrowing the scope or granting an exception. The
[frozen scope and regression cases](security/rg1-regression-cases.md) are recorded for the replacement.

| RG-1 criterion | State |
| --- | --- |
| Declared revision, properties, cases, approver | Revision nominated. Properties frozen for the replacement. [Cases registered](security/rg1-regression-cases.md). Designated approver: **Ayush Verma**. |
| Hosted workflows on the exact revision | Passed |
| Required-property evidence | **Incomplete. Blocks.** |
| Regression cases | Two Framework corpus cases replayed and passed, two Scan tests passed hosted; two cases are not saved yet |
| Pins, lock and bundle digests | Match the manifest |
| Dependency advisory disposition | Conditional development exceptions, expiry 2027-03-15. **Not accepted for release.** |
| Format and compatibility documentation | [`FORMAT.md`](../FORMAT.md) describes the check outcomes; confirm for the replacement |
| Residual risk and exceptions | **None accepted** |
| Rollback | No earlier release exists. Withdraw the candidate and stay on source builds. |
| Human approval | **Not given.** Ayush Verma is the designated release approver; designation is not approval. |

**Result: the candidate does not pass RG-1.** Publication and reporting gates are also open.

## Earlier baseline (8d5dbb2)

The product at `8d5dbb2` has package version `0.1.0` and composes the
components pinned in [`integration/components.toml`](../integration/components.toml).

| Input | Pinned value |
| --- | --- |
| Framework and fixture set | [`23cb3df`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/23cb3df2979ba32e4228f3223f372510533dfd6b) |
| Scan | [`3a15ee1`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/3a15ee1763fb1b9deeea8cc3ba98ded84578932b) |
| Web | [`11f9bc5`](https://github.com/Zerovant-Labs/tokenscope-web/commit/11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8) |
| Embedded Web bundle SHA-256 | `39b160d8eb7c3f861a011b024ee61e4a2f31334c0c066b56a50b336839268b22` |
| Product `Cargo.lock` SHA-256 | `d722e7ba0eea1df47807ed8411e9aa0b6740bfb9ae0204a06bf1d0f351f36924` |
| Toolchain | Rust `1.99.0`, `cargo-build-sbf` `4.5.0`, Solana platform-tools `v1.58` |

Framework, Scan and Web continue independent development. Their default
branches can differ from these pins. Only a product pin update changes what the
product contains, and this baseline includes no unadopted component work.
[Component update policy](component-updates.md) · [Migration ledger](migration-status.md)

## Earlier hosted evidence (8d5dbb2)

Hosted runs on `main` at
[`8d5dbb2`](https://github.com/Zerovant-Labs/tokenscope/commit/8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533).
Each run concluded `success`.

| Workflow | Run | Covers |
| --- | --- | --- |
| CI | [49344127081](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081) | Formatting and strict Clippy, the workspace tests, the release build with the command and exit-code checks, archive and content checksum verification with `doctor` after extraction, terminal restoration, and the dependency audit. |
| Live demo | [49344127207](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127207) | The Solana Foundation escrow example checked with `sbf-run` against its expected findings and clean controls. |
| Security Audit and SARIF | [49344127078](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127078) | TokenScope run on its own demo programs, with the SARIF report uploaded to this repository's code scanning. It is not a dependency audit. |
| Security Audit and SARIF, scheduled | [49434665144](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49434665144) | The same workflow on its weekly schedule, 2026-12-15, at the same revision. |

The Docker and public-evaluation workflow runs only when its path filters
match, so it did not run at `8d5dbb2`. Its latest run is
[49322114222](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114222)
at [`9933939`](https://github.com/Zerovant-Labs/tokenscope/commit/99339396d79cbbe2601b8a92f0a85b234a34a6ac).
Between those two revisions only files under `docs/` changed
(`git diff --name-only 9933939 8d5dbb2`). The Dockerfile, exporter, Rust, Web,
fixture and dependency inputs are therefore the same. That evidence applies by
identical inputs and was not executed again at `8d5dbb2`.
[Closure evidence](post-migration-closure.md)

The CI job keeps a Linux x86-64 archive as a GitHub Actions artifact. The
Docker run keeps container and evaluation-source artifacts. These are review
artifacts with limited retention. They are not releases.

This evidence does not show:

- A published release, or a selected version, tag or revision.
- Hosted verification on macOS arm64. That platform has only the historical
  local evidence below. The [supported platforms](toolchain.md#supported-platforms)
  table lists each platform's evidence and the unverified ones.
- Service readiness or tenant isolation for any deployment. The
  [HTTP v1 contract](http-contract.md) and the [threat model](threat-model.md)
  describe the local provider.
- The behavior of Framework or Scan work that the product has not adopted.

## Current hosted evidence and audit qualification

> **Historical.** "Current" here meant `8d5dbb2`. See [latest product evidence](#qualification-candidate-020).

Job-level detail for the runs above, all at `8d5dbb2`. The facts come from
GitHub's run metadata and logs on 2026-12-15.

### Jobs

| Job | Result | What the job did |
| --- | --- | --- |
| [CI lint](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081/job/151847172533) | success | Formatting, strict Clippy, and strict Clippy with the test-only fault-injection feature. |
| [CI test](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081/job/151847172516) | success | Bootstrapped the pinned inputs and verified the embedded Web bundle. Ran the workspace tests: 47 passed across seven result sets. Ran the release build and the release checks: 65 of 65 passed. Packaged the archive, verified its sidecar and `SHA256SUMS`, and ran `doctor` after extraction, which reported the environment OK. Ran the terminal restoration check. |
| [CI audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081/job/151847171664) | success | The dependency audit, qualified below. |
| [Live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127207/job/151847172356) | success | Built the Solana Foundation escrow example and checked it with `sbf-run`. |
| [Security Audit and SARIF](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127078/job/151847171977) | success | Built the demo programs, ran the audit campaign and uploaded the SARIF report. |
| [Scheduled Security Audit and SARIF](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49434665144/job/152168388963) | success | The same job on its weekly schedule. |

The workspace test count equals the 47 product tests the
[migration ledger](migration-status.md#test-locations) assigns to this
repository. The other 326 baseline tests belong to Framework and Scan.

### Linux x86-64 archive

The CI job retained the artifact
`tokenscope-linux-x86_64-8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533` until
2027-03-14. GitHub reports its artifact digest as
`sha256:c99a6b223ff2d3b3eb55aa3de3877b393208ba4c340636cca3bba53d7da41025`.
It is a review artifact. It is not a release asset.

An independent download on 2026-12-15 checked the archive without running it.
The sidecar matched the tarball SHA-256
`a52033dfa77fcf54ba8ec4f003de375baaf4e242fbb63e02f57ab0bded309f2d`, the
member paths were safe, and all six content checksums matched. That tarball
digest equals the Linux digest the migration ledger records for the cutover
revision. The binary is Linux x86-64 and was not executed on the macOS arm64
review host. The job's own `doctor` run covers execution.

| Content | SHA-256 |
| --- | --- |
| `tokenscope` | `d2426b8b1e77eab284082ff4fb79e537a3d6bce07e6024aa1668e96c9805f2ce` |
| `programs/demo_escrow_vulnerable.so` | `fe49e4303bd0ca67f3622f7627e23c435c1d59a638fe62a0e50c913341a2129d` |
| `programs/demo_escrow_corrected.so` | `ab852f66af893c8b201d1f6b20298d782e46fb84fe7a6e72068743131df1e71d` |
| `programs/demo_hook.so` | `a75ba188cfc63ee3c799126d48daff3813e5149c90a40089510d2640301c1dde` |
| `programs/demo_forwarder.so` | `a6311399052c49bd6607f3041487a18430b43fc2b57437aa170aaae37ed1e602` |

The job's `doctor` output reports the same four fixture digests and the bundled
Token-2022 ELF digest `b2a7ce1ea6dfbcbc5ccb0e7f48f7c61dced1a86582d1c7d2e059ac54ed612da4`.

### Dependency audit qualification

**Passes with conditions.** The audit job exited 0. That means the host lockfile
has no vulnerability outside the two exceptions below, under this policy and
the advisory database as fetched during that run. It does not mean the graph
has no advisory.

| Item | State |
| --- | --- |
| Tool | `cargo-audit` 0.23.0 from `cargo install cargo-audit --locked`, which takes the latest version at run time. The job fetched the advisory database during the run and loaded 1,645 advisories. A later run can differ. |
| Scope | The product `Cargo.lock` only, 516 crate dependencies. Framework CI audits its own host graph and four fixture lockfiles at its pin, and that job passed in [run 49261657804](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49261657804). The detached fuzz and Anchor demo lockfiles are in Framework, and no audit step in either CI workflow at these pins covers them. The [dependency review](dependency-review.md#local-audit-after-the-json-update) records their earlier local result, which still reports the Dalek advisory. |
| Exception 1 | `RUSTSEC-2026-0620`, `curve25519-dalek` 4.1.3, applied by the workflow guard only when the declared and active compiler are stable Rust 1.99.0, the lock has a single registry-sourced Dalek 4.1.3 entry, and no compiler override is set. The job printed the notice that the exception applied. It is maintainer-approved and temporary. Remove it when the pinned graph resolves a patched Dalek. The advisory is not resolved. [Rationale](dependency-review.md#dependency-audit) |
| Exception 2 | `RUSTSEC-2026-0387`, `crypto-bigint` 0.5.5, from [`.cargo/audit.toml`](../.cargo/audit.toml), with its justification in the dependency review. |
| Allowed warnings | Four unmaintained transitive packages with no patched release: `bincode` 1.3.3 (`RUSTSEC-2025-0141`), `derivative` 2.2.0 (`RUSTSEC-2024-0388`), `libsecp256k1` 0.7.2 (`RUSTSEC-2025-0161`) and `paste` 1.0.15 (`RUSTSEC-2024-0436`). [Owners and constraints](dependency-review.md#remaining-transitive-warnings) |
| Recurrence | The audit job runs on pushes to `main` and on pull requests. It has no schedule, so an advisory published later is not seen until the next run. The scheduled workflow is the SARIF campaign, not a dependency audit. |

Changing the compiler, the lockfile's Dalek entry or the exception conditions
removes the exception, and the audit then fails on the Dalek advisory.

## Supply-chain evidence

R15. The packaging script writes two generated evidence files beside every
archive, each with a checksum sidecar. The archive and its sidecar are
byte-identical to what the packager produced before. These files describe the
build. They do not vouch for it.

| Kind | What exists | State |
| --- | --- | --- |
| Generated evidence | A CycloneDX 1.5 SBOM and a build provenance record, written by [`scripts/package-release.py`](../scripts/package-release.py). | Produced by the CI test job on every run and kept with the archive as an Actions artifact. |
| Independent checks | `sha256sum -c` on all three sidecars, and a cross-check in the same job that reads `Cargo.lock` directly instead of the packager's path. | Runs in the CI test job. It checks consistency. It is the same job, not a third party. |
| Trusted attestation | **None.** Nothing signs the archive, the SBOM or the provenance. The provenance says `generated, unsigned` and carries `attestation: null`. | Not performed. It needs an owner decision on a signing identity and on publishing to a public transparency log, which cannot be undone. |
| Residual dependency risk | The advisories and exceptions in the [dependency review](dependency-review.md#dependency-audit). | Open. An SBOM lists components. It does not assess them. |
| Release publication | None. | No release exists. These files are not release assets. |

### What the files contain

- **SBOM** (`*.sbom.cdx.json`). The locked dependency graph of `tokenscope-cli`
  for the host platform. Each component has its name, version, package URL,
  declared license, the registry checksum from `Cargo.lock` and whether it ships
  (`required`) or is build-time only (`excluded`). Git dependencies carry their
  repository and full revision. It has no timestamp or serial number, so the same
  inputs give the same bytes.
- **Provenance** (`*.provenance.json`). The source revision and whether tracked
  files were modified, the `Cargo.lock` digest and the component pins from
  [`components.toml`](../integration/components.toml), each input's SHA-256, the
  archive and SBOM digests, and the build environment: platform, compiler,
  `cargo`, `cargo-build-sbf` and the CI run identifiers when run in CI.

### Pre-release qualification command (R15, R19, R20, V11)

`python3 scripts/qualify-release.py [--release-dir DIR] [--receipt FILE ...] [--c04 FILE --c06 FILE]` runs, offline, the strict
dependency review, the component-pin and lock verification, the evidence register, signature verification
(`sign-release.py verify`), checksum sidecars, and SBOM and provenance (`check-release-evidence.py`) for a packaged release. It reports
`PASS`, `FAIL`, `MISSING-EXTERNAL` (a maintainer key, an attributed independent clean-machine receipt for Linux and macOS, the C04 and
C06 receipts) or `NOT-RUN`. Exit `3` means nothing failed but the release is not qualified. It signs and publishes nothing.

### Release signing (R15)

For releases after `v0.2.0`, which stays unsigned and unchanged.

```sh
python3 scripts/sign-release.py sign <release directory> --key <maintainer key>
python3 scripts/sign-release.py verify <release directory>
```

`sign` writes `release.sha256` over every file, including archives, SBOMs and provenance, and an SSH
signature. `verify` accepts only a key listed in
[`integration/release-signers`](../integration/release-signers) and refuses a changed, missing or
extra file. It runs offline and writes to no public log. The signature is a maintainer's approval of
those bytes, **not a builder attestation**. GitHub artifact attestation would give one, but writes to
a permanent public log and needs the owner's authorization.

Before the first signed release: add a maintainer public key to `release-signers` in a reviewed
change, keep the private key off CI, sign, verify on a second machine and publish the two files with
the assets. R15 stays open until that happens. The list is empty today, so verification refuses.

### What the files do not show

- The SBOM comes from `Cargo.lock` and `cargo metadata`. It does not inspect the
  shipped binary.
- The four demo ELFs are built from Framework fixture sources with their own
  locks. Their dependencies are not in this SBOM. The embedded Web page is pinned
  by digest and has no entry.
- The compiler, `cargo-build-sbf` and platform-tools are recorded as build
  environment facts. They are not components.
- `locked_build` is declared by the workflow. The record cannot prove it.
- The build environment is self-reported. A different builder could report
  anything. That is why the provenance is generated evidence and not an
  attestation.
- The provenance does not use Framework's PROVENANCE-1 environment record (E14),
  which is merged in Framework and not adopted. The product pin predates it.

### Pinned dependencies

The packager refuses to run when any package in `Cargo.lock` comes from a
source other than the crates.io registry or a git URL with a full 40-character
revision, when a registry package has no locked checksum, or when the `Cargo.lock`
digest differs from `cargo_lock_sha256` in the integration manifest. The CI
cross-check repeats the pinning test from `Cargo.lock`.

### Verify a bundle

From the directory holding the archive and its evidence:

```sh
sha256sum -c *.sha256      # shasum -a 256 -c on macOS
```

That proves the files are the ones the sidecars name. The consistency checks the
CI job runs are in the "Verify packaged CLI and fixture checksums" step of
[`ci.yml`](../.github/workflows/ci.yml). They compare the provenance with
`Cargo.lock`, the SBOM with `Cargo.lock`, and the recorded revision with the
build. Nothing here replaces reviewing the dependencies themselves.

### Observed on 2026-12-15

Local, macOS arm64, a debug binary and a tree with the packager modified, at
product base `dd26cbe`. This is a check of the tooling, not release evidence.

- `Cargo.lock` lists 516 packages. The SBOM has 469 components: 457 ship and 12
  are build-time. 459 carry a registry checksum, nine are git dependencies on
  Framework and Scan revisions, and six declare no license.
- Every component and hash matched `Cargo.lock`. The SBOM, the provenance and the
  archive were byte-identical across two runs.
- The archive and its sidecar were byte-identical to the previous packager's
  output for the same inputs.
- The CI cross-check passed on untouched output. It failed on a wrong revision, on
  a tampered SBOM hash and on a provenance file claiming a signature.

Packaging now needs `cargo` and `rustc` on the path, and `git` when available.
A missing tool stops it with an error instead of skipping the evidence.

## Historical local candidate

> **Historical verification.** This paragraph is the original handoff text for a
> pre-migration local candidate. It is not the current baseline.

Local candidate `0.1.0-a6a52e0` uses source revision
`a6a52e0bd48b0c24610994a31932bde9c3dbd05b`. The package version is `0.1.0`.
The maintainer selects the public release version and tag.
[Integration evidence](development-status.md#checkpoint-43--gate-final-integration-verification)

## Draft release notes

For [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0), published 2026-12-17. The full list is in the
[changelog](../CHANGELOG.md).

- **Scanner results changed.** `ok` now means at least one amount was compared. Replays with nothing
  to compare are `not-compared` and do not count, so a scan can have no score where an earlier build
  showed 100. An earlier `ok` or 100 does not show that anything was compared.
- **Escrow scan exit codes.** A program's own refusal is no longer a violation; a failed `init` warns.
- **Required-property declarations** can be validated, recorded during `run` with a reason for each
  inapplicable position, and reported separately from campaign disposition.
- **Saved evidence** can be read and compared without running anything.
- **Verification.** Linux x86-64 and macOS arm64 archives. **No independent verification was done.**
  The maintainer verified the candidate themselves under a one-time exception.
- **Provenance** is unsigned and unattested. Checksums detect corruption, not who built a file.
- **Version label.** Reports name `tokenscope 0.1.0`, the Framework producer; the product is `0.2.0`.
- **Limits.** Pre-1.0. Generic execution has no memory ceiling or isolation. The HTTP provider is not
  accepted for production. Excluded positions were not evaluated. Nothing here is a certification.

## Local macOS arm64 distribution

> **Historical local verification** at candidate `a6a52e0`, before the
> migration. It was not re-run at `8d5dbb2`. The archive digest and local path
> describe that candidate only, and the archive was not published. At the
> current baseline, build the fixtures first with
> `python3 scripts/bootstrap-components.py`, which fills `target/sbf-programs`.

The source install and archive use Rust `1.99.0`, `cargo-build-sbf` `4.5.0`,
and Solana platform-tools `v1.58`. The archive uses the existing packager's
four demo ELFs and Apache-2.0 license. [Toolchain and fixture prerequisites](toolchain.md)

The source install and extracted archive passed `doctor`. The archive sidecar
and all six content checksums matched. The verified archive is stored locally
in `target/release-candidates/0.1.0-a6a52e0/dist/`. Its SHA-256 is
`09d3719557e79755b8dd4874f21630b03648c3bddf8691297fd196efe99cb502`.

To reproduce the archive, work from the repository root with cached
dependencies and the pinned fixtures built in `target/sbf-programs`.

```sh
candidate_dir=$(mktemp -d)
program_dir="$PWD/target/sbf-programs"
cargo install --path crates/tokenscope-cli --locked --offline \
  --root "$candidate_dir/source-install" --target-dir target
TOKENSCOPE_PROGRAM_DIR="$program_dir" "$candidate_dir/source-install/bin/tokenscope" doctor
python3 scripts/package-release.py --binary "$candidate_dir/source-install/bin/tokenscope" \
  --program-dir "$program_dir" --out "$candidate_dir/dist"
```

In the same shell, verify the sidecar before extraction. Check all installed
contents and run `doctor` from the extracted directory.

```sh
(
  set -eu
  archive=tokenscope-darwin-arm64.tar.gz
  (cd "$candidate_dir/dist" && shasum -a 256 -c "$archive.sha256")
  mkdir "$candidate_dir/unpacked"
  tar -xzf "$candidate_dir/dist/$archive" -C "$candidate_dir/unpacked"
  cd "$candidate_dir/unpacked/tokenscope"
  shasum -a 256 -c SHA256SUMS
  TOKENSCOPE_PROGRAM_DIR="$PWD/programs" ./tokenscope doctor
)
```

## Hosted status and remaining release gates

> **Historical** state of 2026-12-15. For what a candidate needs now, see the
> [qualification packet](#qualification-packet-r04-r19-v11).

State on 2026-12-15 for the current baseline.

| Gate | State |
| --- | --- |
| Release version, tag and publication | GitHub lists no release. A `v0.1.0` tag already exists. It is an annotated tag on [`6ab5128`](https://github.com/Zerovant-Labs/tokenscope/commit/6ab5128e9763c93671c63ad10418e69ef1e1aaaf), dated 2026-11-21, which predates the migration and every revision in this handoff. It identifies none of the evidence above. The [update policy](component-updates.md#versions-and-immutable-inputs) says never to move an existing tag, so choosing the version, tag and revision is a maintainer decision. |
| Private vulnerability reporting | The [GitHub API](https://api.github.com/repos/Zerovant-Labs/tokenscope/private-vulnerability-reporting) returned `{"enabled":false}` on 2026-12-09 and again on 2026-12-15. The maintainer needs to enable it, confirm a monitored contact, and record the confirmed channel in the [security policy](../SECURITY.md). [GitHub configuration instructions](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository) |
| Hosted verification | Passing at `8d5dbb2` for Linux x86-64, as the table above shows. No hosted archive exists for macOS arm64. |
| Dependency disposition | The hosted audit of the host lockfile passed at `8d5dbb2` under the maintainer-approved scoped exception for `RUSTSEC-2026-0620`, with four allowed warnings. The Dalek advisory is not resolved in the pinned graph. [Audit qualification](#current-hosted-evidence-and-audit-qualification) · [Dependency review](dependency-review.md#dependency-audit) |
| Distribution and private integration | Durable anonymous distribution, private CI provisioning and any visibility change stay owner gates. [Distribution policy](distribution-policy.md#visibility-gate-and-remaining-owner-decisions) |

### Historical hosted status (superseded)

Recorded on 2026-12-09 for candidate `a6a52e0`. The current gates above replace
these rows. They remain so that the earlier record stays readable.

| Gate | Evidence or required decision |
| --- | --- |
| Hosted verification | GitHub's default branch is at [`1f85c6a`](https://github.com/Zerovant-Labs/tokenscope/commit/1f85c6a7f08eaeb3d7512eab26dff85e41ed2ab7). Its [CI run](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48102505970) retained a Linux x86-64 package and failed the dependency audit. The workflow API returned no push or pull-request runs for `a6a52e0`. Final-candidate CI and Linux distribution verification are pending. |
| Dependency disposition | The final audit with RustSec database revision [`94bf588`](https://github.com/RustSec/advisory-db/commit/94bf588e60c2b4779286058de56a44d65725d6ec) reports Dalek `RUSTSEC-2026-0620` in the host, detached fuzz, and Anchor demo locks. The four lightweight fixture locks passed. The source install reported yanked `serde`, `serde_core`, and `serde_derive` at `1.0.229`. The Dalek disposition and install warnings remain open. [Dependency review](dependency-review.md) |
| Publication | The [GitHub Releases API](https://api.github.com/repos/Zerovant-Labs/tokenscope/releases) returned an empty list. Publication and the release version and tag remain maintainer decisions after the integration checks. |
