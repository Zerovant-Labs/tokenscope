<a name="toolchain-and-installation-verified-procedure"></a>

# Toolchain and installation

The [release handoff](release-candidate.md) records the verified macOS arm64
source install and archive and links the hosted Linux x86-64 evidence. Use a
distribution matching your host operating system and architecture, and check
the [supported platforms](#supported-platforms) first.

## Supported platforms

A platform is listed as supported only when this repository records install
evidence for it: the revision, the procedure and the result. Evidence does not
carry across platforms or revisions. Listing a platform makes no commitment
about releases or support response. The maintainer selects releases.

| Platform | Source build and fixtures | Release archive | Install evidence | Status |
| --- | --- | --- | --- | --- |
| Linux x86-64 (Ubuntu 24.04 GitHub-hosted runner) | Release build with the locked graph and the pinned Rust, `cargo-build-sbf` and platform-tools, with fixtures from `scripts/bootstrap-components.py` | `tokenscope-linux-x86_64.tar.gz`: sidecar, `SHA256SUMS` and `doctor` after extraction | Product `8d5dbb2`, [CI run 49344127081](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081), [test job](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49344127081/job/151847172516). The tarball SHA-256 is `a52033dfa77fcf54ba8ec4f003de375baaf4e242fbb63e02f57ab0bded309f2d`. Its checksums were re-verified on an independent download without running it. [Details](release-candidate.md#current-hosted-evidence-and-audit-qualification) | **Verified, hosted, current baseline.** Distribution coverage is the runner image only. The minimum glibc is not measured. |
| macOS arm64 | `cargo install --path crates/tokenscope-cli --locked --offline` and fixtures built with `platform-tools-osx-aarch64.tar.bz2` | `tokenscope-darwin-arm64.tar.gz`: sidecar, six content checksums and `doctor` after extraction | Local, on the maintainer's host. Candidate `a6a52e0` before the migration: archive SHA-256 `09d3719557e79755b8dd4874f21630b03648c3bddf8691297fd196efe99cb502`. Migration product verification, before the cutover merge: 65 release checks, archive and content checksums and extracted `doctor`, with archive SHA-256 `f987e61b58e3bf8c8d34938025334147ba1c86c6cf7010d45dc1dd0bff4ab017`. The [migration ledger](migration-status.md#product-verification) records it. | **Verified, local and historical.** Not re-run at the current baseline. No hosted macOS run exists. |

### Unverified platforms

These have no install evidence. The archive names, the platform-tools asset and
the verification script in this document do not cover them. The script exits
for any host other than the two above.

| Platform | Note |
| --- | --- |
| macOS x86-64 | Unverified. |
| Linux arm64 | Unverified. |
| Other Linux distributions, musl and older glibc | Unverified. The archive was built and run on the Ubuntu 24.04 runner only. |
| Windows | Unverified. The packager has a `.exe` name branch only. No build, archive or `doctor` run is recorded. |
| BSD and other Unix hosts | Unverified. |

The container image for `serve` is a separate artifact. Its hosted check covers
the HTTP provider on Linux x86-64 and is not CLI platform evidence.
[Closure evidence](post-migration-closure.md)

The evidence above comes from the build environments themselves. It is not a
clean-machine installation by an independent party. That check, and any
published installation instructions per platform, remain pending tasks (R19 and
V11). Changing a platform's status needs new evidence recorded here.

## Prerequisites

| Component | Used for | Project version |
| --- | --- | --- |
| Rust, Cargo, `rustfmt`, and Clippy | Host builds and development checks | [`rust-toolchain.toml`](../rust-toolchain.toml) pins Rust 1.99.0. The workspace declares Rust 1.97 as its minimum. |
| `cargo-build-sbf` | Building the local SBF fixtures | `cargo install cargo-build-sbf --version 4.5.0 --locked` |
| Solana platform-tools | The SBF compiler and linker | [Anza platform-tools v1.58](https://github.com/anza-xyz/platform-tools/releases/expanded_assets/v1.58) |
| Python | Bootstrap and archive verification | Python 3.11 or later |
| Node.js | Rebuild and verify the vendored Web bundle | Node.js 22 or later |

Archive users need the system checksum and archive tools. Building from source
also needs the pinned Rust tools. Build the SBF fixtures to run the demos and
real-execution tests.

## Platform-tools

Download the release asset for your host and verify its published SHA-256
before extracting. The Linux x86-64 CI job verifies the digest pinned in the
[workflow](../.github/workflows/ci.yml). The macOS arm64 asset is
`platform-tools-osx-aarch64.tar.bz2`.

Extract the asset into `~/.cache/solana/v1.58/platform-tools` so the directory
contains `rust/bin/rustc`, or set `TOKENSCOPE_PLATFORM_TOOLS` to the directory
where the tools are staged. The fixture build script invokes the pinned
`cargo-build-sbf` with `--no-rustup-override`, `--skip-tools-install`, and
`--tools-version v1.58`. It selects the platform-tools compiler and clears
`RUSTFLAGS` for the fixture builds.

## Install from source

From the product root, use [the fixture build script](../scripts/build-programs.sh)
to populate `target/sbf-programs` and install the sample inputs. For a full
clean-checkout verification, including a Web rebuild, use
[the component bootstrap](repository-layout.md#clean-checkout).

```sh
./scripts/build-programs.sh
```

The script builds both escrow flavors, the hook, the forwarder, and both
test-only share-ledger flavors. The fixture crates use detached lockfiles.
Then install the host CLI into a chosen prefix and run `doctor` with the demo
ELFs available. Add `--offline` to the Cargo invocation when the locked
dependencies are cached.

```sh
install_prefix=$(mktemp -d)
program_dir=${TOKENSCOPE_PROGRAM_DIR:-"$PWD/target/sbf-programs"}
cargo install --path crates/tokenscope-cli --locked --root "$install_prefix" --target-dir target
TOKENSCOPE_PROGRAM_DIR="$program_dir" "$install_prefix/bin/tokenscope" doctor
```

Expect `doctor: environment OK` after the fixture checks and a real Token-2022
fee transfer. Use the installed executable in `$install_prefix/bin` and set
`TOKENSCOPE_PROGRAM_DIR` to the fixture directory when working from elsewhere.

## Build archive verification

The [CI test job](../.github/workflows/ci.yml) retains the archive and its SHA-256
sidecar after verifying the unpacked distribution. To package a local source
install, run this from the repository root in the same shell as the install.

```sh
bundle_dir=$(mktemp -d)
python3 scripts/package-release.py --binary "$install_prefix/bin/tokenscope" \
  --program-dir "$program_dir" --out "$bundle_dir"
```

The package includes the CLI, license, the two escrow ELFs, the hook and the
forwarder. The share-ledger pair is built for repository tests. Run the
following from the directory containing the archive and its sidecar, such as
`$bundle_dir` for the local build.

```sh
(
  set -eu
  case "$(uname -s)/$(uname -m)" in
    Darwin/arm64) archive=tokenscope-darwin-arm64.tar.gz
                  verify_checksum() { shasum -a 256 -c "$1"; } ;;
    Linux/x86_64) archive=tokenscope-linux-x86_64.tar.gz
                  verify_checksum() { sha256sum -c "$1"; } ;;
    *) printf 'Use an archive for the current host.\n' >&2; exit 2 ;;
  esac
  verify_checksum "$archive.sha256"
  extracted=$(mktemp -d)
  tar -xzf "$archive" -C "$extracted"
  cd "$extracted/tokenscope"
  verify_checksum SHA256SUMS
  TOKENSCOPE_PROGRAM_DIR="$PWD/programs" ./tokenscope doctor
  printf 'Verified installation at %s\n' "$PWD"
)
```

Use the executable from the printed directory and point
`TOKENSCOPE_PROGRAM_DIR` at its `programs` subdirectory when invoking it from
elsewhere. See the [quick start](../README.md#quick-start) for a local control
campaign.

## Notes from setup

- If `cargo-build-sbf --version` shows the builder bundled with an older Solana
  CLI, put the pinned builder's bin directory first on `PATH`. The Linux CI
  job installs `libssl-dev` and `pkg-config` for the builder.
- If `doctor` reports a missing demo, check `TOKENSCOPE_PROGRAM_DIR` or rebuild
  the local fixture directory. A generic spec's relative `elf_path` is resolved
  from the current working directory. [Generic target setup](https://github.com/Zerovant-Labs/tokenscope-framework/blob/main/docs/guides/generic-targets.md)
- RTK is an optional [development aid](../CONTRIBUTING.md#development-aids).
