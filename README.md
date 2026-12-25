![TokenScope logo](assets/tokenscope-logo.svg)

# TokenScope

TokenScope tests Solana SBF programs against declared properties in a pinned
Mollusk SVM. It executes the bundled Token-2022 program and records account
state, execution outcomes, and evidence for each applicable check.

[Documentation](docs/README.md) · [Quick start](#quick-start) · [Local demo](docs/demo.md) · [Contributing](CONTRIBUTING.md)

<a name="installation--cicd-integration"></a>
<a name="1-line-cli-install"></a>
<a name="verified-build-archives"></a>

## Quick start

Use the pinned Rust and SBF tools to build from source, or extract a verified
archive for your platform. Put `tokenscope` on `PATH` and make the demo ELFs
available through `target/sbf-programs` or `TOKENSCOPE_PROGRAM_DIR`.
[Clean checkout and component pins](docs/repository-layout.md) · [Toolchain prerequisites](docs/toolchain.md) · [Verified macOS source and archive installs](docs/release-candidate.md#local-macos-arm64-distribution)

```sh
tokenscope doctor
out_dir=$(mktemp -d)
tokenscope run --target demo-escrow-corrected --count 0 --out "$out_dir"
```

`doctor` checks the environment and executes a Token-2022 fee transfer. The
corrected escrow campaign writes its trace and reports under the chosen output
directory and exits 0. Expected and unexpected instruction rejections appear
in the execution record. [Escrow walkthrough](docs/demo.md)

<a name="test-your-own-program-no-rust-code"></a>

## Commands

| Workflow | Commands and scope |
| --- | --- |
| Campaigns | `run`, `replay`, `minimize`, and `corpus` work with the built-in escrow targets and registered generic specs. Guided generic generation explores bounded prefixes of declared calls. Minimization preserves the reproduced invariant. |
| Generic SBF | `sbf-run` executes declared calls, observes account fields, and evaluates declared batch checks. `sbf-session` exposes the generic adapter as a JSON-RPC worker over stdio. |
| Profiling and fee comparisons | `scan` reads RPC program metadata and bytecode. AutoScan evaluates applicable Token-2022 fee comparisons for supported targets. `serve` exposes the scanner UI and batch API. |
| Reports and TUI | `report` renders saved campaigns as text, JSON, Markdown, JUnit, or SARIF. `tui` provides an interactive terminal view. |

Run `tokenscope <command> --help` for flags and defaults.
[Generic target guide](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md) · [Artifact and exit-code reference](FORMAT.md)

<a name="repository-layout"></a>
<a name="solana-ecosystem-integration"></a>
<a name="why-solana"></a>
<a name="how-is-token-2022-uniquely-tested"></a>

## Architecture

The adapter provisions a target, the executor runs SBF and captures state,
and the engine evaluates and reports the applicable invariants. The 12 Rust
crates span three repositories and separate execution, models, generation, reporting, and user
interfaces. The registry has six core invariants and 13 with `--extended`.
`INV-PRIV-001` is available through separate registration.
[Architecture and crate responsibilities](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/architecture.md) · [Invariant catalog](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/invariants.md)

## R3 / Local operations

In development. `tokenscope jobs serve` runs escrow campaigns as local jobs on `127.0.0.1`, and
`tokenscope jobs` starts, follows, cancels and resumes them from the command line or the terminal view.
[Guide](docs/r3/m03.md) · [operation contract](docs/r3/m01.md) · [job coordinator](docs/r3/m02.md)

## R3 / Transactions and reference

In development. `tokenscope runtime` shows saved EXEC-1 execution records: what a backend can do, and
the stage, fee, nonce and balance changes of one execution. It compares two observations field by
field, on the command line or in the terminal. It runs no transaction. [Guide](docs/r3/b2.md)

<a name="execution-boundaries-and-security-model"></a>

## Limitations

Evidence applies to the recorded paths, input states, and checks. AutoScan
scores only applicable fee comparisons. A campaign with zero applicable
verdicts supplies execution evidence only.

The local SVM uses the bundled Token-2022 ELF and models signer and account
privileges at the instruction and transaction level. Inspect the extension
matrix and threat model for coverage and validator boundaries. Optional SBF
instruction locations record observed PCs. Guided campaigns select inputs
using declared prefixes or scenario dimensions.
[Supported extensions](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/supported-extensions.md) · [Threat model](docs/threat-model.md) · [Optional instruction locations](docs/roadmap.md#optional-sbf-instruction-locations)

<a name="the-demonstration"></a>
<a name="live-demo-a-program-tokenscope-did-not-write"></a>
<a name="devnet-deployments"></a>
<a name="showcase-video-and-demo"></a>
<a name="interface--execution-screenshots"></a>
<a name="live-web-scanner--api-zero-setup"></a>

## Demos and showcase

- Compare the local escrow fixtures and inspect replay and report artifacts. [Local escrow demo](docs/demo.md)
- Read the bundled Solana Foundation Anchor escrow demo and its controls. [Demo documentation](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/demo/README.md) · [CI demo](https://github.com/Zerovant-Labs/tokenscope/actions/workflows/live-demo.yml)
- View the original project showcase. [Video](assets/tokenscope-showcase.mp4) · [GitHub video](https://github.com/user-attachments/assets/9d5a5c23-4715-4365-a486-77e84d1d793d) · [Interface screenshots](docs/README.md#interface-screenshots) · [Hosted scanner](https://tokenscope.79-137-204-191.nip.io/)

<a name="roadmap"></a>
<a name="verification-scripts"></a>
<a name="github-actions-workflow-zero-config-security-gate"></a>

## Status and verification

**Current.** [`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0) is published as an **early evaluation prerelease** on
[`5a3b421`](https://github.com/Zerovant-Labs/tokenscope/commit/5a3b421a046dde861898eac5365467e1f5073d92), with Framework `c263de2`,
Scan `67fa1ef` and Web `bbd298a`. Its archives are unsigned and not independently verified, and
property coverage is limited. The [release handoff](docs/release-candidate.md) separates local,
hosted and published evidence. It does not describe the deployment behind the hosted scanner link
above, which this repository does not record.

**Historical.** The original workspace baseline passed **373 default Rust tests**, nine opt-in
executions and 65 release checks before the component migration.
[Migration and verification](docs/migration-status.md)

See the [roadmap](docs/roadmap.md) for the Level 1 and Level 2 gates and the
later technical milestones. The [docs index](docs/README.md) links the
verification commands, contribution workflow, and security policy.

## License

TokenScope is released under [Apache-2.0](LICENSE). The bundled Solana
Foundation Anchor escrow example retains its [upstream MIT license](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/demo/escrow-anchor/LICENSE).
