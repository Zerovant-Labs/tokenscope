# M04-12 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner approved, on 2026-12-18, these exact revisions for evaluation-source export, subject to the existing
redistribution and source-boundary safeguards:

| Component | Approved revision | Where it stands |
| --- | --- | --- |
| Framework | `e87f33ed5a16cedddb473bb0630ea2d532cf4bb0` | Pinned by [M04-12](../component-updates.md#m04-12). In `evaluation-sources.toml` |
| Scan (M04-12) | `3c47bf9503a19b7e1d3198cde11058abd2be15ef` | Pinned by M04-12. In `evaluation-sources.toml` |
| Scan (#24) | `0ec9e29803530f2c95a854c9d59ce97ad6ffaff6` | Approved, not pinned at this commit. Not in `evaluation-sources.toml`, which lists only the composition the manifest pins |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` | Retained. `web.html` is unchanged through Web `c1625cd` |

It authorizes no release, no durable distribution and no change to repository visibility. `v0.2.0` is not rebuilt, republished or modified, and the frozen
public snapshot (`integration/public-snapshot.toml`) is untouched. **No later revision is approved.** A new composition needs its own approval of exact revisions.

**Scoped source review of the approved revisions** (diffs read from clones, with pattern scans of the added lines):

| Range | Files | Manifest, lock or license | Credentials, keys, tokens | Local paths | Symlinks, submodules | Authors |
| --- | --- | --- | --- | --- | --- | --- |
| Framework `c263de2..e87f33e` | 6, +537 −62 | none | none found | none found | none | the owner |
| Scan `66b3105..3c47bf9` | 5, +597 −17 | `Cargo.toml` and `Cargo.lock` | none found | none found | none | the owner |
| Scan `3c47bf9..0ec9e29` | 4, +777 −5 | none | none found | none found | none | the owner |

The Scan manifest change adds one direct dependency, `ring` 0.17, a registry crate already in the build through the HTTP client; no source is vendored. It is
covered by the [dependency review](../dependency-review.md#periodic-review) entry for 2026-12-18. This is a scoped review by an agent. It is not a legal or licence
review, and no redistribution blocker was found within that scope.

The `public-evaluation` job still assembles the archive anonymously, verifies its checksums and builds it with no network or credentials. **Revert** by restoring the
previous revisions in [`evaluation-sources.toml`](../../integration/evaluation-sources.toml) (Framework `c263de2231d70c2d06ce0b5377e0b88d6203db20`, Scan
`66b3105b3627e7ffdfc9a2a6ccdabc592d3d2a82`) together with the M04-12 revert.
