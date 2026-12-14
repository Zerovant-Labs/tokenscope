# Post-migration closure

## Scope and migration acceptance

The local `token-AGENTS.md` directive is TS-MULTIREPO-R1. Its technical
migration is complete: three independently verified component repositories,
the pinned product composition, source/test inventories, preserved history,
clean-checkout and archive evidence, and a merged canonical product cutover.
The [migration ledger](migration-status.md) records the exact revisions and
all verification locations. This closure does not repeat extraction or
rewrite that evidence. The original untracked instruction file is preserved.

At closure start, product `main` is
`f95fed75e9adb8d5577daa7d1fde69213ca0ee4e` (merged ledger PR 13). All hosted
workflows completed successfully on that exact HEAD:

| Workflow | Verified run |
| --- | --- |
| CI: lint, test and dependency audit | [49267470611](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49267470611) |
| Live demo | [49267470727](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49267470727) |
| Security Audit and SARIF | [49267470634](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49267470634) |

The product's working checkout matches that remote HEAD; the three public
component heads remain the cutover heads in the migration ledger. The
existing component revisions, product lock, fixture checksums, embedded Web
bytes, scoped advisory exception, licenses and rollback ref are preserved.

## Closure deliverables and gates

| Item | Result |
| --- | --- |
| Current master hosted CI | VERIFIED at the exact SHA and runs above. |
| Component version/update policy | Documented in [component updates](component-updates.md); no release tags or version bumps issued. |
| Docker image and runtime | VERIFIED in [hosted job 151585652393](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270045621/job/151585652393) at closure source `450b8c8f54fa2808bbc401085eccd5ae36ad3bcf`; the [container check](../scripts/check-container.py) passed against the built image. Local Docker CLI has no daemon; no local image execution is claimed. |
| Evaluation source distribution | Implemented approved-public revision exporter, preserved source/license inventory and checksums; [distribution design](distribution-policy.md) records publication gates. Hosted credential-free assembly and no-network extracted build must pass. |
| Private integration | DESIGN COMPLETE, PROVISIONING BLOCKED on owner-selected private environment and least-privilege App. No private authorization result is claimed. |
| Visibility changes | NONE. Replacement public retrieval and actual private-CI arrangements must both be verified first. |

The Docker check builds the canonical Dockerfile, executes CLI help/version,
checks health and both embedded HTML routes, verifies API error boundaries
and exercises invalid scan input. Runtime checks use no network, a read-only
root filesystem, non-root UID, no capabilities and temporary `/tmp`; no
demonstration fixture is installed or deployed. The source build retains
the product lockfile and compiles from its archive without private credentials
or dependency network access. Full fixture regression evidence remains in
the migration ledger and the existing CI; it is not replaced by these checks.

The first credential-free archive assembly and all content checksums passed
in run `49270045621`. Its isolated compile stopped before compilation because
rustup attempted to provision Rust 1.99.0 on a read-only filesystem. The
verification now explicitly prepares that exact toolchain before entering the
no-network container. That failed attempt is not counted as a build pass.

The [owner decision table](distribution-policy.md#visibility-gate-and-remaining-owner-decisions)
defines the stopping point. Retain the approved artifacts and normal PR
history; do not proceed to repository visibility, private credential
provisioning, release publication or unrelated feature work in this phase.
