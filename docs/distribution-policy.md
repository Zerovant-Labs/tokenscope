# Evaluation sources and private integration design

This closure prepares a source candidate and an integration design. It does
not change repository visibility, publish a release, create another repository,
or provision secrets. Existing Apache-2.0 source, its history and the upstream
MIT escrow license remain intact. Previously public source is not made
confidential by changing a repository setting.

## Public evaluation source candidate

The implemented candidate builds the existing CLI, TUI, scanner and embedded
Web page at the migration pins. No features, commands or protections are
removed to create an edition. Calling the candidate an evaluation edition
adds no new restriction to the existing licenses. A narrower edition or a
different license for future original work requires a separate owner decision.

[`scripts/package-evaluation.py`](../scripts/package-evaluation.py) exports:

- Committed product build inputs, scripts, documentation and Apache-2.0 license.
- Exact approved Framework, Scan and Web source trees under `component-sources`,
  including their licenses, notices and the Anchor example's upstream MIT license.
- All product Cargo registry/Git dependencies through `cargo vendor --locked`,
  retaining the vendored source and its license/copyright/notice files.
- Cargo source replacement configuration, without changing dependency selectors
  or the product lockfile, and a package/license inventory and source revisions
  in `EVALUATION-PROVENANCE.json`.
- Per-file `SHA256SUMS`, a normalized tar.gz and its SHA-256 sidecar.

The exporter uses committed, selected product paths; it exports no Git history,
Git configuration, local instruction files, engagement data, caches, keys,
credentials or build output. Component revisions must match the explicit
public allowlist as well as the integration manifest. Generated snapshots and
vendored sources live in the archive, not in the canonical repositories.

With Rust 1.99.0 and a C toolchain installed, extraction supports
`cargo build --frozen -p tokenscope-cli` from an empty Cargo home with no
network. This is a host executable build, not an offline claim for installing
Rust, rebuilding SBF fixtures or running the full fixture-based development
suite. Source for the fixtures is present; prebuilt demonstration ELFs are
not. RPC operations still need an RPC endpoint. The canonical Dockerfile
uses the original Git-based resolution and needs public dependency network
access at build time. The embedded UI is available without network at runtime.

