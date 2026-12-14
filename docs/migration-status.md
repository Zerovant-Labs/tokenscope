# Repository migration status

## Baseline and rollback

- The public [product repository](https://github.com/Zerovant-Labs/tokenscope)
  used `main` at [`fa7ab7eaa9c4ec49e2824dbb6528609cb955a835`](https://github.com/Zerovant-Labs/tokenscope/commit/fa7ab7eaa9c4ec49e2824dbb6528609cb955a835)
  when migration began. The authenticated operator verified administrative
  access, push access, merge commit support, and the absence of active rules
  for `main`.
- `backup/pre-multirepo-r1` points to the starting commit. The migration runs
  on `migration/ts-multirepo-r1` in a separate clone. The original checkout
  was on `main` with no tracked changes and one local untracked instruction
  file, which was left in place.
- The baseline revision has successful hosted [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48346370358),
  [Live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48346370277)
  and [TokenScope Security Audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48346370149)
  runs. The [development ledger](development-status.md) records 373 default
  Rust tests, nine opt-in test executions, and 65 release checks from the
  original workspace. These are baseline results.

## Ownership

The [path inventory](migration-inventory.tsv) accounts for all 290 files at the
starting commit. The component repositories were created empty with public
visibility. Publication is limited to audited history from the public source
and the migration changes for each component.

| Repository | Baseline paths | Owns |
| --- | ---: | --- |
| [TokenScope product](https://github.com/Zerovant-Labs/tokenscope) | 59 | CLI, TUI, HTTP service, packaging, product checks and documentation |
| [TokenScope Framework](https://github.com/Zerovant-Labs/tokenscope-framework) | 222 | Nine Rust crates, fixture sources and specs, fuzz workspace, framework examples and technical documentation |
| [TokenScope Scan](https://github.com/Zerovant-Labs/tokenscope-scan) | 8 | Scanner crate and tests |
| [TokenScope Web](https://github.com/Zerovant-Labs/tokenscope-web) | 1 | HTML, inline CSS/JavaScript and data favicon |

Component bootstrap files such as the license, toolchain and lint
configuration may be copied from the baseline. The product retains its
screenshots and demo presentation assets. The existing remote font stylesheet
is optional at runtime and the HTML uses fallback fonts. The independently
built product page must be available with the network disconnected.

## Test locations

Counts come from the [test job on the exact baseline](https://github.com/Zerovant-Labs/tokenscope/actions/runs/48346370358/job/148454456775).
They describe the tests each component must preserve.

| Owner | Default Rust tests | Other baseline executions |
| --- | ---: | --- |
| Framework | 302 | Nine opt-in instruction-location executions, including eight also exercised by the default suite. Detached fuzz smoke. |
| Scan | 24 | Two of the default tests use local, mocked RPC and built fixtures. |
| Web | 0 | HTML delivery and API behavior are exercised by product tests. Browser regressions are being added to the component. |
| Product | 47 | 65 release checks, archive and content checksums, extracted doctor, PTY restoration, live demo and SARIF workflows. |
| **Total** | **373** | |

## Checkpoints

| Phase | Status | Gate |
| --- | --- | --- |
| M0 | VERIFIED | Live HEAD, permissions, baseline workflow results, empty destination creation and exhaustive tracked path inventory verified |
| M1 | VERIFIED | Framework and Web passed standalone verification and merged. Their default-branch workflows passed |
| M2 | VERIFIED | Scan passed its locked build, strict Clippy and all 24 tests at the final Framework pin. Its PR and default-branch workflow passed |
| M3 | VERIFIED | Clean-checkout bootstrap, composed regressions, release archive verification and all hosted pull-request checks passed |
| M4 | VERIFIED | The product cutover merged through PR 12. Exact default-branch revisions and successful hosted runs are recorded below |

Framework and Web can proceed independently in isolated clones. Scan and
product consumers share the same Framework Git URL and full revision.
Product cutover waits for the verified component revisions. The product
retains the 4-ELF release archive and verifies the larger local test fixture
set separately. Fixture builds run one at a time. A check that cannot run
or fails remains an open gate.

GitHub operations follow [GitHub CLI repository creation](https://cli.github.com/manual/gh_repo_create)
and [Actions token scope](https://docs.github.com/en/actions/concepts/security/github_token).
Rust resolution follows [Cargo Git dependency rules](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-dependencies-from-git-repositories).

### M1 history import

The two isolated, path-filtered exports were compared with the baseline
tracked file modes and contents before upload. Redacted Gitleaks found
zero findings in either exported tree or reachable history. Framework
retains 97 filtered commits at
[`5cbbdaa2c579b5b13b39163121b5503031c268b3`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/5cbbdaa2c579b5b13b39163121b5503031c268b3)
and Web retains five at
[`fd24bd5dbf12cdd344ef8b929014abe068dca128`](https://github.com/Zerovant-Labs/tokenscope-web/commit/fd24bd5dbf12cdd344ef8b929014abe068dca128).
GitHub reported both as the initial default branch tips. These revisions
are the review bases for the standalone candidates. Product code still uses
its original in-tree component sources.

The [HTTP provider contract](http-contract.md) records the existing routes,
payloads, and request boundaries. Web's extracted HTML is byte-for-byte
identical to the baseline at SHA-256
`39b160d8eb7c3f861a011b024ee61e4a2f31334c0c066b56a50b336839268b22`.

### Standalone and composition evidence

| Component | Reviewed change | Exact input revision | Verification |
| --- | --- | --- | --- |
| Framework | [Framework PR](https://github.com/Zerovant-Labs/tokenscope-framework/pull/1) | `23cb3df2979ba32e4228f3223f372510533dfd6b` | [Final Framework CI](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49261657804). The local workspace passed 302 default tests, nine opt-in executions and a 30-second detached fuzz smoke. |
| Scan | [Scan PR](https://github.com/Zerovant-Labs/tokenscope-scan/pull/1) | `3a15ee1763fb1b9deeea8cc3ba98ded84578932b` | [Final Scan CI](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49261969863). All 24 tests passed locally with verified inputs. Both fixture tests failed against an empty fixture path. |
| Web | [Web PR](https://github.com/Zerovant-Labs/tokenscope-web/pull/1) | `11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8` | Five Chromium tests passed in the [PR workflow](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49257635409) and on [main](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49257950465). A clean checkout reproduced the original HTML bytes. |

Scan retains six path-filtered baseline commits, ending at
[`4e2457ef6630bcd2b430f47cecbdd391a8930565`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/4e2457ef6630bcd2b430f47cecbdd391a8930565).
The Scan export matched original file modes and contents. Redacted Gitleaks
scans of its reachable history and exported tree found zero findings.

The six regular ELFs reproduce the same checksum set from independent
source paths. The Anchor ELF contains a source path in the precompiled
platform-tools standard library, so the manifest pins independently observed
macOS arm64 and Linux x86-64 bytes. Both manifests pin the same IDL.
The [earlier Linux run](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49260599623)
recorded the Linux digest while enforcing the original checksum gate.
Detached fixture manifests now declare their own workspaces so clean
component checkouts also build when staged inside the product checkout.

The [integration manifest](../integration/components.toml) records the
component pins, artifact SHA-256 values, and composed Cargo.lock digest.
The four-ELF release package and the six-ELF development fixture set
have separate verification steps. The Anchor inputs remain local test
and demonstration artifacts.

### Product verification

- The product checkout resolved a single identity for each of its 11
  TokenScope packages. The Framework-only fuzz harness is the twelfth
  original crate. All 505 registry package identities in the product
  graph match the original lockfile.
- `python3 scripts/bootstrap-components.py` fetched the pinned Framework
  and Web revisions, rebuilt all six regular fixtures and reproduced the
  vendored Web digest. A repository-path check validated 287 links across
  the four repositories.
- `cargo fmt --all -- --check`, `cargo test --workspace --locked --offline`
  (47 tests) and strict locked Clippy passed. The fault-injection Clippy
  variant also passed.
- `cargo build --locked --offline --release -p tokenscope-cli` and
  `./scripts/release-check.sh target/release/tokenscope` passed all 65
  release checks. Archive and content checksums and extracted `doctor`
  passed. The Darwin arm64 archive digest was
  `f987e61b58e3bf8c8d34938025334147ba1c86c6cf7010d45dc1dd0bff4ab017`.
- A loopback smoke test served the pinned bytes at both HTML routes from
  the extracted binary with an empty working directory. Both packaging
  and `doctor` rejected an altered fixture. The existing Anchor demo and
  TUI terminal checks passed locally on the pinned build.

### M4 cutover and default-branch verification

[Product PR 12](https://github.com/Zerovant-Labs/tokenscope/pull/12) merged
the verified candidate `c4d18004b8094cdae1240404a8924eb512d7c2f2` into the
original product history. A fresh clone of the candidate started with an
empty build directory, rebuilt the pinned Web bundle and fixture set, and
resolved the locked Rust dependencies. The product merge tree matched that
verified candidate.

| Public repository | Verified `main` revision at cutover | Successful post-merge workflows |
| --- | --- | --- |
| [Product](https://github.com/Zerovant-Labs/tokenscope) | [`8d3fbade9b7141d5c54f02b256f7c4b552c5285f`](https://github.com/Zerovant-Labs/tokenscope/commit/8d3fbade9b7141d5c54f02b256f7c4b552c5285f) | [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49264522511), [Live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49264522612), [Security Audit and SARIF](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49264522486) |
| [Framework](https://github.com/Zerovant-Labs/tokenscope-framework) | [`e3e7ebfea92b641f6022a867dc7e0bd819cb0a27`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/e3e7ebfea92b641f6022a867dc7e0bd819cb0a27) | [Framework CI](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49263376311) |
| [Scan](https://github.com/Zerovant-Labs/tokenscope-scan) | [`52e6d1d44b71eae9c197960a81f383e6d0fdb812`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/52e6d1d44b71eae9c197960a81f383e6d0fdb812) | [Scan CI](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49263392219) |
| [Web](https://github.com/Zerovant-Labs/tokenscope-web) | [`30b4ca1334ba659ae47a0c058b00219bfd1c160a`](https://github.com/Zerovant-Labs/tokenscope-web/commit/30b4ca1334ba659ae47a0c058b00219bfd1c160a) | [Web CI](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49257950465) |

All four merge trees match their verified pull-request candidates.
The Linux x86-64 tarball from product CI verified at SHA-256
`a52033dfa77fcf54ba8ec4f003de375baaf4e242fbb63e02f57ab0bded309f2d`.
The binary, license and four fixture checksums matched the unpacked content.

The rollback ref [`backup/pre-multirepo-r1`](https://github.com/Zerovant-Labs/tokenscope/tree/backup/pre-multirepo-r1)
preserves the original product tree. The migrated code and artifact pins
are in the cutover merge. A rollback can use a normal revert of that merge.
