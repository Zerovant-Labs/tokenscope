# Component versions and product updates

This policy applies after TS-MULTIREPO-R1. The migration and its history are
complete. Product, Framework, Scan and Web remain independently owned
repositories. Their build inputs are pinned in
[`integration/components.toml`](../integration/components.toml).

## Versions and immutable inputs

Each repository versions its own public interface with SemVer. Rust packages
currently report `0.1.0`; this closure does not issue a new release or create
tags. While a component is below 1.0, an incompatible public API change
increments its minor version; compatible fixes increment its patch version.
From 1.0 onward, incompatible changes increment the major version, compatible
additions the minor version, and fixes the patch version. Framework's public
Rust types and features, Scan's public API, Web's HTTP consumer expectations,
and the product's CLI, exit codes and distribution layout are interfaces.

When an owner authorizes a release, use an immutable `vMAJOR.MINOR.PATCH` tag
in that repository, matching its package or bundle version and a changelog
entry. Never move an existing tag. The product release has its own version;
it does not imply that all components share that version. A tag helps users
identify a release; a full Git revision remains the build input. Never replace
the existing full `rev` pins with a tag selector, branch or version range.

HTTP contract version 1, artifact schema versions, the integration manifest
version and the evaluation archive format version are separate contracts.
A component version bump does not silently bump a schema. Incompatible
contract changes need an explicit compatibility/migration decision and tests
in both provider and consumer before the product adopts them.

## Update procedure

1. Implement the component change in its owning repository through a normal
   PR. Record its version impact, changelog and exact tested revision. Run
   that component's standalone checks. Preserve public attribution and licenses.
2. If Framework changes, update Scan to the same Framework URL and full
   revision first, verify it, then select the Scan revision for the product.
   All composed Rust types must resolve to one Framework identity. Web may
   update independently when it still implements the recorded HTTP contract.
3. In one product integration PR, update affected Cargo selectors and the
   resolved `Cargo.lock`, `integration/components.toml`, lock digest, Web
   bundle/checksum, and fixture manifests as applicable. Framework and its
   fixture revision must agree. Never regenerate unrelated dependencies or
   broaden the scoped advisory exception as part of an update.
4. Run metadata/digest verification, clean-checkout bootstrap and the affected
   component checks. Product CI owns formatting, both Clippy variants,
   composed tests, release/archive/doctor checks, terminal restoration,
   live demo and SARIF. The closure workflow also verifies Docker and the
   approved evaluation source build when their inputs change. Record the
   aggregate test locations; the product alone has 47 baseline Rust tests.
5. Merge only after required checks/reviews pass on the selected revisions.
   Verify workflows at the resulting product `main` SHA and retain source
   and artifact hashes with the release evidence. Revert the integration
   commit normally if adoption fails; do not rewrite component history.

## Public export approval is separate

[`integration/evaluation-sources.toml`](../integration/evaluation-sources.toml)
allows only the exact public component revisions an owner approved. A dependency
update alone must not authorize publishing new private source. If the
component pin changes, the current evaluation exporter fails closed until
an owner separately reviews redistribution rights and the source boundary,
and approves a new allowlisted revision in a reviewed PR. Public CI must
never acquire private credentials to work around this failure.

A future private product update and an older public evaluation snapshot may
therefore have different pins. Keep each snapshot's original lockfile,
source manifest, provenance and checksums together. Do not rewrite either
snapshot to make their build identities appear equal.

## Adoption ledger

Each row is one M04 batch. Previous pins stay recorded so a normal revert
restores them.

