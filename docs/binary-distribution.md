# Binary-only distribution option

Status: **the intended future model, subject to licensing and publication requirements; not used for any publication.** It is the model for a future release that keeps the Framework and Scan sources private. **Current fact (checked 2026-12-19 with the GitHub API): `tokenscope`, `tokenscope-framework`, `tokenscope-scan` and `tokenscope-web` are public; only `tokenscope-integration` is private.** So "private" below describes the intended end state, which needs a visibility change that is not authorized (C07, deferred); until then the component sources are already readable by anyone, and this model protects nothing about them. Nothing in it publishes a source, changes a repository's visibility, creates a production signing key or releases anything. The existing `v0.2.0` public evaluation snapshot is unchanged and still what public CI verifies.

## What is offered

Per platform, one archive built privately from the pinned sources, with its checksum sidecars, SBOM, build provenance, third-party notices, release notes, changelog and a signature. The archive holds only the `tokenscope` program, `LICENSE`, `SHA256SUMS` and the demo program fixtures (`programs/*.so`). It holds no Framework, Scan or Web source, no manifest and no repository metadata. `scripts/check-binary-distribution.py RELEASE_DIR` checks exactly that, offline.

What would stay private in the intended model: the Framework and Scan repositories and their development, and the private Verify workflow that builds the archives. Today that workflow exists and builds the Linux archive; whether it is still needed once the sources are public is a separate decision. What the public repository already shows, and this option does not change: the product pins them by repository URL and revision in `Cargo.toml` and `integration/components.toml`.

## Third-party licence obligations

Checked against the 0.3.0-rc.1 SBOM (457 runtime components on macOS, 460 on Linux):

- **Permissive licences** (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, 0BSD, Unlicense, CC0 and their combinations) require keeping the copyright and licence notices with a binary distribution, and Apache-2.0 requires carrying any NOTICE text. The generated `THIRD_PARTY_NOTICES.txt` is how this is met. `scripts/third-party-notices.py` finds texts in the crate, in a licence-file path, in a licence directory, in a git checkout above the crate, and with `--fetch-upstream` in the upstream repository at the commit recorded in the crate's own `.cargo_vcs_info.json`. On this SBOM that leaves 3 of 457 components with no text found (`solana-bls12-381-syscall` 0.1.1, `solana-slot-hashes` 3.2.0, `void` 1.0.2), listed in the unresolved inventory for professional review. Before this change 118 had none.
- **No GPL, AGPL, LGPL, SSPL or EUPL** component is in the runtime set, so no source-disclosure obligation arises from a third party. One component (`MIT OR MPL-2.0`) can be taken under MIT.
- **Our own components.** TokenScope, Framework and Scan are Apache-2.0 (`LICENSE` in each repository). Apache-2.0 allows distributing a binary without its source. Their licence text is in the notices.
- **Six `mollusk-svm` crates** declare `license-file = "LICENSE"` and no SPDX expression. Their shipped LICENSE is an Apache-2.0 text, byte-identical to `LICENSE` in `anza-xyz/mollusk` at commit `c50d319fae6af473e050fc2caefb66d1233f5516`, the commit the crates record. The notices show them as "no SPDX expression declared; license-file: LICENSE" and the check lists them as resolved by licence file. That is a record of what the crates ship, not a legal conclusion, and no copyright holder is inferred.
- **Three components have no text** and need a person. What was found is in `docs/release-evidence/licence-investigation.json` and printed in the notices: `solana-bls12-381-syscall` 0.1.1 declares Apache-2.0 but its pinned upstream commit has no licence file applicable to it; `solana-slot-hashes` 3.2.0 declares Apache-2.0 but its pinned commit is not in the public repository and no tag matches; `void` 1.0.2 declares MIT, ships no licence file and records no commit. No text from another version or from a branch head is used in its place. The check reports these as REVIEW, not as a pass.

## Paths in the binaries

`scripts/release-rustflags.py` prints the `--remap-path-prefix` flags for a deterministic release build; the private archive workflow and local builds use it (`RUSTFLAGS="$(python3 scripts/release-rustflags.py)" cargo build --release --locked -p tokenscope-cli`). It remaps the home directory, Cargo registry sources, git checkouts (the private Framework and Scan checkouts become `/deps/<name>`, without hash or revision), the Rust standard library sources and the build root, and `--check BINARY` fails if the home directory or build root remains.

- **0.3.0-rc.1** (preserved, not distribution-ready under this option): the macOS binary embeds the builder's home directory 622 times, and both binaries embed private checkout identifiers.
- **0.3.0-rc.2** is built with the remapping on both platforms.
- **Remaining third-party paths.** The `mollusk-svm-programs-memo` crate ships the deployed SPL Memo program as compiled bytes, which contain a former developer's build paths (21 occurrences). Every version published (0.16.2 to 0.18.1, checked against the crates.io checksums) carries the same bytes, so a newer version does not help. Compiled third-party programs are not patched. The alternatives (building the Memo program from source with remapped paths, or loading it at run time instead of embedding it) change the Framework executor and are not decided here. The paths are listed in `docs/release-evidence/accepted-third-party-paths.json` and the checker reports them as accepted information, never as a pass.

## What this does to the release requirements

- **C04 (public verification)** cannot be met for a binary-only release: public CI cannot build sources that are not public. It stays an owner exception for each candidate, or a different public check is defined (verifying a published binary against its provenance and the private Verify receipt, by someone other than the builder). Neither is decided here.
- **R19 and V11** are unchanged: clean-machine receipts and an independent check of the evidence.
- **R15** is unchanged: a production maintainer key, in a reviewed change.
- `scripts/qualify-release.py` reports these as satisfied, excepted, missing or failed, never as one pass.

## To use this option

1. The owner decides to offer binaries without source and records C04's treatment.
2. Build with the path remapping above (`scripts/release-rustflags.py`), in the private workflow and locally.
3. Run `scripts/third-party-notices.py --fetch-upstream` per platform and resolve or accept the unresolved inventory.
4. Run `scripts/check-binary-distribution.py --accepted docs/release-evidence/accepted-third-party-paths.json` and resolve every FAIL; decide each REVIEW.
5. Qualify with `scripts/qualify-release.py`, sign with the production key, and publish only on the owner's explicit decision.

## Rollback

Nothing is published today, so there is nothing to roll back on a distribution channel; this is the procedure for when one exists.

- **Keep every released archive and its signed file list** (`release.sha256`, `release.sha256.sig`, SBOM, provenance, notices) in an append-only store, so a previous version can always be verified and reinstalled. Never rebuild or replace a published version; fix forward with a new version.
- **A user rolls back** by reinstalling the previous archive after verifying it as for any install (`scripts/qualify-install.py`, `sign-release.py verify`). The binary keeps no migrating state of its own; check the changelog for any on-disk format change between the two versions first.
- **The maintainer withdraws** a bad release by publishing a notice that names the version and its archive digest, marking it withdrawn in the release record, and, if a signing key is implicated, revoking it ([signer onboarding](release-signer-onboarding.md)). A withdrawn archive is not deleted from the record.
- **Not covered:** hosting, a download page, an update channel or notifying users; none exists.
