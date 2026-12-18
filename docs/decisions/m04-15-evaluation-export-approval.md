# M04-15 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. On 2026-12-18 the owner's delegate, acting under the owner's standing authorization to resolve discretionary approvals, approved these exact revisions for M04-15 adoption and evaluation-source export, subject to the existing
redistribution and source-boundary safeguards: Framework `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7`, Scan `f191f085b86a3e98aa63648876216bf39015d8f8`, and Web
`9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` retained while the distributed bundle is unchanged. It authorizes no release, no durable distribution and no change to repository
visibility. `v0.2.0` is not rebuilt, republished or modified, and the frozen public snapshot is untouched.

| Component | Pinned by M04-15 | Export approval |
| --- | --- | --- |
| Framework and fixtures | `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml` |
| Scan | `f191f085b86a3e98aa63648876216bf39015d8f8` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml`. The M04-14 approval of `b7d38d9` is superseded for the exporter |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` (unchanged) | Approved earlier and retained. `web.html` is byte for byte unchanged through Web `b001798` and later |

**No other revision is approved.** No intermediate Scan or Framework commit is covered, and a future composition needs its own approval of exact revisions.

**Scoped source review** (diffs read through the GitHub compare API, pattern scans of added lines; an agent's review, not a legal or licence review):

| Range | Files | Manifest, lock or licence | Credentials, keys, tokens | Local paths | Binaries or patch-less files | Authors |
| --- | --- | --- | --- | --- | --- | --- |
| Framework `e38ccc2..2db6f7b` | 29 (the 27 files, +2135 −18 of the `1ed08f6` range, plus PR 53: 2 files, +112 −5, in the adapter and its tests; the PR 53 range was scanned separately), +2135 −18 | `Cargo.lock` and `crates/tokenscope-core/Cargo.toml`: a `serde_json` dev-dependency for tests only | none found | none found | none | the owner |
| Scan `b7d38d9..f191f08` | 2, +7 −7 | `Cargo.toml` and `Cargo.lock`: the three Framework revisions only | none found | none found | none | the owner |

Framework's change is source and tests in the adapter, executor, invariants, model and report crates plus specifications and an evaluation table; it adds no runtime crate. Scan's change moves its three Framework pins and nothing else. The composed lock moves only
the Framework and Scan sources (digest `2b94f7eb…2021`) and is reviewed in [dependency-review.md](../dependency-review.md).

**Revert** by restoring the previous revisions in [`evaluation-sources.toml`](../../integration/evaluation-sources.toml) (Framework `e38ccc28c20ba9753cbc331b6188c43c307a4f5b`, Scan `b7d38d99c1884bf770fb031e1e1b9ff14392cf48`, both approved in M04-14) together with the M04-15 revert.