| Batch | Framework and fixtures | Scan | Web | `Cargo.lock` SHA-256 | Previous pins |
| --- | --- | --- | --- | --- | --- |
| M04-2 (TS-R2-7CB93BB6-P01) | [`df4d6e0`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/df4d6e09471a72a64b0621bd55d1bf4a126cff58) | [`ca42955`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/ca429554cfc4ffd270457cdb3877fe0850f3baea), merge of Scan PR 10 (COMPOSE-1) | unchanged, [`11f9bc5`](https://github.com/Zerovant-Labs/tokenscope-web/commit/11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8) | `d83d50d0…db6e3` | Framework `23cb3df`, Scan `3a15ee1`, lock `d722e7ba…6924` |
| [M04-3 candidate](#m04-3-candidate) (TS-R2-7CB93BB6-P01) | `2f14789` | `4f3cfa1` | `e2a97ec` | `3ef9b318…ff838` | M04-2 pins above, lock `d83d50d0…db6e3` |

### M04-2

The three fixture checksum manifests are byte-identical at `df4d6e0`, so their
pinned digests did not change. Every `tokenscope-*` Framework package in the
lock resolves to the single `df4d6e0` source, and `tokenscope-scan` depends on
that same identity. The Web bundle and its digest are untouched.

**Evaluation export.** `integration/evaluation-sources.toml` approves
`df4d6e0`, `ca42955` and `11f9bc5` by the owner decision in
[M04 · Evaluation export approval](decisions/m04-evaluation-export-approval.md).
Before it, the exporter failed closed for this composition, as designed. The
allowlist holds one revision per component, so the older pair is no longer
exportable from `main`. Its snapshot stays valid with its own lockfile.

### M04-3 candidate

TS-R2-7CB93BB6-P01, product base `ae0c73bcbad557bd3373993365d27730b26058e8`.
Owner acceptance is pending. The same three merged revisions below are the **proposed
evaluation sources** for a separate redistribution review. Each merge tree matches
its tested PR head. Both hosted runs passed for each component.

| Component and handoff | Selected main revision | Tested head and hosted receipts |
| --- | --- | --- |
| [Framework #31](https://github.com/Zerovant-Labs/tokenscope-framework/pull/31) and fixtures, [HANDOFF-1](https://github.com/Zerovant-Labs/tokenscope-framework/blob/2f14789c5fb161cd155032805d57f07c7d0a1b3b/docs/specifications/declaration-identity.md#handoff-1-consumer-amendments) | `2f14789c5fb161cd155032805d57f07c7d0a1b3b` | [da359abd779aca192fe630ef0fe014161fb42437](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49742782308) · [main](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49743777394) |
| [Scan #11](https://github.com/Zerovant-Labs/tokenscope-scan/pull/11), [X28](https://github.com/Zerovant-Labs/tokenscope-scan/blob/4f3cfa1d08d80d468210b13c43f28754fd58d6cd/docs/scanner.md#declaration-identity-handoff) | `4f3cfa1d08d80d468210b13c43f28754fd58d6cd` | [fa120a3016c0fb9facd42f984bb7434174b892c0](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49745578407) · [main](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49747306936) |
| [Web #15, WEB10 and WEB12](https://github.com/Zerovant-Labs/tokenscope-web/pull/15) | `e2a97ecc50d8c3d216be73073004eb61286ed9b0` | [6ffa007ee267e221a25318041aa3f83493de76db](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49746452567) · [main](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49747367355) |

| Input | SHA-256 |
| --- | --- |
| Product `Cargo.lock` | `3ef9b3187b21c9b43320543263bd8b38379eaf3b5ffaf89d7c936cc22d8ff838` |
| Framework `Cargo.lock` | `c61b81beb96f0809336b50bf4fd9b6c3238ea6c5bf13df22ed85c47d7e652e69` |
| Scan `Cargo.lock` | `7111343a67b0a4ced7b71ed2cb7fdda1bc48afa54eadf0b8ac824086e78f3ebc` |
| Web `package-lock.json` | `8bdb186699e2539888e630931f4445c2502fbdb31bb02a917252835648a4a2ff` |
| Web `dist/web.html` and embedded page | `b201e7728d20b8542af737a5761d646fabb8591a41371075efb083ebc69005f9` |
| `integration/web/SHA256SUMS` | `2025366d6ccc96e473751c71e9e91ab0ed13eda66b64320b3bc3c852e4dd3f7b` |
| `integration/fixtures/SHA256SUMS` | `a862b4f7ee2e933b8c0fb504c169ecfc0574210f2ae60ae391c1e7c737fdf23e` |
| `anchor-darwin-arm64.SHA256SUMS` | `ad3820e25a49bc7b3c5942b6741da51c5e248898e5eeed54f7e97a11c7bfd0b4` |
| `anchor-linux-x86_64.SHA256SUMS` | `1789cef5db843fad66248d015f83d677504494704ddc5743f040c48c210eadb8` |
| Framework `fixtures/saved-evidence/manifest.json` | `37f9a8d5a5adf3492dd6b53cb6a7089c9821e0043d0b5c69fcc33a9c0bc22733` |
| Framework and Web `declaration-identity/SHA256SUMS` | `b42d7ec9218f7725d3098a4d8ed284514f939a5b5a54e546f4c21e74bfd24f9d` |
| Scan `fixtures/responses/manifest.json` | `22f7de356476cece558b33a6467aaac345a0c3636f4d69c5b62724a1c82fd651` |
| `integration/components.toml` | `4e57eecea2233c7817225dbf7e9dc1efd25c52aef798ab70ddba95a0ef7b6125` |
| Approved `integration/evaluation-sources.toml`, unchanged | `bd71c73a9a0f7f43a287330ab90924a2229cc20903f5a89087fb52089579457a` |
| Proposed allowlist, replacing only the three revision strings in memory | `686f115ed6fd9f76932eb899e9721627d3ecddc6fb99942368e9091acd4335d6` |

**Composed verification.** Scan's adapter, executor and model selectors and lock
use the same exact Framework URL and revision as the product. Only eight Framework
sources and one Scan source changed in the product lock. All three fixture
manifests match Framework byte for byte. Local metadata and digest checks,
formatting, both Clippy variants and 153 frozen workspace tests passed
(30 CLI unit, 45 CLI integration, 15 HTTP, 63 TUI). HTTP v1 still round-trips
SCAN-V1. Both page routes serve the exact Web bytes.

Two test expectations changed. The page title changed, and a historical ledger
with matching fields no longer establishes consistency with a supplied file.
The [strict report](../FORMAT.md#required-property-declarations) checks the
original bytes using Framework's campaign assessment. The bound sample gives
satisfied consistency. Edited bytes, a mismatched primary ELF and a missing
lock give unavailable consistency. The product gate still refuses declaration
acceptance. Campaign-wide refusal before execution remains blocked on the
Framework interface. TUI12, V08 and V09 remain outside this acceptance.

**Offline check.** A temporary local build used `cargo vendor --frozen
--versioned-dirs`, source replacement and `cargo build --frozen -p tokenscope-cli`
with Rust 1.99.0, a scrubbed environment and an empty Cargo home. The lock and
all 516 package identities matched. Version and help passed. With external
requests blocked, Chromium loaded the served page and imported the missing-lock
and historical samples offline. Satisfaction was unknown and historically
satisfied respectively. Campaign disposition stayed unavailable and neither
import sent requests.

#### WEB21 and V16 receipt

Web returned standalone WEB21 and V16 acceptance for the pinned revision
`e2a97ecc50d8c3d216be73073004eb61286ed9b0`. Its Chromium receipt supports the
V08 G4 assessment of stale ledgers and the G5 assessment of completeness and
satisfaction display. It supplies standalone viewer evidence for G6 and meets
the WEB21/V16 prerequisite for V09. The M04-3 served-page smoke test covers
historical and missing-lock imports. [Web handoff](https://github.com/Zerovant-Labs/tokenscope-web/pull/15) · [Hosted Web verification](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49747367355)

**Known limitation.** In the pinned viewer, an imported VIEW-1 projection can
display **Complete** and **Satisfied** beside a required position marked
`violated` or `missing`. A positive summary on a contradictory projection
cannot support an acceptance decision. V08 and V09 remain open at the product
level, and M04-3 remains an adoption candidate awaiting owner review.

**Next M04.** Review the Web correction at merged revision
`d406fa49f6fa814fb7a768fc2c453e1d15c042da` alongside the upcoming Framework and
Scan handoffs. The corrected bundle has SHA-256
`f85594ec2012784a8a0670daea08ef933e10d2cbabd5268493ee5a3ffdc2ae0c`. Web verified
that it flags conflicting summaries, withholds the positive claims, and
preserves the recorded positions and original bytes. [Correction handoff](https://github.com/Zerovant-Labs/tokenscope-web/pull/16) · [Hosted main verification](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49752219453)

**Redistribution decision pending.** Both exporter boundary tests passed. The
real exporter refused Framework before fetch or output, so the hosted
`public-evaluation` job is expected to fail. No archive or archive provenance
exists for this candidate. The owner must separately review source boundaries,
redistribution rights, licenses, notices, third-party inputs and fixture contents
and authorize all three exact replacements above in a reviewed allowlist PR.
That PR must verify anonymous packaging and the isolated archive build under
the [distribution policy](distribution-policy.md). Publication needs separate
authorization. The [prior decision](decisions/m04-evaluation-export-approval.md)
and snapshots remain intact.

**Rollback.** Revert the product adoption together to restore M04-2 selectors,
lock, fixture revision, embedded page and checksums. Retain original saved
bytes. Older readers can discard identity fields on rewrite and cannot establish
declaration-bound acceptance.
