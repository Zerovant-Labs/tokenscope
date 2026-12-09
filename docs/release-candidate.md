# TokenScope release candidate

Local candidate `0.1.0-a6a52e0` uses source revision
`a6a52e0bd48b0c24610994a31932bde9c3dbd05b`. The package version is `0.1.0`.
The maintainer selects the public release version and tag.
[Integration evidence](development-status.md#checkpoint-43--gate-final-integration-verification)

## Draft release notes

- Campaign reports distinguish held checks, violations, no applicable checks, and missing applicability evidence. Expected rejections are reported separately. Existing schema v1 files, outcomes, and CLI exit codes remain supported.
- The scan UI and CLI explain unscored comparisons and show informational notes. Generic batch output distinguishes configured checks from observed findings.
- Updated `serde_json` to `1.0.157` in the host workspace, fuzz harness, and Anchor demo locks. The pinned runtime's remaining audit findings are recorded in the [dependency review](dependency-review.md).
- The synthetic share-ledger fixture pair verifies the registered SBF campaign lifecycle locally, including reports, replay, minimization, corpus reuse, and serial and parallel agreement. The fixture sources and acceptance tests are for development. [Level 2 acceptance evidence](development-status.md#checkpoint-31--l2-a-shared-lifecycle)

## Local macOS arm64 distribution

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

| Gate | Evidence or required decision |
| --- | --- |
| Private vulnerability reporting | The repository's [public GitHub API](https://api.github.com/repos/Zerovant-Labs/tokenscope/private-vulnerability-reporting) returned `{"enabled":false}` on 2026-12-09. The maintainer needs to enable it, confirm a monitored security contact, and record the confirmed channel in the [security policy](../SECURITY.md). [GitHub configuration instructions](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository) |
| Hosted verification | GitHub's default branch is at [`1f85c6a`](https://github.com/Zerovant-Labs/tokenscope/commit/1f85c6a7f08eaeb3d7512eab26dff85e41ed2ab7). Its [CI run](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48102505970) retained a Linux x86-64 package and failed the dependency audit. The workflow API returned no push or pull-request runs for `a6a52e0`. Final-candidate CI and Linux distribution verification are pending. |
| Dependency disposition | The final audit with RustSec database revision [`94bf588`](https://github.com/RustSec/advisory-db/commit/94bf588e60c2b4779286058de56a44d65725d6ec) reports Dalek `RUSTSEC-2026-0620` in the host, detached fuzz, and Anchor demo locks. The four lightweight fixture locks passed. The source install reported yanked `serde`, `serde_core`, and `serde_derive` at `1.0.229`. The Dalek disposition and install warnings remain open. [Dependency review](dependency-review.md) |
| Publication | The [GitHub Releases API](https://api.github.com/repos/Zerovant-Labs/tokenscope/releases) returned an empty list. Publication and the release version and tag remain maintainer decisions after the integration checks. |
