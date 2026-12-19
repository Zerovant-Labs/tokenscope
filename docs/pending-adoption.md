# Pending consolidated adoption (V2 development phase)

Written while the V2 development phase is local-only. Nothing here is pushed, merged or CI-verified.

## Revisions this branch was built against

| Component | Revision | State |
| --- | --- | --- |
| Framework | `0d2e497538c10c59602bf5241f3a4d7887c3b043` (branch `feat/v2-remaining`, based on `d30a710`) | local, not pushed |
| Scan | `f549a801aeedc1dd9cffd9d430c100ba7b34c6f5` (branch `local/product-ops-bytes`, over `b93ef9f` product operations and `74b3f63` Framework alignment); PR 41 (Framework `d30a710` alignment) is open and unmerged | local |
| Web | `2d8090d7b00c30a38122792d4a6787a95acfc788` merged; local branch `web/key-rotation-pagination-org` at `033d27ddc8e5a8f0c824966153da79db0d6645dd` (record data-key rotation route, server-side paging on every list route, organization rename), not pushed. Not done: the table's remaining-rows button does not fetch the next server page; no profile editing; the OIDC config is a template, not a generator | local |

`integration/components.toml` and `Cargo.lock` still pin Framework `0b4c23d` and Scan `0f672be`. This branch compiles and passes its tests only with a local path patch for the eight Framework crates, kept outside the repository. `Cargo.lock` is never committed with the patch.

## Steps once the components are pushed and merged

1. Framework merges `feat/v2-remaining`; Scan aligns to that merge and merges.
2. `python3 scripts/adopt-components.py --framework SHA --scan SHA --framework-checkout DIR --apply`, then set the `tokenscope-core` `sbf-coverage` feature revs in `crates/tokenscope-cli/Cargo.toml`.
3. `python3 scripts/bootstrap-components.py`, then format, lints and tests.
4. Refresh `site/data/claims.json` from the Framework revision (`scripts/build-site.py`), the dependency review rows and the M04 receipt.
5. Pin Web's merged revision and its `web.html` digest; run the demo with `--instance`.
6. One pull request, the private verification once, and merge.
