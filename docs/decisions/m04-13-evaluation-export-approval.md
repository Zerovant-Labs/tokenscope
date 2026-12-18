# M04-13 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. On 2026-12-18 the owner approved these exact revisions for M04-13 adoption and evaluation-source export, subject to the existing
redistribution and source-boundary safeguards: Framework `8566c88670be339bf5f238c82002903bd6f90a5f`, Scan `ada0347216af418b925fc5b8189330bd8014d939`, and Web
`9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` retained while `web.html` remains unchanged. It authorizes no release, no durable distribution and no change to repository
visibility. `v0.2.0` is not rebuilt, republished or modified, and the frozen public snapshot is untouched.

| Component | Pinned by M04-13 | Export approval |
| --- | --- | --- |
| Framework and fixtures | `8566c88670be339bf5f238c82002903bd6f90a5f` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml` |
| Scan | `ada0347216af418b925fc5b8189330bd8014d939` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml`. Earlier approvals of `3c47bf9` and `0ec9e29` ([M04-12](m04-12-evaluation-export-approval.md)) are superseded for the exporter |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` (unchanged) | Approved earlier and retained. `web.html` is unchanged through Web `dc8e4a9`; a change to it needs its own M04 |

**No other revision is approved.** No intermediate Scan or Framework commit is covered, and a future composition needs its own approval of exact revisions.

**Scoped source review** (diffs read from clones, pattern scans of added lines; an agent's review, not a legal or licence review):

| Range | Files | Manifest, lock or licence | Credentials, keys, tokens | Local paths | Symlinks, submodules, binaries | Authors |
| --- | --- | --- | --- | --- | --- | --- |
| Framework `e87f33e..8566c88` | 15, +1762 −83 | `programs/demo-escrow-faults/Cargo.toml` and `Cargo.lock` (new, below) | none found | none found | none | the owner |
| Scan `0ec9e29..ada0347` | 5, +1332 −48 | `Cargo.toml` and `Cargo.lock`: the three Framework revisions only | none found | none found | none | the owner |

The new Framework lock belongs to a test-only program (`demo-escrow-faults`, marked "Never deploy", `publish = false`, Apache-2.0): 25 packages, 24 from crates.io, with direct
dependencies `pinocchio` and `pinocchio-token-2022`. It builds fixtures; it is not in the product's runtime and not in the product's `Cargo.lock`. Framework's adapter, executor and model
crates are unchanged from `e87f33e`, and Scan adds no crate. The `public-evaluation` job still assembles the archive anonymously, verifies its checksums and builds it with no network or credentials.

**Revert** by restoring the previous revisions in [`evaluation-sources.toml`](../../integration/evaluation-sources.toml) (Framework `e87f33ed5a16cedddb473bb0630ea2d532cf4bb0`, Scan `3c47bf9503a19b7e1d3198cde11058abd2be15ef`, both approved in M04-12) together with the M04-13 revert.
