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

## Checkpoints

| Phase | Status | Gate |
| --- | --- | --- |
| M0 | VERIFIED | Live HEAD, permissions, baseline workflow results, empty destination creation and exhaustive tracked path inventory verified |
| M1 | NOT STARTED | Extract and audit Framework and Web history, then verify and push both standalone candidates |
| M2 | NOT STARTED | Verify and push Scan against the verified Framework revision, and prepare the product consumers |
| M3 | NOT STARTED | Pin all inputs and verify a clean product checkout, the composed regression suite, and the hosted pull request |
| M4 | NOT STARTED | Merge through the pull request after required checks and reviews, then verify the final default-branch revisions |

Framework and Web can proceed independently in isolated clones. Scan and
product consumers share the same Framework Git URL and full revision.
Product cutover waits for the verified component revisions. The product
retains the 4-ELF release archive and verifies the larger local test fixture
set separately. Fixture builds run one at a time. A check that cannot run
or fails remains an open gate.

GitHub operations follow [GitHub CLI repository creation](https://cli.github.com/manual/gh_repo_create)
and [Actions token scope](https://docs.github.com/en/actions/concepts/security/github_token).
Rust resolution follows [Cargo Git dependency rules](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-dependencies-from-git-repositories).
