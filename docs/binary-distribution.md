# Binary-only distribution option

Status: **prepared, not decided and not used.** It is an option for a future release that keeps the Framework and Scan sources private. Nothing in it publishes a source, changes a repository's visibility, creates a production signing key or releases anything. The existing `v0.2.0` public evaluation snapshot is unchanged and still what public CI verifies.

## What is offered

Per platform, one archive built privately from the pinned sources, with its checksum sidecars, SBOM, build provenance, third-party notices, release notes, changelog and a signature. The archive holds only the `tokenscope` program, `LICENSE`, `SHA256SUMS` and the demo program fixtures (`programs/*.so`). It holds no Framework, Scan or Web source, no manifest and no repository metadata. `scripts/check-binary-distribution.py RELEASE_DIR` checks exactly that, offline.

What stays private: the Framework and Scan repositories and their development, and the private Verify workflow that builds the archives (the Linux archive is built there, because public CI cannot fetch the sources). What the public repository already shows, and this option does not change: the product pins them by repository URL and revision in `Cargo.toml` and `integration/components.toml`.

## Third-party licence obligations

Checked against the 0.3.0-rc.1 SBOM (457 runtime components on macOS, 460 on Linux):

- **Permissive licences** (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, 0BSD, Unlicense, CC0 and their combinations) require keeping the copyright and licence notices with a binary distribution, and Apache-2.0 requires carrying any NOTICE text. The generated `THIRD_PARTY_NOTICES.txt` is how this is met. `scripts/third-party-notices.py` finds texts in the crate, in a licence-file path, in a licence directory, in a git checkout above the crate, and with `--fetch-upstream` in the upstream repository at the commit recorded in the crate's own `.cargo_vcs_info.json`. On this SBOM that leaves 3 of 457 components with no text found (`solana-bls12-381-syscall` 0.1.1, `solana-slot-hashes` 3.2.0, `void` 1.0.2), listed in the unresolved inventory for professional review. Before this change 118 had none.
- **No GPL, AGPL, LGPL, SSPL or EUPL** component is in the runtime set, so no source-disclosure obligation arises from a third party. One component (`MIT OR MPL-2.0`) can be taken under MIT.
- **Our own components.** TokenScope, Framework and Scan are Apache-2.0 (`LICENSE` in each repository). Apache-2.0 allows distributing a binary without its source. Their licence text is in the notices.
- **Needs a person:** six `mollusk-svm` crates declare no licence expression in their metadata (an Apache-2.0 text is shipped with them, but the declaration is missing), and the three unresolved components above. The check reports these as REVIEW, not as a pass.

## Findings on the 0.3.0-rc.1 archives (not modified)

The archives were checked as built. They are preserved unchanged and are not distribution-ready under this option.

- **The macOS binary embeds the builder's home directory** (`/Users/<name>/…`, 622 times), from compiled-in source paths. The check fails it. The Linux binary, built on a hosted runner, does not.
- **Both binaries embed another person's home directory** (21 times), inside prebuilt Solana program binaries shipped by the `mollusk-svm-programs-*` crates. It is a third party's build path in their artefact, not ours to remap. The check reports it for review.
- **Both binaries embed file paths of the private Framework and Scan crates** (16 and 4 or 5 paths: crate and file names from panic locations, no source). This is information, and the owner decides whether it matters.

## Building without the builder's paths

A release build with the paths remapped removes the builder's home directory. Tested once on macOS arm64 (a scratch target directory, nothing published or replaced): the same `0.3.0-rc.1` source built with

```sh
RUSTFLAGS="--remap-path-prefix=$HOME=/home/builder \
  --remap-path-prefix=$HOME/.cargo/registry/src/<registry dir>=/cargo/registry \
  --remap-path-prefix=$HOME/.cargo/git/checkouts=/cargo/git \
  --remap-path-prefix=$PWD=/src" cargo build --release --locked -p tokenscope-cli
```

has no occurrence of the builder's home directory, still reports `tokenscope 0.3.0-rc.1`, and still embeds the 21 third-party paths and the private-crate file names (now as `/cargo/git/tokenscope-framework-…`). The Linux build in the private Verify workflow was not changed or rebuilt; adding the flag there is a change for the next candidate. A remapped build is a different binary, so it needs its own qualification.

## What this does to the release requirements

- **C04 (public verification)** cannot be met for a binary-only release: public CI cannot build sources that are not public. It stays an owner exception for each candidate, or a different public check is defined (verifying a published binary against its provenance and the private Verify receipt, by someone other than the builder). Neither is decided here.
- **R19 and V11** are unchanged: clean-machine receipts and an independent check of the evidence.
- **R15** is unchanged: a production maintainer key, in a reviewed change.
- `scripts/qualify-release.py` reports these as satisfied, excepted, missing or failed, never as one pass.

## To use this option

1. The owner decides to offer binaries without source and records C04's treatment.
2. Rebuild with the path remapping above, in the private workflow and locally.
3. Run `scripts/third-party-notices.py --fetch-upstream` per platform and resolve or accept the unresolved inventory.
4. Run `scripts/check-binary-distribution.py` and resolve every FAIL; decide each REVIEW.
5. Qualify with `scripts/qualify-release.py`, sign with the production key, and publish only on the owner's explicit decision.
