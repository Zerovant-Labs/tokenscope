# TokenScope documentation

| Topic | Start here |
| --- | --- |
| Project overview | [TokenScope README](../README.md) for the scope, quick start, and command groups. |
| Getting started | [Toolchain prerequisites](toolchain.md), [verified macOS source and archive installs](release-candidate.md#local-macos-arm64-distribution), and the [local escrow demo](demo.md). |
| Developer guides | [Generic targets](guides/generic-targets.md) for a declared SBF spec, batch checks, campaigns, and portable corpus replay. [Anchor escrow demo](../demo/README.md) for the bundled external example and its controls. |
| Architecture | [Architecture](architecture.md) for execution flow, crate responsibilities, and extension points. |
| Technical reference | [Formats and exit codes](../FORMAT.md), [invariant catalog](invariants.md), and [supported extensions](supported-extensions.md). |
| Security and assurance | [Security policy](../SECURITY.md) for disclosure, [threat model](threat-model.md) for execution assumptions, and [dependency review](dependency-review.md) for advisory dispositions. |
| Performance and verification | [Benchmarks](benchmarks.md) for measured runtime and memory, [CI workflow](../.github/workflows/ci.yml) for checks, and [release candidate](release-candidate.md) for distribution evidence. |
| Project maintenance | [Contributing](../CONTRIBUTING.md), [changelog](../CHANGELOG.md), [development status](development-status.md), and [roadmap](roadmap.md). |

## Verification commands

| Check | Entry point |
| --- | --- |
| SBF fixtures | [Build programs](../scripts/build-programs.sh) builds the escrow, hook, forwarder, and test-only share ledger with the pinned tools. |
| CLI and distribution | [Release check](../scripts/release-check.sh) exercises command and exit-code behavior. [Archive verification](toolchain.md#build-archive-verification) checks the shipped files and runs `doctor` after extraction. |
| Terminal restoration | [TUI terminal check](../scripts/check-tui-terminal.py) covers normal exit, errors, and signal handling. |
| Fuzzing | [Fuzz harness guide](../fuzz/README.md) documents the host fuzz targets and smoke runner. |
| SBF instruction locations | [Optional regression](roadmap.md#optional-sbf-instruction-locations) verifies observed PCs with the `sbf-coverage` feature. |
| SARIF and demo | [Audit workflow](../.github/workflows/tokenscope-audit.yml) and [demo workflow](../.github/workflows/live-demo.yml) show repository CI usage. |

## Interface screenshots

These captures show earlier scanner and reporting interfaces. For current
result semantics, use the [format reference](../FORMAT.md) and [supported scope](supported-extensions.md).

- [Terminal dashboard](../assets/screenshot-1-tui.png) · [CLI results](../assets/screenshot-2-cli-run.png) · [SARIF report](../assets/screenshot-3-sarif-report.png)
- [Scanner landing](../assets/screenshot-web-hero.png) · [Program profile](../assets/screenshot-web-scanner.png) · [Fee comparison result](../assets/screenshot-web-clean-100.png) · [Batch observations](../assets/screenshot-web-batch.png)
