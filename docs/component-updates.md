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

## Product support and update policy

Approved by the owner under TS-R2-7CB93BB6-P01 (R16). It covers the TokenScope product. **No
full release exists yet**, so no release is supported under it. `v0.2.0` is an early evaluation
prerelease. Until the first full release, only the latest
commit of the default branch is supported, as the [security policy](../SECURITY.md#supported-versions)
says. Choosing a tag, publishing artifacts and qualifying platforms are separate decisions (R05,
R04, R19, V11).

| Subject | Policy |
| --- | --- |
| Maturity | Pre-1.0. |
| Versioning | Semantic Versioning. Breaking changes before 1.0 are allowed and are documented explicitly, under the rules [above](#versions-and-immutable-inputs). |
| Support window | A superseded minor release is supported for 90 days from the publication of the minor release that supersedes it. |
| Security fixes | The latest supported release comes first. Critical fixes reach older supported releases where feasible. |
| Supported platforms | Linux x86-64 and macOS arm64, subject to successful final release qualification. |
| Artifact compatibility | Historical schema-v1 artifacts stay readable, within the limits their contracts document. |
| Breaking changes | Each names the affected commands, APIs or schemas and the migration it requires. |
| Dependencies | Component revisions are pinned exactly, dependencies are locked, and a change arrives only through a verified M04 adoption. |
| Updates | Each release carries a versioned changelog entry, release notes, checksums and migration instructions. |
| Support | Best effort. There is no commercial service level and no guaranteed response time. |
| End of support | Unsupported versions are documented explicitly. |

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
   `scripts/adopt-components.py` does the mechanical part and proves it (see
   its header): it moves every manifest, the vendored fixture manifests and
   digests and `Cargo.lock` together, and refuses unless the lock resolves
   exactly one Framework and one Scan revision. It never touches the Web pin
   or `evaluation-sources.toml`, which is the owner's separate decision. After
   it, record the dependency review (`scripts/check-dependency-review.py`).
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
| [M04-3](#m04-3) (TS-R2-7CB93BB6-P01) | `2f14789` | `4f3cfa1` | `e2a97ec` | `3ef9b318…ff838` | M04-2 pins above, lock `d83d50d0…db6e3` |
| [M04-4A](#m04-4a) (TS-R2-7CB93BB6-P01) | `719fa6d` | `8729686` | unchanged, `e2a97ec` | `0aa37cfd…abb` | M04-3 pins above, lock `3ef9b318…ff838` |
| [M04-4B](#m04-4b) (TS-R2-7CB93BB6-P01) | unchanged, `719fa6d` | unchanged, `8729686` | `d406fa4` | unchanged, `0aa37cfd…abb` | M04-4A pins above, Web `e2a97ec` |
| [M04-5](#m04-5) (TS-R2-7CB93BB6-P01) | `6dcf21d` | `377ccdd` | unchanged, `d406fa4` | `8edeeae0…579d` | M04-4B pins above, lock `0aa37cfd…abb` |
| [M04-6](#m04-6) (TS-R2-7CB93BB6-P01) | `50425c1` | `258fa46` | unchanged, `d406fa4` | `580bf4d6…968b` | M04-5 pins above, lock `8edeeae0…579d` |
| [M04-7](#m04-7) (TS-R2-7CB93BB6-P01) | unchanged, `50425c1` | unchanged, `258fa46` | `bbd298a` | unchanged, `0afe362c…9b35` | M04-6 pins above, Web `d406fa4` |
| [M04-8](#m04-8) (TS-R2-7CB93BB6-P01) | unchanged, `50425c1` | `e1f3606` | unchanged, `bbd298a` | `d9fb11eb…1b3b` | M04-7 pins above, Scan `258fa46`, lock `ea642a8c…c7fa` |
| [M04-9](#m04-9) (TS-R2-7CB93BB6-P01) | `c263de2` | `67fa1ef` | unchanged, `bbd298a` | `7866949f…61eb` | M04-8 pins above |
| [M04-10](#m04-10) (TS-R2-7CB93BB6-P01) | unchanged, `c263de2` | unchanged, `67fa1ef` | `9f01a08` | unchanged, `7866949f…61eb` | M04-9 pins above, Web `bbd298a` |
| [M04-11](#m04-11) (TS-R2-7CB93BB6-P01) | unchanged, `c263de2` | `66b3105` | unchanged, `9f01a08` | `65ee3c85…b8ea` | M04-10 pins above, Scan `67fa1ef` |
| [M04-12](#m04-12) (TS-R2-7CB93BB6-P01) | `e87f33e` | `3c47bf9` | unchanged, `9f01a08` | `8aee926a…186f` | M04-11 pins above |
| [M04-13](#m04-13) (TS-R2-7CB93BB6-P01) | `8566c88` | `ada0347` | unchanged, `9f01a08` | `9500a912…6543` | M04-12 pins above |
| [M04-14](#m04-14) (TS-R2-7CB93BB6-P01) | `e38ccc2` | `b7d38d9` | unchanged, `9f01a08` | `aac9c26b…768a` | M04-13 pins above |
| [M04-15](#m04-15) (TS-R2-7CB93BB6-P01) | `2db6f7b` | `f191f08` | unchanged, `9f01a08` | `2b94f7eb…2021` | M04-14 pins above |
| [M04-16](#m04-16) (TS-R2-7CB93BB6-P01) | `2db6f7b` (unchanged) | `4f390e8` | unchanged, `9f01a08` | `a94af7df…bf72` | M04-15 pins above |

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
exportable from `main`. M04-3 later replaced this approval. Its snapshot stays valid with its own lockfile.

### M04-3

TS-R2-7CB93BB6-P01, product base `ae0c73bcbad557bd3373993365d27730b26058e8`.
The owner authorized completion, including the separate redistribution review
below. This composition is **not the final release candidate**. Each merge tree matches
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
| M04-2 `integration/evaluation-sources.toml`, restored on revert | `bd71c73a9a0f7f43a287330ab90924a2229cc20903f5a89087fb52089579457a` |
| M04-3 `integration/evaluation-sources.toml` | `2633d3fb0c2f6bbd4b1dcb66a3bdfd8765f08b32610bd8c6df161a5242761324` |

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
level. M04-3 accepts the composition with this defect recorded, not the
viewer's verdict on a contradictory projection.

**Next M04.** Review the Web correction at merged revision
`d406fa49f6fa814fb7a768fc2c453e1d15c042da` alongside the upcoming Framework and
Scan handoffs. The corrected bundle has SHA-256
`f85594ec2012784a8a0670daea08ef933e10d2cbabd5268493ee5a3ffdc2ae0c`. Web verified
that it flags conflicting summaries, withholds the positive claims, and
preserves the recorded positions and original bytes. [Correction handoff](https://github.com/Zerovant-Labs/tokenscope-web/pull/16) · [Hosted main verification](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49752219453)

**Redistribution decision.** The adoption change alone failed closed: the
exporter refused Framework before fetch or output. The
[M04-3 approval record](decisions/m04-3-evaluation-export-approval.md) then
reviewed and approved exactly these three revisions in a separate change under
the [distribution policy](distribution-policy.md). Publication still needs
separate authorization. The [M04-2 decision](decisions/m04-evaluation-export-approval.md)
and snapshots remain intact.

#### M04-3 acceptance

Accepted at product revision `2ff529a6478993eb304c866370c2c5b2b62c8f1b`
([#54](https://github.com/Zerovant-Labs/tokenscope/pull/54), then
[#55](https://github.com/Zerovant-Labs/tokenscope/pull/55)). Hosted main passed:
[CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49769728482),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49769728568),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49769728244) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49769728371).
The evaluation archive for that revision has SHA-256
`13c542f100fb1f68dd8916c9abfed14eebbe729690b58d30f440b7f8156cf58b`, 20,177
content checksums and 516 packages. Its provenance file has SHA-256
`238e9f45ca9da09b6f0568d56f8e999a902cb7becf844c9bfc8f405ae0138b25`. The known
VIEW-1 limitation above applies to this composition.

**Rollback.** Revert the product adoption together to restore M04-2 selectors,
lock, fixture revision, embedded page and checksums. Retain original saved
bytes. Older readers can discard identity fields on rewrite and cannot establish
declaration-bound acceptance.

### M04-4A

TS-R2-7CB93BB6-P01, product base `2ff529a6478993eb304c866370c2c5b2b62c8f1b`.
One Rust composition: Framework with its aligned Scan. Web is unchanged here
and follows as M04-4B, so each has its own rollback.

| Handoff | Selected main revision | Hosted main |
| --- | --- | --- |
| [Framework #32](https://github.com/Zerovant-Labs/tokenscope-framework/pull/32) and fixtures | `719fa6d2c9833cafa20599239832b84eb4751bc5` | [passed](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49753273620) |
| [Scan #12](https://github.com/Zerovant-Labs/tokenscope-scan/pull/12) | `8729686c76fdf7f699b1a92c8028da8d58d52ce5` | [passed](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49766641761) |

| Input | SHA-256 |
| --- | --- |
| Product `Cargo.lock` | `0aa37cfde7b48af0405b21791b4539e8014c6439e54547a0927e7618bf214abb` |
| Scan `Cargo.lock` | `2d9283ff801c12a3724a3066c4b112eed71f0f0e482e138a69b68d395e2cdfa0` |

Only eight Framework source entries and one Scan source entry changed in the
product lock. All 516 package identities are unchanged, and Scan resolves the
same Framework source as the product. The three fixture checksum manifests are
byte-identical at `719fa6d`. Local metadata and fixture-manifest checks,
formatting, both Clippy variants and 153 workspace tests passed (30 CLI unit,
45 CLI integration, 15 HTTP, 63 TUI).

The composition makes `Engine::run_campaign_checked` available. No product
command calls it, so `run` records no required-property ledger and no V08 or
V09 acceptance is claimed. HTTP v1 and SCAN-V1 are unchanged.

**Export approval.** The
[M04-4A approval record](decisions/m04-4a-evaluation-export-approval.md) approves
exactly these revisions in a separate change. Without it the exporter refuses
this composition.

**Rollback.** Revert this adoption with its approval to restore the M04-3
selectors, lock, fixture revision and allowlist. Retain original declaration
bytes and saved evidence.

#### M04-4A acceptance

Accepted at product revision `c8b6705c1830acd0167e3a19e7e04b6221bb645d`
([#56](https://github.com/Zerovant-Labs/tokenscope/pull/56), then
[#57](https://github.com/Zerovant-Labs/tokenscope/pull/57)). Hosted main passed:
[CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49831818257),
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49831818601),
[live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49831818249) and
[invariant audit](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49831818156).
The evaluation archive has SHA-256
`aa12d22fa876419448b5f4f254acf43ec641916dac2bb9dda91e71d1cd899ef6` and 20,178
content checksums. Its provenance file has SHA-256
`31cdcee40cb49f7dfd34b0d62a674a0f32e4456420a298e464ce73ca9e29afb5`.

### M04-4B

TS-R2-7CB93BB6-P01, product base `c8b6705c1830acd0167e3a19e7e04b6221bb645d`.
The corrected Web bundle only. Rust pins, `Cargo.lock` and fixtures do not change.

| Handoff | Selected main revision | Hosted main |
| --- | --- | --- |
| [Web #16](https://github.com/Zerovant-Labs/tokenscope-web/pull/16), WEB12 | `d406fa49f6fa814fb7a768fc2c453e1d15c042da` | [passed](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49752219453) |

| Input | SHA-256 |
| --- | --- |
| Web `dist/web.html` and embedded page | `f85594ec2012784a8a0670daea08ef933e10d2cbabd5268493ee5a3ffdc2ae0c` |

The bundle was rebuilt from the pinned source and matched before it was embedded.
153 workspace tests passed. A debug `tokenscope serve` returned those bytes on
both page routes. With that server in place of Web's mock preview, 28 selected
tests from the pinned suite passed in Chromium: page delivery, exact integers,
saved evidence, declaration identity and every contradictory VIEW-1 control.
The viewer withholds the positive claims, keeps the recorded positions and
original bytes, and the import tests observe no requests. This selection is not
the whole Web suite, uses no manual screen-reader pass and covers Chromium only.

**Export approval.** The
[M04-4B approval record](decisions/m04-4b-evaluation-export-approval.md)
approves this Web revision in a separate change.

**Remaining limits.** The page's documentation links name earlier Framework and
Scan revisions, and `FORMAT.md` links name the M04-3 revisions. This composition
is not a release candidate.

**Rollback.** Revert this adoption with its approval to restore Web `e2a97ec`
and its digest. It leaves the M04-4A Rust composition in place. That restores the
VIEW-1 defect.

### M04-5

TS-R2-7CB93BB6-P01, product base `74b2d53d4fee93bbb34a1fb8c9c6074630bcc5b6`. Adopts Framework's
report escaping correction with the aligned Scan. Web does not change.

| Handoff | Selected main revision | Hosted main |
| --- | --- | --- |
| [Framework #33](https://github.com/Zerovant-Labs/tokenscope-framework/pull/33) and fixtures | `6dcf21d8519d61b6332b042e829e4dee23c4a984` | [passed](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49862058918) |
| [Scan #13](https://github.com/Zerovant-Labs/tokenscope-scan/pull/13) | `377ccddf7066dc06dd026e998f65db558dc1b838` | [passed](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49864427912) |

| Input | SHA-256 |
| --- | --- |
| Product `Cargo.lock` | `8edeeae041f8537ca897f14226a7ff6c7f2a4ccd176b595092ab9c74c442579d` |
| Scan `Cargo.lock` | `e4d83d65adf65913b7272d988eae62b93a1ddb7b42368f7d78cbc12e04636f8c` |

Only eight Framework source entries and one Scan source entry changed in the product lock, and
all 516 package identities are unchanged. Scan's own lock also moved one `windows-sys` edge,
which does not reach the product lock. Fixtures are unchanged. 171 workspace tests, both Clippy
variants, formatting and 65 of 65 release checks passed locally.

Scan's `docs/scanner.md` at this revision says `cargo audit` was not run. Scan reports that it
ran afterwards with only its recorded findings, and is correcting the note separately. Product CI
audits the composed lock.

**Export approval.** The [M04-5 approval record](decisions/m04-5-evaluation-export-approval.md)
approves these revisions in a separate change.

**Rollback.** Revert this adoption with its approval to restore the M04-4B selectors, lock,
fixture revision and allowlist. That restores the unescaped Framework report output.

#### M04-5 acceptance

Accepted at product revision `109fbfed9d7ac29df70ea630b29ffe70d7a84ee2`
([#63](https://github.com/Zerovant-Labs/tokenscope/pull/63), with its approval
[#64](https://github.com/Zerovant-Labs/tokenscope/pull/64)). Hosted main passed:
[CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49871476723) and
[closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49871477943). Archive SHA-256
`c580c442dd6dabc7c5d7f0268bd70be24ab82260f3c88aa2b25cc60e86b39b71`, provenance
`57e34ad11672246786edacbefbacc1a803a86ae95711c196582ff38f508e22f6`.

### M04-6

TS-R2-7CB93BB6-P01, product base `109fbfed9d7ac29df70ea630b29ffe70d7a84ee2`.

| Handoff | Selected main revision | Hosted main |
| --- | --- | --- |
| [Framework #34](https://github.com/Zerovant-Labs/tokenscope-framework/pull/34) and fixtures | `50425c1d1cfd5f2bbed8545c1249974d32f16942` | [passed](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49870117949) |
| Scan #15 (`scan` text escaping), [#16](https://github.com/Zerovant-Labs/tokenscope-scan/pull/16) | `258fa46487c68e9142856b6c29874eddecff7f1a` | [passed](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49873286255) |

| Input | SHA-256 |
| --- | --- |
| Product `Cargo.lock` | `580bf4d6d021265eb3d61e25316226bce950ee92e7f2a5ba59d0437edcc8968b` |
| Scan `Cargo.lock` | `f08731d36dfeb6d56784d07efdb5fcab602769ba9007b54c01883b2fbb45f302` |

Only the nine TokenScope source entries changed in the product lock, and all 516 package
identities are unchanged. Fixtures and Web do not change. 171 workspace tests, both Clippy
variants, formatting and 65 of 65 release checks passed locally.

**Export approval.** The [M04-6 approval record](decisions/m04-6-evaluation-export-approval.md)
approves these revisions in a separate change.

**Rollback.** Revert this adoption with its approval to restore the M04-5 selectors, lock,
fixture revision and allowlist.

### M04-7

TS-R2-7CB93BB6-P01, product base `a24f0f5b5ee3ac59483b1a967c5d2b0ad372b7bf`. The Web bundle
only, from Web's consolidated handoff. It replaces the intermediate candidates `72cd374` and
`bee5726`, which were not adopted.

| Handoff | Selected main revision | Hosted main |
| --- | --- | --- |
| Web [#17](https://github.com/Zerovant-Labs/tokenscope-web/pull/17) to [#21](https://github.com/Zerovant-Labs/tokenscope-web/pull/21) | `bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777` | [passed](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49908915624) |

| Input | Value |
| --- | --- |
| Web `dist/web.html` and embedded page | SHA-256 `4591a81c5f01190ece41d5b2bd46e11e12bfc6d5d6d714c888f4cbe16f55524d`, 159,827 bytes |

The bundle was rebuilt from the pinned source and matched before it was embedded. Framework,
Scan, fixtures and `Cargo.lock` do not change. 183 workspace tests passed. A debug
`tokenscope serve` returned those bytes on both page routes, and 70 selected tests of the pinned
Web suite passed against it in Chromium: page delivery, exact integers, saved evidence and
declaration identity, contradictory projections, the extension matrix, literal rendering and
import without requests. This is not the whole Web suite.

**Limits from the handoff.** Web performance was measured in Chromium on one host, and a large
import still blocks the page for about 0.4 s near 32 MiB. No deployment was tested.

**Export approval.** The [M04-7 approval record](decisions/m04-7-evaluation-export-approval.md)
approves this Web revision in a separate change.

**Rollback.** Revert this adoption with its approval to restore Web `d406fa4`, bundle
`f85594ec2012784a8a0670daea08ef933e10d2cbabd5268493ee5a3ffdc2ae0c`.

### M04-8

TS-R2-7CB93BB6-P01, product base `01bf464b6e88b641c8c1edf142214c010162974f` (version `0.2.0`).
A Scan correctness fix: SC02, accepted by the owner.

| Input | Value |
| --- | --- |
| Scan | `e1f3606511857ab740e94c6892b50adba7cc9946`, [PR 17](https://github.com/Zerovant-Labs/tokenscope-scan/pull/17), [hosted main](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49920741674) passed |
| Scan `Cargo.lock` | unchanged, `f08731d36dfeb6d56784d07efdb5fcab602769ba9007b54c01883b2fbb45f302` |
| Product `Cargo.lock` SHA-256 | `d9fb11ebb853ad3ff348c01856b19e51e2936905335ed3a1614057bcd2b31b3b` |

Only the `tokenscope-scan` source line changes in the product lock. Framework, Web, fixtures and
external dependencies are unchanged.

**Behavior change.** `ok` now requires at least one compared amount. A successful replay with none
is `not-compared`, which is not eligible for a score, and a report with no eligible check has no
score. Both replay paths classify a failed replay the same way. In the built-in escrow layout a
program's own refusal (custom code 6000 or higher) is no longer a violation, and a failed `init`
now adds a warning finding. The report shape is unchanged.

**Saved reports.** They are not rewritten. An `ok` produced with Scan `258fa46` or earlier does not
by itself show that an amount was compared.

**Composed verification.** The previous and adopted debug builds ran on identical owned fixtures
against a local JSON-RPC stand-in. The adopted build's `POST /api/scan` matched its CLI report in
all six cases and `GET /api/scan` matched in the three without an IDL.

| Case | Previous build | Adopted build |
| --- | --- | --- |
| Vulnerable escrow, built-in layout | 75, `init` `ok` | 75, `init` `not-compared`; same finding, exit `1` |
| Corrected escrow, built-in layout | 100, `init` `ok` | 100 from `deposit`; `init` `not-compared`, exit `0` |
| Anchor escrow, full IDL | 55 | 55, same findings; three replays `not-compared` |
| Anchor escrow, IDL without accounts | 80 | 80, same findings; four replays `not-compared` |
| Anchor escrow, only `make_offer`, no accounts | **100 with nothing compared** | **no score**, exit `0` |
| Forwarder ELF at an escrow address | no score | no score |

The product suite passed with 183 tests and 65 release checks. No owned fixture produces a
program's own refusal or a failed `init` inside a composed run, so those exit-code changes rest on
Scan's tests.

**Web follow-up.** The pinned page shows `not-compared` as unrecognized and not counted, which is
safe. An explicit label is a small compatibility improvement for the next authorized Web update.

**Review.** No independent human reviewed the Scan correction or its acceptance review.

**Export approval.** The [M04-8 approval record](decisions/m04-8-evaluation-export-approval.md)
approves this Scan revision in a separate change.

**Rollback.** Revert this adoption with its approval. That restores Scan `258fa46` and lock
`ea642a8c9ee3711784f48ead1beba37cee728874955c6e296ef984ace912c7fa`, and it restores the defect.

### M04-9

TS-R2-7CB93BB6-P01, product base `b036862e6b51aa61f7836a9b457d273411b785b1`, version `0.2.0`.
Framework records why a position is inapplicable, so that RG-1 can account for it.

| Input | Value |
| --- | --- |
| Framework and fixtures | `c263de2231d70c2d06ce0b5377e0b88d6203db20`, [PRs 38 and 39](https://github.com/Zerovant-Labs/tokenscope-framework/pull/39#issuecomment-7802558554), [hosted main](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/50027837039) passed, 495 tests. The owner accepted both. |
| Scan | `67fa1ef823a8632b72737a6acc486c8cb65b13ed`, [PR 18](https://github.com/Zerovant-Labs/tokenscope-scan/pull/18), [hosted main](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/50029926641) passed. Alignment only. |
| Scan `Cargo.lock` SHA-256 | `9f62e1f2b724948d862584517d152d8a38a92fc96b83c0b0995b83b1d5d8f71c` |
| Product `Cargo.lock` SHA-256 | `7866949f938452b85175ba221aa5cf1392bd73d63efd87c95886bacaa08661eb` |
| Web | unchanged, `bbd298a`, bundle `4591a81c…524d` |

Only the eight Framework and one Scan source lines change in the product lock. All six fixtures
rebuilt from the new source match [`SHA256SUMS`](../integration/fixtures/SHA256SUMS) unchanged.

**Behavior.** A newly recorded ledger gives a reason for each inapplicable position, so campaign
bytes and digests differ for declared runs. Verdicts, definitions, schemas and the declaration
format are unchanged. Unsupported generic definitions and unobserved flows record no reason and
still block. **Saved campaigns are not upgraded**; record again. An excluded position was not
evaluated and must not be reported as if it were.

**Verification.** 186 workspace tests, both Clippy configurations, 65 release checks, the two saved
corpus cases, the live demo and the [RG-1 cases](security/rg1-regression-cases.md) passed locally.
Across the three [re-issued declarations](security/rg1/): 14 scenarios, 120 positions, 60 held, 60
excluded with a reason, none missing or violated. Each declared scope is `satisfied` and each
strict report exits `1` for the two expected negative controls. VIEW-1 reads the new campaigns,
with reasons, and the historical ones.

**Source review for export.** Framework `50425c1` to `c263de2` changes tests, synthetic fixtures,
documents, the fuzz script and `tokenscope-invariants/src/lib.rs`; Scan changes its manifest, lock
and one document. No license or notice change, no new dependency, no symlink, submodule or binary;
a pattern scan of added lines found no credential, address or local path. The export approval is a
separate record.

**Rollback.** Revert this adoption with its approval. That restores Framework `50425c1`, Scan
`e1f3606` and lock `d9fb11eb…1b3b`, and RG-1 evidence is incomplete again.

### M04-10

The Web bundle only, after the `v0.2.0` release. **`v0.2.0` still embeds `bbd298a`.**

| Input | Value |
| --- | --- |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa`, [PRs 22 and 23](https://github.com/Zerovant-Labs/tokenscope-web/pull/23), [CI](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/50042939419) and [cross-browser](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/50042939238) passed |
| Embedded page | SHA-256 `277a51ae97ca626ff9c0c93c2f980134880c9bea9128ac5b427c3301f604a6fe`, 168,987 bytes |

Rebuilt from the pinned source and matched before embedding. Framework, Scan, fixtures and
`Cargo.lock` do not change. Checks affected by the bundle: the HTTP contract and server tests, and
72 selected Web browser tests against the served page. WEB02 is accepted by the owner. The page's
security and release text is static and must follow later policy changes.

**Rollback.** Revert this adoption with its approval to restore Web `bbd298a`, bundle
`4591a81c…524d`.

### M04-11

Scan only. Web is **not** re-pinned.

| Input | Value |
| --- | --- |
| Scan | `66b3105b3627e7ffdfc9a2a6ccdabc592d3d2a82`, [PR 20](https://github.com/Zerovant-Labs/tokenscope-scan/pull/20) (S11). The previous pin is `67fa1ef`. |
| Cargo.lock | SHA-256 `65ee3c8577ee0ac56f93e74c7f555448c8efe678783f6837fc03237fcc51b8ea`. One line changed: the Scan source. No package was added or removed. |

**Why Scan changes.** The pull request adds about 460 lines to the Scan library and 57 to its RPC module, so
they enter the product build. It adds `Monitor` types beside unchanged SCAN-V1 reports, and
`AccountSource::get_finalized_accounts` with a failing default, so the product's existing sources keep
compiling. The product does not call the Monitor. Nothing in the CLI, TUI or HTTP routes changes.

**Why Web does not change.** Web `d58ed88` (PRs 28 to 30: the customer workspace, WEB17 to WEB20) leaves
`web.html` byte for byte equal to the pinned `9f01a08` bundle, SHA-256 `277a51ae…a6fe`. The customer
workspace and service are outside the distributed product, so there is no input to adopt. The pin, the
embedded page and the export approval stay at `9f01a08`. A later change to `web.html` needs its own M04.

**Evidence.** Scan's hosted CI for the merge is the producer evidence. Here, the locked build and the
manifest metadata check pass. The product tests that need the Framework samples were not run locally
because the samples are not bootstrapped; the hosted job runs them. **Not re-verified:** Scan's own tests.

**Export boundary.** Updating a pin never approves a revision. The owner then approved exactly Scan `66b3105`
for evaluation export ([M04-11 receipt](decisions/m04-11-evaluation-export-approval.md)), and
[`evaluation-sources.toml`](../integration/evaluation-sources.toml) now names it. Framework and Web are
unchanged. No release is built, no visibility changes and `v0.2.0` is unaffected.

**Rollback.** Revert the adoption to restore Scan `67fa1ef` and the earlier lock digest `7866949f…61eb`.

### M04-12

Framework and Scan together. Web is **not** re-pinned.

| Input | Value |
| --- | --- |
| Framework | `e87f33ed5a16cedddb473bb0630ea2d532cf4bb0`: [PR 42](https://github.com/Zerovant-Labs/tokenscope-framework/pull/42) (S06) and [PR 43](https://github.com/Zerovant-Labs/tokenscope-framework/pull/43) (docs only). The previous pin is `c263de2`. Fixtures move with it, since the bootstrap requires one revision. Framework changed no fixture file, so the manifest digests are unchanged. |
| Scan | `3c47bf9503a19b7e1d3198cde11058abd2be15ef`: [PR 22](https://github.com/Zerovant-Labs/tokenscope-scan/pull/22) (S10) and [PR 23](https://github.com/Zerovant-Labs/tokenscope-scan/pull/23), which moves Scan's own Framework dependency to the same `e87f33e`. The previous pin is `66b3105`. |
| Cargo.lock | SHA-256 `8aee926a57dafe31393e0b863a8919c42eda4728752b2475b32e6f1aab86188f`. The Framework and Scan sources move, so only one copy of the Framework crates is built. No `c263de2` reference remains. |

**Why these change.** Framework PR 42 changes `tokenscope-invariants`, which the CLI and TUI build against, so governance
approvals above one are now evaluated in the product. Scan PR 22 adds Framework-revision, source-to-binary and signed-release
verification to the Scan library (one direct dependency, `ring`, already in the build through the HTTP client). Scan had to
move to the same Framework revision, or the product would build two copies of the Framework crates. The product's own
commands do not call the new Scan verification. The CLI and TUI manifests both carry the Framework pin.

**Why Web does not change.** Web `d8c9240` (PRs 32 and 33: 30-day retention and the fail-closed restore) leaves `web.html`
byte for byte equal to the pinned bundle, SHA-256 `277a51ae…a6fe`. The customer service is outside the distributed product.

**Evidence.** The producers' hosted CI for each merge. Here: the locked build of the CLI and TUI, and the manifest metadata check, pass. The product tests that need the
Framework samples were not run locally; the hosted and private jobs run them. **Not re-verified:** Framework's and Scan's own tests.

**Export boundary.** Updating a pin never approves a revision. The owner later approved exactly Framework `e87f33e` and Scan `3c47bf9` (and Scan `0ec9e29`,
not pinned here) for evaluation export ([M04-12 receipt](decisions/m04-12-evaluation-export-approval.md)), and
[`evaluation-sources.toml`](../integration/evaluation-sources.toml) now names the pinned composition. No release is built, no
visibility changes and `v0.2.0` is unaffected.

**Rollback.** Revert the adoption to restore Framework `c263de2`, Scan `66b3105` and the earlier lock digest `65ee3c85…b8ea`.

### M04-13

Final Framework and Scan together. Web is **not** re-pinned. One adoption commit, with no intermediate pins.

| Input | Value |
| --- | --- |
| Framework and fixtures | `8566c88670be339bf5f238c82002903bd6f90a5f` ([PR 44](https://github.com/Zerovant-Labs/tokenscope-framework/pull/44) and [PR 45](https://github.com/Zerovant-Labs/tokenscope-framework/pull/45)). The previous pin is `e87f33e`. |
| Scan | `ada0347216af418b925fc5b8189330bd8014d939` ([PR 24](https://github.com/Zerovant-Labs/tokenscope-scan/pull/24) and [PR 25](https://github.com/Zerovant-Labs/tokenscope-scan/pull/25), which pins the same Framework revision). The previous pin is `3c47bf9`. |
| Fixtures manifest | `integration/fixtures/SHA256SUMS` is now `45313a329cba8b99da48dc2e3bd1b529e706143de8da434ff38d39607eb40678`, 11 ELFs (was 9: two new test-only faulty builds), copied byte for byte from Framework at the pinned revision. The three test-only hashes first pinned in PR 44 changed because their source lines moved. The six production ELF hashes, the anchor manifests and the declaration identity are unchanged. |
| Cargo.lock | SHA-256 `2b94f7eb6d141dcb9ed0cd95f6596908ba67daa14f804df2f447b90076ca2021`. Only the Framework and Scan sources move. No `e87f33e` or `3c47bf9` reference remains, and each Framework crate appears once. No package was added or removed. |

**Why these change.** Framework PRs 44 and 45 change `tokenscope-invariants` (governance approvals accumulate across steps, pending approvals are voided when authority changes, and an
under-approved execution is not applicable without an approval record and a violation with one), and add test-only faulty escrows and their expectations. Scan PRs 24 and 25 add the publisher trust
lifecycle (S10) and monitor hardening (S11). The product's commands do not call the new Scan surface.

**Why PR 53.** The first M04-15 candidate (Framework `1ed08f6`) failed the private Verify: the demo control `escrow-no-fee-refund` exited 1 because the S12 classifier read the zero-filled absent side of an account a call creates or closes as undecodable. Framework PR 53 fixes it and adds the two demo controls as end-to-end tests. That candidate was not merged, and its recorded audit and approval are superseded by this one.

**Checked here.** The metadata verifier passes against the new manifests. The locked CLI and TUI build against a single Framework identity. With the new binary the vulnerable control exits `1` with 8 invariant violations and 0 setup errors, the corrected control exits `0` with 0 violations and 0 setup errors, and a campaign saved before this change replays. **Not checked here:** the fixtures are not rebuilt on this machine and the
Framework and Scan test suites were not rerun. Producer CI is the evidence: Framework ran all 11 ELFs through `build-programs.sh` and `verify-programs.py` on Linux (run 50230965775, and the push run 50232138008 on the merge commit), and Scan's verify job rebuilt the pinned fixtures (run 50232330905). The
private Verify run for this PR repeats the fixture build, the full tests and the corpus replay.

**Why Web does not change.** Web `dc8e4a9` (PRs 33 to 35) leaves `web.html` byte for byte equal to the pinned bundle, SHA-256 `277a51ae…a6fe`.

**Export boundary.** Updating a pin never approves a revision. The owner approved exactly Framework `8566c88` and Scan `ada0347` for evaluation export, with Web `9f01a08` retained ([M04-13 receipt](decisions/m04-13-evaluation-export-approval.md)), and [`evaluation-sources.toml`](../integration/evaluation-sources.toml) names them. No release is built, no visibility changes and `v0.2.0` is unaffected.

**Monitor state: preserve before upgrading, and the downgrade limits** (from Scan, which wrote the format; its text supersedes any earlier rollback line that said to discard state).

1. A state file saved by Scan `ada0347` **cannot be read by an earlier revision**. `next_event` and `delivered` are always written and the file rejects unknown fields, so even a file with no deliveries is refused as malformed. Later revisions still load files from earlier S11 revisions.
2. Back up every state file before upgrading and keep each backup with the revision that wrote it: copy them into a new directory and pin it with `python3 scripts/check-evidence-bundle.py create DIR --revision <the Scan revision that wrote them>`. On a code rollback, leave the newer file untouched and restore the backup only if the earlier code must keep monitoring; `verify` checks the copy byte for byte.
3. A restored backup can reuse a (subscription, sequence) that a consumer already received for a different event. If any event was delivered after the upgrade, reset those consumers' cursors for that state before resuming.
4. The trust state file is new and has its own version; keep it. The Framework and Scan pin rollback (restore the old pin and the Scan lock together) is independent of monitor state. SCAN-V1 reports and the events sample need no migration.

Nothing in this repository writes monitor state today: the product's commands do not call the monitor, and Web consumes exported events rather than the state file. Scan's open docs-only PR 26 restates this and adds an S10 and S11 review checklist; it changes no code and nothing here needs to adopt it.

**Rollback.** Revert the adoption to restore Framework `e87f33e`, Scan `3c47bf9`, the nine-ELF manifest `a862b4f7…df23e`, the evaluation approvals from M04-12 and the lock digest `8aee926a…186f`. Follow the monitor-state steps above; never feed a newer state file to an older Scan.

### M04-14

Framework and Scan together, as the recurring M04 adoption. Web is **not** re-pinned. One adoption commit, applied with `scripts/adopt-components.py`.

| Input | Value |
| --- | --- |
| Framework and fixtures | `e38ccc28c20ba9753cbc331b6188c43c307a4f5b` ([PR 46](https://github.com/Zerovant-Labs/tokenscope-framework/pull/46)). The previous pin is `8566c88`. |
| Scan | `b7d38d99c1884bf770fb031e1e1b9ff14392cf48` ([PR 26](https://github.com/Zerovant-Labs/tokenscope-scan/pull/26) and [PR 27](https://github.com/Zerovant-Labs/tokenscope-scan/pull/27), which pins the same Framework revision). The previous pin is `ada0347`. |
| Fixtures manifest | Unchanged: the adoption tool found no change to the vendored fixture manifests. |
| Cargo.lock | SHA-256 `2b94f7eb6d141dcb9ed0cd95f6596908ba67daa14f804df2f447b90076ca2021`. Only the Framework and Scan sources move. No `8566c88` or `ada0347` reference remains, and each Framework crate appears once. No package was added or removed. |

**Why these change.** Framework PR 46 adds position diagnostics and a replay registry signal in `tokenscope-core` and `tokenscope-model`, and a generic economic-model declaration, with new tests and `docs/invariants.md`. Scan PRs 26 and 27 add scan-outcome explanations, monitor-state hardening, exported verification evidence and a rollback and S10 and S11 review checklist. The product's commands do not call the new surfaces.

**Checked here.** The metadata verifier passes. The locked CLI builds against a single Framework identity and a single Scan identity. **Not checked here:** the Framework and Scan test suites were not rerun; their producer CI is the evidence. The private Verify run for this PR repeats the fixture build, the full tests and the corpus replay.

**Why Web does not change.** Web `3f1a5ca` (PR 37) leaves `web.html` byte for byte equal to the pinned bundle, SHA-256 `277a51ae…a6fe`; only the customer service's `contract.md` changed.

**Export boundary.** Updating a pin never approves a revision. The owner approved exactly Framework `e38ccc2` and Scan `b7d38d9` for evaluation export, with Web `9f01a08` retained ([M04-14 receipt](decisions/m04-14-evaluation-export-approval.md)), and [`evaluation-sources.toml`](../integration/evaluation-sources.toml) names them. No release is built, no visibility changes and `v0.2.0` is unaffected.

### M04-15

Framework and Scan together. Web is **not** re-pinned. One adoption commit, applied with `scripts/adopt-components.py`.

| Input | Value |
| --- | --- |
| Framework and fixtures | `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7` ([PR 51](https://github.com/Zerovant-Labs/tokenscope-framework/pull/51), [PR 52](https://github.com/Zerovant-Labs/tokenscope-framework/pull/52) and the S12 regression fix [PR 53](https://github.com/Zerovant-Labs/tokenscope-framework/pull/53)). The previous pin is `e38ccc2`. |
| Scan | `f191f085b86a3e98aa63648876216bf39015d8f8` ([PR 29](https://github.com/Zerovant-Labs/tokenscope-scan/pull/29), which pins the same Framework revision and changes no Scan source). The previous pin is `b7d38d9`. |
| Fixtures manifest | Unchanged: the adoption tool found no change to the vendored fixture manifests. |
| Cargo.lock | SHA-256 `2b94f7eb6d141dcb9ed0cd95f6596908ba67daa14f804df2f447b90076ca2021`. Only the Framework and Scan sources move. No `e38ccc2` or `b7d38d9` reference remains, and each Framework crate appears once. No package was added or removed. |

**Why these change.** Framework PR 51 adds confidential-transfer configuration decoding (X23), rejection of invalid confidential fee and mint-burn combinations on the pinned runtime (X24), and a `balance_unobservable` flow kind so the amount invariants treat an unobservable token amount as not applicable and never as held (S12). It also fixes a generic check that read a missing balance flow as zero. PR 52 adds only tests, a strategy-comparison table and a guide section (Q25, Q16). The product's commands do not call the new surfaces; the changed invariants are used by the runs the product already makes.

**Checked here.** The metadata verifier passes, and the locked CLI and TUI build against a single Framework identity and a single Scan identity. **Not checked here:** the Framework and Scan test suites were not rerun; their producer CI is the evidence (Framework PR 51 and 52 CI, Scan PR 29 `verify`). The private Verify run for this PR repeats the fixture build, the full tests and the corpus replay.

**Why Web does not change.** `web.html` is byte for byte equal to the pinned bundle, SHA-256 `277a51ae…a6fe`, through Web `b001798`.

**Export boundary.** Updating a pin never approves a revision. The owner's delegate approved exactly Framework `2db6f7b` and Scan `f191f08` for evaluation export, with Web `9f01a08` retained ([M04-15 receipt](decisions/m04-15-evaluation-export-approval.md)), and [`evaluation-sources.toml`](../integration/evaluation-sources.toml) names them. No release is built, no visibility changes and `v0.2.0` is unaffected.

### M04-16

Scan only. Framework stays at `2db6f7b` and Web is not re-pinned. One adoption commit, applied with `scripts/adopt-components.py`.

| Input | Value |
| --- | --- |
| Scan | `4f390e8278cc74220326b0ded1abf38a07fb609d` ([PR 30](https://github.com/Zerovant-Labs/tokenscope-scan/pull/30)). The previous pin is `f191f08`. |
| Cargo.lock | SHA-256 `a94af7dfb166c91ddc7834681d2f4ce20f18150652b7f6d99becf1ba960ebf72`. Only the Scan source line moves. No package was added or removed. |

**Why this changes.** Scan PR 30 adds a pilot assessment profile (`tokenscope_scan::pilot`, profile `pilot-v1`): a fixed scoping checklist and a repeatable report layout for a first pilot, with an explicit "unassessed" result for anything Scan cannot check, built from synthetic fixtures. No `tokenscope` command calls it yet, so the CLI's behavior and output are unchanged.

**Checked here.** The metadata verifier passes and the locked CLI and TUI build. **Not checked here:** the Scan test suite was not rerun; its producer CI is the evidence (Scan PR 30 `verify`). The private Verify run for this PR repeats the fixture build, the full tests and the corpus replay.

**Export boundary.** The owner's delegate approved exactly Scan `4f390e8` with Framework `2db6f7b` and Web `9f01a08` retained ([M04-16 receipt](decisions/m04-16-evaluation-export-approval.md)). No release is built, no visibility changes and `v0.2.0` is unaffected.

### M04-17

Framework and Scan. Web is not re-pinned. One adoption commit, applied with `scripts/adopt-components.py`, together with the refreshed website data.

| Input | Value |
| --- | --- |
| Framework | `5804a996375b5ede850378764d79499537868176` ([PR 57](https://github.com/Zerovant-Labs/tokenscope-framework/pull/57), [PR 58](https://github.com/Zerovant-Labs/tokenscope-framework/pull/58)). The previous pin is `2db6f7b`. |
| Scan | `29094339d5b3404a9bcb9013f3f51baa6b16ecf1` ([PR 32](https://github.com/Zerovant-Labs/tokenscope-scan/pull/32) to [PR 35](https://github.com/Zerovant-Labs/tokenscope-scan/pull/35); PR 35 aligns Scan to the new Framework revision, so the lock holds one). The previous pin is `4f390e8`. |
| Fixtures manifest | Unchanged: the adoption tool found no change to the vendored fixture manifests. |
| Cargo.lock | SHA-256 `f80f8767d8e7092a6ec5e03b8aa272f5cc6376c78f746cebb9b1ca588953f70d`. Only the Framework and Scan source lines move; no package was added or removed. |

**Why these change.** Framework adds an invocation graph, synthetic economic-assurance controls, runtime identity and comparison, a stateful research platform with deterministic workers, and the E19 specification. Scan adds the pilot report, program lifecycle comparison, signed-report provenance, compatibility analysis and monitor-event delivery. **None of it is surfaced in this product's CLI, TUI or reports yet**: the pinned crates carry it, and nothing in report or CLI output changes with this adoption. The website's claims data is refreshed from the Framework's generated `docs/claims.json` at `5804a99`, so the limitations page now states what the invocation graph, economic checks and runtime identity do and do not show.

**Checked here.** The metadata verifier passes and the locked CLI and TUI build against a single Framework identity and a single Scan identity. **Not checked here:** the Framework and Scan test suites (their own CI is the evidence); the CLI's behaviour was not re-measured beyond the build.

**Export boundary.** Updating a pin never approves a revision for evaluation export; no export approval is made here.

### M04-18

Framework and Scan. Web is not re-pinned. Adopted together with the product commands that use them.

| Input | Value |
| --- | --- |
| Framework | `0b4c23dec4eca490a0fdba02321d731e3b56a616` ([PR 59](https://github.com/Zerovant-Labs/tokenscope-framework/pull/59), capability surfaces). The previous pin is `5804a99`. |
| Scan | `0f672be2453aae46c4d5639f659d14da91904f33` ([PR 36](https://github.com/Zerovant-Labs/tokenscope-scan/pull/36) product facade, [PR 37](https://github.com/Zerovant-Labs/tokenscope-scan/pull/37) delivery recovery, [PR 38](https://github.com/Zerovant-Labs/tokenscope-scan/pull/38) aligns Scan to the new Framework revision). The previous pin is `29094339`. |
| Fixtures manifest | Unchanged. |
| Cargo.lock | SHA-256 `e9d44cf063bf3973cd06cd6af6ef539f483d11e8f950ce0c79efad340295e527`. Only the Framework and Scan source lines move; no package was added or removed. |

**Why this changes.** Scan adds `tokenscope_scan::product` (pilot, history, compare, signed-report verification, compatibility, monitor freshness, retests, and delivery state), and a durable monitor sender with idempotent acknowledgements. Framework adds versioned views of the invocation graph, economic checks and runtime comparison. The product now shows these as `tokenscope assess`, `tokenscope capabilities` and `tokenscope tui --assess` ([guide](guides/assess.md)). The rules stay in Scan; the product prints what the facade returns.

**Checked here.** The metadata verifier passes. The CLI and TUI build, clippy is clean, and the CLI and TUI test suites pass, including the new `assess` and assessment-view tests. The delivery example was produced by running the real Scan sender against the real Scan receiver on loopback with the synthetic secret. **Not checked here:** the Scan test suite (PR 37 `verify` on head `18f6c67` and PR 38 on `8a80a07` are the evidence; Framework's own CI for PR 59); `cargo audit` was not rerun locally.

**Export boundary.** Updating a pin never approves a revision for evaluation export; no export approval is made here.

### M04-19

Framework, Scan and Web. Adopted together with the V2 product commands that use them.

| Input | Value |
| --- | --- |
| Framework | `6bebbbe66237f4e060e849f9aefde1b90339fa49` ([PR 63](https://github.com/Zerovant-Labs/tokenscope-framework/pull/63): session chains, content-identity differential, worker evidence and limits, cgroup v2 where delegated). The previous pin is `0b4c23d`. |
| Scan | `b80383dd6888b77875e78f17a8dd9cc55960b2c5` ([PR 42](https://github.com/Zerovant-Labs/tokenscope-scan/pull/42): product operations, HTTPS receivers, byte views, aligned to the new Framework revision). The previous pin is `0f672be`. |
| Web | `10e7181d4d91dd807e2ed3b3b48654923f48278b` ([PR 60](https://github.com/Zerovant-Labs/tokenscope-web/pull/60): server-side paging, filtering and finding states, key rotation, profile editing). The embedded `web.html` is byte-identical (digest `277a51ae…`), so only the revision moves. The previous pin is `9f01a08`. |
| Fixtures manifest | Revision follows Framework; the vendored manifests are unchanged. |
| Cargo.lock | SHA-256 `bf19b65b7495afc280ffe848c96fc7a72415ec7efaa249693c6de4a4732351b0`. Only the Framework and Scan source lines move. |

**Why this changes.** The product now surfaces these capabilities: `report --analysis`, `monitor` commands, `run --workers` and `tui --workers` with worker limits, `--declaration` identity gating and requirement evidence, and the read-only `/api/assess` and `/api/capabilities` views.

**Checked here.** The metadata verifier passes, clippy is clean on the workspace, and the full workspace test suite passes against the real pins with bootstrapped fixtures. **Not checked here:** real cgroup v2 enforcement and the Windows refusal (untested on every host so far); Linux and Windows runs of the product suite beyond CI; the private Verify run.

**Export boundary.** Updating a pin never approves a revision for evaluation export; no export approval is made here.

### M04-20

Web only. Framework and Scan are not re-pinned (Framework PR 64 is documentation only).

| Input | Value |
| --- | --- |
| Web | `e1c66995c6f28ad94f0455b0ae2e4672879573d6` ([PR 61](https://github.com/Zerovant-Labs/tokenscope-web/pull/61): public-bundle check, exact notice count, paged retest history and evidence dropdowns). The embedded `web.html` is byte-identical (digest `277a51ae…`), so only the revision moves. The previous pin is `10e7181`. |

**Export boundary.** Updating a pin never approves a revision for evaluation export; no export approval is made here.
