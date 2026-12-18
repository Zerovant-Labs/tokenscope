# M04-16 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. On 2026-12-18 the owner's delegate, acting under the owner's standing authorization to resolve discretionary approvals, approved these exact revisions for M04-16 adoption and evaluation-source export, subject to the existing redistribution and source-boundary safeguards: Framework `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7` (unchanged from M04-15), Scan `4f390e8278cc74220326b0ded1abf38a07fb609d`, and Web `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` retained while the distributed bundle is unchanged. It authorizes no release, no durable distribution and no change to repository visibility. `v0.2.0` is not rebuilt, republished or modified, and the frozen public snapshot is untouched.

| Component | Pinned by M04-16 | Export approval |
| --- | --- | --- |
| Framework and fixtures | `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7` (unchanged) | Approved by [M04-15](m04-15-evaluation-export-approval.md) and retained |
| Scan | `4f390e8278cc74220326b0ded1abf38a07fb609d` | **Approved** on 2026-12-18 and named in `evaluation-sources.toml`. The M04-15 approval of `f191f08` is superseded for the exporter |
| Web | `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` (unchanged) | Approved earlier and retained |

**No other revision is approved.** A future composition needs its own approval of exact revisions.

**Scoped source review** (diff read through the GitHub compare API, pattern scan of added lines; an agent's review, not a legal or licence review): Scan `f191f08..4f390e8` is 7 files, +980 −0, one author (the owner): a new `pilot` module and its tests in `tokenscope-scan`, `docs/scanner.md`, and the synthetic fixtures `fixtures/pilot/{report.md,scan.json,scope.json}`. No manifest, lock or licence file changed, no credential, key or token pattern and no local path was found in the added lines, and no binary or patch-less file is present. The composed lock moves only the Scan source line (digest `a94af7df…bf72`), reviewed in [dependency-review.md](../dependency-review.md).

**What this does and does not change in the product.** The pilot profile is a library module in Scan. No `tokenscope` command calls it yet, so the CLI's behavior and output are unchanged.

**Revert** by restoring Scan `f191f085b86a3e98aa63648876216bf39015d8f8` (approved in M04-15) in [`evaluation-sources.toml`](../../integration/evaluation-sources.toml) together with the M04-16 revert.
