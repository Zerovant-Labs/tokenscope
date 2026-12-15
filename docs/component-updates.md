# Component versions and product updates

This policy applies after TS-MULTIREPO-R1. The migration and its history are
complete. Product, Framework, Scan and Web remain independently owned
repositories. Their current source pins are unchanged in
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
