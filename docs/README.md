# TokenScope documentation

| Topic | Start here |
| --- | --- |
| Project overview | [TokenScope README](../README.md) for the scope, quick start, and command groups. |
| Getting started | [Toolchain prerequisites](toolchain.md), [verified macOS source and archive installs](release-candidate.md#local-macos-arm64-distribution), and the [local escrow demo](demo.md). |
| Developer guides | [Generic targets](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md) for a declared SBF spec, batch checks, campaigns, and portable corpus replay. [Anchor escrow demo](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/demo/README.md) for the bundled external example and its controls. |
| Repository composition | [Repository layout and bootstrap](repository-layout.md) and [migration evidence](migration-status.md). |
| Post-migration maintenance | [Closure evidence](post-migration-closure.md), [component versions and updates](component-updates.md), and [evaluation distribution/private CI design](distribution-policy.md). |
| Web and Scan | [HTTP v1 provider contract](http-contract.md), [Web fixtures](https://github.com/Zerovant-Labs/tokenscope-web/blob/main/docs/http-contract-v1.md), and [scanner API reference](https://github.com/Zerovant-Labs/tokenscope-scan/blob/main/docs/scanner.md). |
| Local operations (R3) | [Running and watching jobs](r3/m03.md). [OPS-1 contract](r3/m01.md): jobs, progress events and controls. [Job coordinator](r3/m02.md). |
| Architecture | [Architecture](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/architecture.md) for execution flow, crate responsibilities, and extension points. |
| Technical reference | [Formats and exit codes](../FORMAT.md), [invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md), and [supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md). |
| Security and assurance | [Security policy](../SECURITY.md) for disclosure, [threat model](threat-model.md) for execution assumptions, [service boundary](decisions/service-boundary.md) for local and hosted exposure, [assessment methodology](security/assessment-methodology.md) for engagement scope, evidence and review, and [dependency review](dependency-review.md) for advisory dispositions. |
| Required properties and evidence | [Declarations, `run --declaration` and the two-result report](../FORMAT.md#required-property-declarations), [recording design and record](decisions/required-property-evidence-integration.md), and [saved coverage view](development-status.md#tui15--coverage-evidence-view). |
| Configuration preview | [`tokenscope tui --spec`](decisions/local-generic-configuration.md#read-only-preview-as-implemented): read-only; generic execution in the terminal UI is disabled. |
| Local checks and CI scope | [Local verification and what hosted CI runs](local-verification.md). |
| Source restriction (C07) | [Migration readiness and exposure inventory](planning/c07-migration-readiness.md), `scripts/c07-inventory.py`. Prepared, not executed. |
| Release signers | [Onboarding, rotation and revocation](release-signer-onboarding.md), rehearsed with `scripts/rehearse-key-rotation.py`. |
| Local demonstration | [One command](guides/local-demo.md): stack, synthetic reviewer, engagement, review, remediation, retest, withdrawal, sanitized package. |
| Pilot walkthrough | [Scripted synthetic pilot flow](guides/pilot-walkthrough.md): findings, evidence review, remediation and retest. |
| Product website | Static site in `site/`, built offline by `scripts/build-site.py` from recorded component data (`site/data/SOURCES.json`); [deployment preparation](site-deployment.md) (domain, security headers, nginx). Nothing is published or hosted. |
| Verification records | [V08 applicability and required-property parity](development-status.md#v08--applicability-and-required-property-parity), [V09 import and report accuracy](development-status.md#v09--ui-import-and-report-accuracy), and [safe text rendering](development-status.md#d-v09-1--safe-text-rendering-corrected-across-the-composed-product). |
| Performance and verification | [Benchmarks](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/benchmarks.md) for measured runtime and memory, [CI workflow](../.github/workflows/ci.yml) for checks, and [release candidate](release-candidate.md) for distribution evidence. |
| Project maintenance | [Contributing](../CONTRIBUTING.md), [changelog](../CHANGELOG.md), [development status](development-status.md), and [roadmap](roadmap.md). |

## Verification commands

| Check | Entry point |
| --- | --- |
| SBF fixtures | The [fixture bootstrap](../scripts/bootstrap-components.py) verifies the pinned sources and builds the escrow, hook, forwarder, and test-only share ledger with the pinned tools. |
| CLI and distribution | [Release check](../scripts/release-check.sh) exercises command and exit-code behavior. [Archive verification](toolchain.md#build-archive-verification) checks the shipped files and runs `doctor` after extraction. |
| Terminal restoration | [TUI terminal check](../scripts/check-tui-terminal.py) covers normal exit, errors, and signal handling. |
| Fuzzing | [Fuzz harness guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/fuzz/README.md) documents the host fuzz targets and smoke runner. |
| SBF instruction locations | [Optional regression](roadmap.md#optional-sbf-instruction-locations) verifies observed PCs with the `sbf-coverage` feature. |
| SARIF and demo | [Audit workflow](../.github/workflows/tokenscope-audit.yml) and [demo workflow](../.github/workflows/live-demo.yml) show repository CI usage. |

## Link and example verification

D14, planning revision TS-R2-7CB93BB6-P01, at product
`8d16e18de34fd635a70e0b0309b1f3cdbde78377`. It reuses the
[migration's 287-link receipt](migration-status.md) and checks what changed since.

- Every relative link and anchor in the 52 tracked Markdown files resolves.
- The 15 `tokenscope` command lines in code blocks, outside planning and the development ledger,
  name existing commands and flags, and the example paths they name exist after bootstrap. Flags
  were checked against `--help`; the commands were not all executed.
- External links were not fetched.

Links that name an older revision on purpose are evidence pins and stay: the component ledger,
decision records, planning documents, the two security documents (each states the revision it was
reviewed against) and the roadmap's CI reference.

**Outstanding corrections**, outside this task's file claim:

| Where | Correction | Owner |
| --- | --- | --- |
| `FORMAT.md` | Links name Framework `2f14789` and Scan `4f3cfa1` as current; the pins are in the [component manifest](../integration/components.toml) | D12, blocked by R16 |
| [`reference/interfaces.md`](reference/interfaces.md) | Says Web links are at the pinned revision but names `11f9bc5` | D04's file |
| [`guides/tui.md`](guides/tui.md) | Does not describe `tui --spec` or the saved coverage view | D06's file |
| Embedded page | Links name Framework `df4d6e0`, Scan `ca42955` and product `c163615` | Web repository |

## Interface screenshots

These captures show earlier scanner and reporting interfaces. For current
result semantics, use the [format reference](../FORMAT.md) and [supported scope](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md).

- [Terminal dashboard](../assets/screenshot-1-tui.png) · [CLI results](../assets/screenshot-2-cli-run.png) · [SARIF report](../assets/screenshot-3-sarif-report.png)
- [Scanner landing](../assets/screenshot-web-hero.png) · [Program profile](../assets/screenshot-web-scanner.png) · [Fee comparison result](../assets/screenshot-web-clean-100.png) · [Batch observations](../assets/screenshot-web-batch.png)

- [Operations runbooks index](operations/README.md)
- [Incident response and operational runbooks](operations/incident-response.md)
- [Customer support](operations/customer-support.md)
- [Secure development review](security/source-review.md)
