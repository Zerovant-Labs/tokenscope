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
| Docker image and runtime | VERIFIED in [hosted job 151588310638](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810524/job/151588310638). The [container check](../scripts/check-container.py) passed against the built image. Local Docker CLI has no daemon; no local image execution is claimed. |
| Evaluation source distribution | VERIFIED in [hosted job 151588310042](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810524/job/151588310042): credential-free source assembly, archive/content checksums, unchanged lock and an extracted no-network/empty-Cargo-home build all passed. Anonymous publication remains an owner gate under the [distribution design](distribution-policy.md). |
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

## Successful closure candidate

PR 14 head `e593ac45a24260dc364f6c2091b21c366b4b0df1` passed all four workflows:

| Workflow | Successful run |
| --- | --- |
| Existing CI | [49270810702](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810702) |
| Live demo | [49270810499](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810499) |
| Security Audit/SARIF | [49270810433](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810433) |
| Docker and public evaluation | [49270810524](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49270810524) |

GitHub checked out its PR merge candidate
`c0d6e493700fff8860915285b137046f288a9213`; that exact source identity is in
the evaluation provenance and artifact names. The tested container image ID
was `sha256:3b1ddc520b993fecd8ab2485c88ac5a4d8f343a64c2fd6ad8d2b71c383df716d`.
It reported `tokenscope 0.1.0` and served embedded Web SHA-256
`39b160d8eb7c3f861a011b024ee61e4a2f31334c0c066b56a50b336839268b22`.

Run `49270810524` retains the checksummed evaluation tarball and container
evidence JSON as review artifacts. These artifacts are not public releases,
and their availability does not satisfy the durable anonymous-download gate.
An independent download verified tarball SHA-256
`3cc09c02ee8e6adbf63351f2adb5397c5454c76ec621deb9b65bd2514526666b`,
all 20,085 content checksums, the unchanged product lock, and the retained
product/component licenses and upstream MIT license. The provenance inventory
accounts for 516 resolved Cargo packages, including the product workspace.
The subsequent evidence-only documentation commit does not alter any tested
Docker, exporter, workflow, Rust, Web, dependency or fixture inputs.

The [owner decision table](distribution-policy.md#visibility-gate-and-remaining-owner-decisions)
defines the stopping point. Retain the approved artifacts and normal PR
history; do not proceed to repository visibility, private credential
provisioning, release publication or unrelated feature work in this phase.
