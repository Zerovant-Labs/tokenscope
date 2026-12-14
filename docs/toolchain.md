<a name="toolchain-and-installation-verified-procedure"></a>

# Toolchain and installation

The [release handoff](release-candidate.md) records the verified macOS arm64
source install and archive and links the hosted Linux x86-64 evidence. Use a
distribution matching your host operating system and architecture.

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