Cargo's [vendoring](https://doc.rust-lang.org/cargo/commands/cargo-vendor.html)
and [source replacement](https://doc.rust-lang.org/cargo/reference/source-replacement.html)
preserve the locked source identity. The closure workflow assembles this
candidate anonymously with an empty home, verifies every content checksum,
then builds the extracted tree in a container with `--network=none`, an empty
Cargo home and a scrubbed environment. It does not restore dependency caches
or pass GitHub, registry or organization credentials to those processes.

The CI artifact is a **review candidate**, with 30-day retention. Actions
artifact downloads are not the proposed anonymous public distribution channel.
Before any visibility change, the owner must choose and authorize a durable,
anonymous download location, publish the approved source snapshot plus
checksums/licenses there, and verify an unauthenticated download and build
from that location. Do not rely on a future download from a private Git URL.
The currently public component repositories remain the working public source
arrangement until that replacement gate is satisfied.

## Authenticated private integration pipeline

The following is the implementation contract for the replacement private
pipeline. It remains unprovisioned pending the owner decisions below; the
public evaluation job is not a private-dependency fetch job.

| Stage | Required behavior and evidence |
| --- | --- |
| Trust boundary | Execute only reviewed commits in an owner-selected private integration repository/environment. Fork/public PR jobs have no private credentials. Do not use `pull_request_target` to execute untrusted code. Pin third-party actions to reviewed full SHAs. |
| Identity | Install a dedicated GitHub App on only the required private repositories, with Contents read and no write permissions. Store its private key in the protected private environment and its client/app identifier in configuration. The workflow's own `GITHUB_TOKEN` remains Contents read. |
| Fetch | Mint an installation token at job start with explicit repository scope. Use ephemeral `GIT_ASKPASS` and `CARGO_NET_GIT_FETCH_WITH_CLI=true` for HTTPS Cargo fetches and the bootstrap's Git subprocesses. Keep tokens out of URLs, manifests, logs and persistent Git config. Use fresh HOME/CARGO_HOME and disable shell tracing. |
| Freeze inputs | Fetch exact manifest/lockfile revisions, all target dependencies and pinned fixture/Web inputs. Verify the lock/source identities and artifact digests. Complete any source fetch for fixture sub-workspaces in this authenticated stage. Do not fall back to a public or floating branch when authorization fails. |
| Remove credentials | Revoke the installation token, delete the ephemeral askpass/key material in an always-run cleanup step, and build with a scrubbed environment. Install toolchains ahead of the isolated build. Use `--frozen` and no network for the host build; fixture builds need their separately prepared tools and locked caches. |
| Verify | Run component standalone gates plus composed product, fixture, HTTP, TUI, Docker and provenance checks. Require the existing advisory policy and record exact source SHAs, lock hash, image identity and artifact digests. Fail on missing/expired credentials or pin mismatch; do not silently skip private tests. |
| Retain | Keep private source, build caches, logs, findings, images and artifacts within that private trust boundary with explicit retention/access. No public cache or artifact upload from the private job. Use only disposable hosted runners or equivalently isolated private runners. |
| Promote public inputs | A separate reviewed export approval selects exact redistributable source revisions. Run the public exporter against that approved snapshot; independently prove anonymous source retrieval and credential-free build before publication. Never copy private CI logs, caches or a private source tree into a public artifact. |

GitHub documents the [App-based cross-repository authentication](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/making-authenticated-api-requests-with-a-github-app-in-a-github-actions-workflow).
An ordinary repository `GITHUB_TOKEN` is not a replacement for that App's
authorized access to other private repositories. Validate successful fetches
and explicit denial for an out-of-scope repository using the real App before
claiming this arrangement is verified. A design or a public anonymous fetch
does not prove private authorization works.

## Published evaluation source

Decided by the owner on 2026-12-17 (C02): the exact reviewed `5a3b421` evaluation source may be
redistributed with its existing licenses and third-party notices, and is kept while the matching
binaries are offered. Published (C03) on the [`v0.2.0` prerelease](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0), SHA-256
`ae633691848206203be8d2268060c4fcec03c4cf522821eb88fbdf9b9935a7f7`, with
`THIRD-PARTY-NOTICES.txt` (`ab01389860667f39409f5d33a93df0589b0c845a2410f270877c7cfd2ef42791`).
Both were downloaded without credentials and matched. The credential-free, no-network build of this
exact archive is [hosted run 50036049661](https://github.com/Zerovant-Labs/tokenscope/actions/runs/50036049661).
The retrieval was made by the maintainer's tooling, not an independent person.

## Public verification (C04)

The public `public-snapshot` job uses only that frozen archive, by the digest in
[`integration/public-snapshot.toml`](../integration/public-snapshot.toml). With no component Git
fetch and no credentials it downloads and checks the archive, builds the CLI with no network, builds
a container image with [`integration/snapshot.Dockerfile`](../integration/snapshot.Dockerfile) with
the compile step offline, and runs the container checks. It also checks, without fetching, that every
current pin has an export approval.

**Current-tree verification uses the same snapshot as its input.** Lint, tests, the live demo and the
invariant audit take component sources and vendored dependencies from the frozen archive
([`scripts/use-snapshot.py`](../scripts/use-snapshot.py)) and fetch no component repository. The
demonstration programs still fetch their own registry dependencies. Rebuilding the Web bundle from
source runs publicly only while the pinned Web revision is the snapshot's; otherwise it runs
privately, and public CI checks the bundle's digest.

**When pins move past the snapshot** (a new `Cargo.lock`, Framework or Scan pin), public CI cannot
build the tree. It audits the lock, and `gate` fails until a maintainer records a
`private-verification` status on the exact reviewed commit:

1. Run the private repository's **Verify** workflow with that commit.
2. Run its `scripts/handoff.sh <commit>` with your own GitHub login. It posts the status only if that
   run succeeded for that commit.
3. Re-run `gate`.

**Lean private verification.** The private **Verify** workflow first digests every build input of the commit
(each tracked file except documentation, by path, mode and blob, plus the verifying workflow). A successful run
within 7 days whose receipt has the identical digest and every required check is reused: a short job writes a new
receipt that names the run it relies on, and nothing is rebuilt. Any change to source, `Cargo.lock`, a component
pin, a script or a workflow gives a different digest and runs in full, so dependency updates, component adoption
and security-relevant changes are always verified. `fresh=true` disables reuse and caches for a release
candidate. Tool, crate and `target` caches hold public material only; component sources are never cached. The
digest rules live in the private repository, not in the commit under test. Measured on 2026-12-17: an uncached
full run took 26m34s before and 20m39s with the new workflow cold; a reuse run took 24 s. A run with a warm cache
and a real change has not been measured, and no routine target under five minutes is claimed.

No credential reaches public CI. `gate` accepts the status only from a named maintainer. A pull
request that edits the workflows can change its own checks; review remains the control for that.

## Private integration (C05, C06)

`Zerovant-Labs/tokenscope-integration` is private, accessible to the two organization owners, with
forking off and a read-only workflow token. A dedicated GitHub App, installed on selected
repositories, holds read access to contents and metadata and no events. Its client ID is a
repository variable and its key a repository secret. The manual **Rehearsal** workflow implements
the stages above.

**Limits of the environment.** On the Free plan the key has no environment gate, reviewer or branch
rule. The organization's default repository permission is `admin`, so any member added later would
get full access.

### Rehearsal receipt (C06), 2026-12-17

Private run `50049675431`, passed. Redacted: no token, key, log or private path is reproduced.

| Item | Result |
| --- | --- |
| Product revision | `fcbaa94e5c8e15c63cf6160d4a6e68a7af88872f` |
| Framework, Scan, Web pins | `c263de2231d70c2d06ce0b5377e0b88d6203db20`, `66b3105b3627e7ffdfc9a2a6ccdabc592d3d2a82`, `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa`, each fetched with the App identity |
| Installation | Exactly three repositories, no write permission |
| Out-of-scope private read | Denied |
| Write with the job token | Refused, `403` |
| Token after revocation | Invalid; no credential file left |
| Build | From the assembled export with no network; container checks passed, embedded page `277a51ae…a6fe` |
| `Cargo.lock` | `7866949f938452b85175ba221aa5cf1392bd73d63efd87c95886bacaa08661eb` |
| Export and binary SHA-256 | `357d111b1b38ec58f0f375b95bd90bff33b53e2690bf03980b6ef4b9574aabb2`, `f9c3776ba3599657bbb336dc166b721b14570c555638d0cfd9a94e091e3f64f3` |
| Private artifact | Receipt, container evidence and binary; `401` without credentials; expires 2027-01-16 |
| Missing credential | An earlier run without the key stopped before any step and verified nothing |

**Not proven.** The components were public, so the rehearsal does not show that retrieval *requires*
the App. It ran no lint, tests, audit, live demo or fixture build: those still run only in public CI
and must be moved before C07.

## Visibility gate and remaining owner decisions

Keep all four repositories at their current visibility until **both** the
durable anonymous public distribution and the real private authentication/
integration gates pass. This closure does not authorize a visibility change.

| Owner decision | Required next evidence |
| --- | --- |
| Accept the full current public source snapshot as the evaluation scope, or specify a narrower future boundary | Reviewed redistribution allowlist; complete source/license notices preserved. The candidate uses only the exact revisions in the [M04-10 approval record](decisions/m04-10-evaluation-export-approval.md). |
| Choose the anonymous distribution location and retention policy | Authorized publication, stable URL, independent anonymous download, checksum verification and empty-cache build. No public release is published by this closure. |
| Choose the private integration repository/environment and maintainers | Owner-approved location/access, protected environment and reviewed workflow; no new repository is created by this closure. |
| Provision the least-privilege GitHub App and approve action SHAs | Successful exact-pin private fetch, out-of-scope denial, token cleanup, isolated build and private artifact-access verification. No secrets are provisioned here. |
| Approve a future component/product release | Independent SemVer/tag/changelog decisions under the [update policy](component-updates.md); archive retention and all third-party notices reviewed before binary/image publication. |

Stop at these decisions. Preserve the migration evidence and pins; there is
no new extraction, history rewrite, compatibility expansion or feature work.

## C07 readiness (not authorized)

Making `tokenscope-framework`, `tokenscope-scan` and `tokenscope-web` private is **not authorized**.

### What changes on the Free plan

[Plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans) ·
[Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions) ·
[Visibility](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/setting-repository-visibility)

| Area | Effect |
| --- | --- |
| Branch and tag rules | **Lost** on private repositories. GitHub answers `403 Upgrade to GitHub Pro` for rulesets on the private integration repository. |
| Secret scanning, push protection, private vulnerability reporting | Lost or unavailable for the private components |
| Actions | Private runs draw on about 2,000 Linux minutes a month and 500 MB of artifact storage, shared by the organization. A product **Verify** run takes about 30 minutes. |
| Existing public copies | Remain public: history already cloned, the published source snapshot and any public fork. Stars and watchers are erased. |
| Public builds of `main` | Building from Git, the canonical Dockerfile and the README's source instructions stop working for the public once pins move. Only the published snapshot builds. |
| Links | Public pages and documents that link component repositories return 404 to the public |
| Scan CI | Checks out Framework with the default token and would fail. It needs the App identity or a move into the integration repository first. |

### Readiness

| Check | State |
| --- | --- |
| Maintainer access | Both owners hold admin on all repositories |
| Public CI without component repositories | Done for the product |
| Private verification | **Verify** workflow with an exact-commit handoff: `scripts/handoff.sh` requires a successful run and receipt for that SHA before posting `private-verification`, and `gate` accepts it only from a maintainer. A push whose tree differs from the verified head needs its own status. |
| Scan CI credential | **Open** |
| Loss of branch rules, scanning and reporting | **Owner decision** |

### Cutover, when authorized

1. Freeze merges. Record each repository's `main` SHA, visibility and rulesets.
2. Give Scan CI its Framework credential and pass it once.
3. Change one repository at a time: Web, then Scan, then Framework
   (`gh repo edit Zerovant-Labs/<repo> --visibility private --accept-visibility-change-consequences`).
4. After each: run that repository's CI, then **Verify** on the product `main`, and confirm the public
   product CI still passes.
5. Confirm anonymous access returns 404 and the published snapshot still builds.

**Rollback.** Set visibility back to `public`, confirm the rulesets apply again, re-enable secret
scanning, push protection and vulnerability reporting, and re-run CI. Public forks detached by the
change are not reattached, and erased stars and watchers do not return.
