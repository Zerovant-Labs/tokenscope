# M04-14 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. On 2026-12-18 the owner approved these exact revisions for M04-14 adoption and evaluation-source export, subject to the existing
redistribution and source-boundary safeguards: Framework `e38ccc28c20ba9753cbc331b6188c43c307a4f5b`, Scan `b7d38d99c1884bf770fb031e1e1b9ff14392cf48`, and Web
`9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` retained while the distributed bundle is unchanged. It authorizes no release, no durable distribution and no change to repository
visibility. `v0.2.0` is not rebuilt, republished or modified, and the frozen public snapshot is untouched. The owner also accepted the recorded dependency review for the composed
lock, with the existing exception conditions and the expiry of 2027-03-15.

| Component | Pinned by M04-14 | Export approval |
| --- | --- | --- |
| Framework and fixtures | `e38ccc28c20ba9753cbc331b6188c43c307a4f5b` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml` |
| Scan | `b7d38d99c1884bf770fb031e1e1b9ff14392cf48` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml`. The M04-13 approval of `ada0347` is superseded for the exporter |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` (unchanged) | Approved earlier and retained. `web.html` is byte for byte unchanged through Web `3f1a5ca` (SHA-256 `277a51ae…a6fe`) |

**No other revision is approved.** No intermediate Scan or Framework commit is covered, and a future composition needs its own approval of exact revisions.

**Scoped source review** (diffs read through the GitHub compare API, pattern scans of added lines; an agent's review, not a legal or licence review):

| Range | Files | Manifest, lock or licence | Credentials, keys, tokens | Local paths | Binaries or patch-less files | Authors |
| --- | --- | --- | --- | --- | --- | --- |
| Framework `8566c88..e38ccc2` | 6, +977 −1 | none | none found | none found | none | the owner |
| Scan `ada0347..b7d38d9` | 7, +1874 −22 | `Cargo.toml` and `Cargo.lock`: the Framework revision only | none found | none found | none | the owner |

Framework's change is source, tests and `docs/invariants.md` in `tokenscope-core` and `tokenscope-model`; Scan's is `autoscan.rs`, `lib.rs`, a contract test and two docs. Neither adds a
crate or a dependency, and the composed lock is reviewed in [dependency-review.md](../dependency-review.md) (digest `aac9c26b…768a`).

**Revert** by restoring the previous revisions in [`evaluation-sources.toml`](../../integration/evaluation-sources.toml) (Framework `8566c88670be339bf5f238c82002903bd6f90a5f`, Scan `ada0347216af418b925fc5b8189330bd8014d939`, both approved in M04-13) together with the M04-14 revert.
