# Pending consolidated adoption (V2 development phase)

Written while the V2 development phase is local-only. Nothing here is pushed, merged or CI-verified.

## Revisions this branch was built against

| Component | Local revision | State |
| --- | --- | --- |
| Framework | `63c1af55a6fdbfdfb4caaadc3df86e7eea1069bb` (branch `feat/v2-gaps`, on `feat/v2-remaining` `0d2e497`, on merged `d30a710`) | local, not pushed |
| Scan | `21d7f7053c38c277708f24848781938c8b63c75c` (branch `local/product-ops-bytes`; over `main` `56dda82`; PR 41 is open and unmerged) | local, not pushed |
| Web | `aeb1669da812a02798947d10d4389d8bf17bc85b` (branch `web/key-rotation-pagination-org`, on merged `2d8090d`) | local, not pushed |

`integration/components.toml` and `Cargo.lock` still pin Framework `0b4c23d` and Scan `0f672be`. This branch builds only against local checkouts: `python3 scripts/local-integration.py --framework ../tokenscope-framework --scan ../tokenscope-scan --write`, then `cargo --config target/local-integration.toml ...` (the configuration is written under the git-ignored `target/`). `Cargo.lock` is changed by such a build and is never committed; `scripts/local-integration.py --restore-lock` restores it.

## Steps once the components are pushed and merged

1. Framework merges `feat/v2-remaining`; Scan aligns to that merge and merges.
2. `python3 scripts/adopt-components.py --framework SHA --scan SHA --framework-checkout DIR --apply`, then set the `tokenscope-core` `sbf-coverage` feature revs in `crates/tokenscope-cli/Cargo.toml`.
3. `python3 scripts/bootstrap-components.py`, then format, lints and tests.
4. Refresh `site/data/claims.json` from the Framework revision (`scripts/build-site.py`), the dependency review rows and the M04 receipt.
5. Pin Web's merged revision and its `web.html` digest; run the demo with `--instance`.
6. One pull request, the private verification once, and merge.
