# C07 migration readiness: restricting component source

Status: **prepared, not executed.** The owner's long-term intention is to restrict access to proprietary implementation source and distribute approved binaries; visibility stays as it is for now and C07 stays deferred. Nothing here changes visibility, buys a subscription or creates a credential. Checked 2026-12-19 against this checkout and the GitHub API.

## Current state

`tokenscope`, `tokenscope-framework`, `tokenscope-scan` and `tokenscope-web` are public; `tokenscope-integration` is private. Run `python3 scripts/c07-inventory.py` for the current list of what depends on that.

## Source exposure inventory

| Exposed now | What making repositories private does |
|---|---|
| Framework, Scan and Web source and history, public since creation | Stops new anonymous reading. **Does not retract** existing clones, forks, caches or archives. |
| `v0.2.0` release asset `tokenscope-evaluation-source-5a3b421….tar.gz` in the public product repository: component source and vendored dependencies at the `v0.2.0` pins | **Stays public.** Public CI builds from it. Removing it would break public verification and alter a published release; neither is authorized. Treat the `v0.2.0` component source as permanently public. |
| Pins, repository URLs, crate names and revisions in this public repository (`Cargo.toml`, `integration/components.toml`) | Still visible. They name private repositories but grant no access. |
| `integration/fixtures/*.SHA256SUMS` and test fixtures vendored here | Still public; digests and synthetic data, not implementation source. |
| Documentation and website text describing component behaviour, limits and schemas | Still public; review for anything that should not be. |
| Built binaries (release archives) | Contain panic paths naming component files under `/deps/<name>/`, checked by `scripts/check-binary-distribution.py`; no source. |

## Compatibility to resolve before changing anything

- **Authenticated Framework access for Scan.** Scan's `Cargo.toml` fetches Framework over anonymous HTTPS. Once private, Scan CI and every developer need a credential. Options: a GitHub App installation token with read access to Framework only (the private integration workflow already works this way for builds), or a read-only deploy key with `CARGO_NET_GIT_FETCH_WITH_CLI`. Prefer the App: scoped, short-lived, revocable. No credential goes into a repository or a log.
- **Product builds.** This repository's Cargo git dependencies (see the inventory) need the same credential locally. Public CI is unaffected while it builds the published snapshot; any job that fetches current component source must run in the private integration workflow.
- **Private CI limits.** Private repositories on the free plan lose branch and tag rules and secret scanning, and draw on limited Actions minutes and storage ([detail](../distribution-policy.md#c07-readiness-not-authorized)). Decide the plan first; buying it needs the owner.
- **Repository protection.** Before flipping: record current rulesets for all five repositories, confirm the replacement controls (required private Verify status, review rule), and confirm who keeps admin.
- **Links.** Reader-facing links to component repositories (README, documentation index, website claims data) would return 404 to anonymous readers. Before the change, point them at copies in the public repository or mark them as private; `c07-inventory.py` lists them.
- **Licences.** Nothing already distributed under a licence is withdrawn by a visibility change; a professional review of the distribution terms is still outstanding.
- **Binary-only installation.** The archives and their verification are described in [binary distribution](../binary-distribution.md). Still missing: a production signer, a publication decision and a download location.
- **Public snapshot.** `integration/public-snapshot.toml` pins the `v0.2.0` snapshot. A future public verification of newer code needs a new, owner-approved publication decision, or public CI stays on the old snapshot.

## Migration procedure (only after owner authorization)

1. Freeze merges; record the revisions, rulesets and visibility of all five repositories.
2. Create the App permissions (read contents, Framework and Scan) and prove one authenticated fetch and build in a throwaway branch, with out-of-scope access denied.
3. Update reader-facing links; merge; run the normal verification once.
4. Change visibility in this order: Web, then Scan, then Framework (dependents last lose anonymous access first, so a failed step leaves the dependency readable).
5. Run one private Verify from a clean state and one anonymous clone/build of the public repository (snapshot path).
6. Unfreeze; record the result.

## Rollback

Setting a repository back to public restores anonymous access; it does not restore rulesets, stars, forks or secret-scanning settings lost by the change, so re-apply them from step 1's record. Revert the link and credential commits. If only CI breaks, keep the repository private and fix the credential; a visibility flip is not a CI fix. Public exposure that already happened cannot be rolled back.

## Not done

No visibility change, plan purchase, App permission change, link rewrite or trial fetch has been performed.
