# TokenScope documentation

| Topic | Start here |
| --- | --- |
| Project overview | [TokenScope README](../README.md) for the scope, quick start, and command groups. |
| Getting started | [Toolchain prerequisites](toolchain.md), [verified macOS source and archive installs](release-candidate.md#local-macos-arm64-distribution), and the [local escrow demo](demo.md). |
| Developer guides | [Generic targets](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md) for a declared SBF spec, batch checks, campaigns, and portable corpus replay. [Anchor escrow demo](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/demo/README.md) for the bundled external example and its controls. |
| Repository composition | [Repository layout and bootstrap](repository-layout.md) and [migration evidence](migration-status.md). |
| Post-migration maintenance | [Closure evidence](post-migration-closure.md), [component versions and updates](component-updates.md), and [evaluation distribution/private CI design](distribution-policy.md). |
| Web and Scan | [HTTP v1 provider contract](http-contract.md), [Web fixtures](https://github.com/Zerovant-Labs/tokenscope-web/blob/main/docs/http-contract-v1.md), and [scanner API reference](https://github.com/Zerovant-Labs/tokenscope-scan/blob/main/docs/scanner.md). |
| Architecture | [Architecture](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/architecture.md) for execution flow, crate responsibilities, and extension points. |
| Technical reference | [Formats and exit codes](../FORMAT.md), [invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md), and [supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md). |
| Security and assurance | [Security policy](../SECURITY.md) for disclosure, [threat model](threat-model.md) for execution assumptions, [service boundary](decisions/service-boundary.md) for local and hosted exposure, [assessment methodology](security/assessment-methodology.md) for engagement scope, evidence and review, and [dependency review](dependency-review.md) for advisory dispositions. |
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

## Interface screenshots

These captures show earlier scanner and reporting interfaces. For current
result semantics, use the [format reference](../FORMAT.md) and [supported scope](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md).

- [Terminal dashboard](../assets/screenshot-1-tui.png) · [CLI results](../assets/screenshot-2-cli-run.png) · [SARIF report](../assets/screenshot-3-sarif-report.png)
- [Scanner landing](../assets/screenshot-web-hero.png) · [Program profile](../assets/screenshot-web-scanner.png) · [Fee comparison result](../assets/screenshot-web-clean-100.png) · [Batch observations](../assets/screenshot-web-batch.png)
