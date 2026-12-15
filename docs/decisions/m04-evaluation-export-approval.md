# M04 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. This record carries the owner's
decision to approve two exact public component revisions for the evaluation
export, and the review that supported it. It follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).

## Owner decision and scope

The owner authorized a narrowly scoped redistribution review and, if it
passed, approval of exactly these revisions:

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | [`df4d6e0`](https://github.com/Zerovant-Labs/tokenscope-framework/commit/df4d6e09471a72a64b0621bd55d1bf4a126cff58) | `23cb3df2979ba32e4228f3223f372510533dfd6b` |
| Scan | [`ca42955`](https://github.com/Zerovant-Labs/tokenscope-scan/commit/ca429554cfc4ffd270457cdb3877fe0850f3baea) | `3a15ee1763fb1b9deeea8cc3ba98ded84578932b` |
| Web | [`11f9bc5`](https://github.com/Zerovant-Labs/tokenscope-web/commit/11f9bc5d6b9dd8c12b3898e6a7fbb8bdb2ec1de8) | unchanged |

The approval does not cover any newer revision. It adds no range or wildcard,
changes no repository visibility and publishes no release. The exporter still
fails closed unless every manifest pin equals its approved revision, and the
allowlist keeps one revision per component. An older public snapshot keeps its
own lockfile, source manifest and checksums, and is not rewritten. Reverting
the approval commit restores the previous allowlist.

## Review of the selected trees

Both revisions descend from the previously approved ones. The reviewed delta
is 42 Framework files and 12 Scan files, plus a scan of the whole trees.

- **License and notices.** No `LICENSE`, `NOTICE` or `COPYING` file changed.
  Framework keeps its Apache-2.0 `LICENSE` and the Anchor example's upstream
  MIT `demo/escrow-anchor/LICENSE`. Scan keeps its Apache-2.0 `LICENSE`.
  Every crate in both trees declares Apache-2.0. The exporter copies these
  files in the committed trees.
- **Third-party code.** The composed product lock adds no package. The only
  new edge is Scan's `tokenscope-model` dependency on the Framework package.
- **Secrets and credentials.** No private key, token, API key, password or
  credential-like file name in either tree. No email address or local path in
  the added lines.
- **Confidential material.** The added documents are specifications, the
  public Framework evaluation guide and planning indexes. The planning
  indexes only state that restricted research, private infrastructure and
  customer evidence stay outside these repositories. Matches for
  "confidential" are Token-2022 extension names. No customer, engagement or
  held-research content.
- **Fixtures.** The new saved-evidence and response samples are synthetic.
  Their addresses are well-known program IDs, IDs already present in the
  previously approved tree, and two IDs from owned test fixtures.
- **Export boundary.** No symlinks, submodules or binary files are in either
  tree, which the exporter would reject. No build output, history or Git
  configuration is exported.

The review found no redistribution blocker.

## Verification

The `public-evaluation` job of the closure workflow, which failed closed on
the integration PR alone, runs against the combined candidate. Its result is
recorded on the approval PR.
