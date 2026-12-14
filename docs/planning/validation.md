# Planning recovery validation

Revision **TS-R2-7CB93BB6-P01**. Static recovery validation on 2026-12-14; implementation requires separate owner approval.

## Recovered checkpoint and repair

All four isolated planning branches survived at the [recorded main revisions](README.md). Master register, contracts, schedule, verification matrix, operator runbook and four canonical repository plans existed. Component distributions, planning commits, remote planning branches and PRs had not been created. Existing repository history and user files were preserved.

The master and Framework Markdown gate/evidence tails had two newline separators inserted between every character. Removing exactly those separators restored every original character and requirement. The master plan decreased from 20,643 to 1,273 lines; Framework decreased from 27,475 to 1,057. Prefixes, registry and other existing plans were unchanged. No accidental duplicated task assignments were found. Local originals remain available for the round-trip comparison.

## Static results

| Check | Result |
| --- | --- |
| Checklist digest | `7cb93bb6d8a33ba108ea705e03cafbd9d003621e0eae0a9497a22852520021d9` |
| Task coverage | 246 unique IDs; index, detail, register and repository plans agree |
| Ownership | Master 99; Framework 104; Scan 9; Web 34 |
| Dependency graph | 340 original edges, 73 cross-repository; task and packet graphs acyclic |
| Scheduled work | 177 cards, 81 batches; master 34, Framework 25, Scan 7, Web 15 |
| Other IDs | 49 accepted evidence, nine owner decisions, nine deferred, one research-dependent hold, one recurring integration gate |
| Dispatch | 34 conditional waves; unique batch membership, contiguous task positions, exact packet prerequisites and inherited owner gates |
| Write claims | Existing/proposed paths match pinned Git trees; one writer per repository per wave; no overlapping active claims; master integration claims remain lead-owned |
| Handoffs | Producer/consumer references, input/output contracts, acceptance, receipts and contract excerpts agree |
| Publication | Reserved research uses ID-only assignments; no original restricted titles, private environment locations, credentials or customer records in published planning files |
| Independent review | Static coverage, consistency, privacy and lossless repair review passed before distribution |

The existing local `validate_planning.py` was completed to check all gate/evidence entries as well as scheduled cards, exact packet order/positions, upstream owner gates, handoff inputs and consumers, contract excerpts, proposed claims and malformed Markdown. Nine negative fixtures were rejected: duplicate ID, wrong owner, missing prerequisite, duplicate batch position, wrong path state, missing consumer, missing input contract, character-split Markdown and missing held-card acceptance. Restored fixtures passed.

The local command is `python3 planning/TS-R2-7CB93BB6-P01/validate_planning.py <checkouts> <local-checklist>`. Angle-bracket arguments denote local inputs; restricted reconciliation, the checklist and validator remain local. After the master commit, run the same command with `--distributed` to verify byte-identical component execution plans and immutable master references. Record actual commits, PR heads, changed paths and remote checks in the distribution receipt; this pre-distribution report does not claim those checks have already run.

## Check limitations and implementation boundary

No application tests, builds or new implementation were run. Historical evidence in [verification.md](verification.md) remains attributed to its original revision. Planning commits intentionally use `[skip ci]`; skipped or absent checks are not passes. GitHub documents that required checks for skipped workflows can remain pending and block merging: [skipped workflow behavior](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/skip-workflow-runs). Planning PRs remain open for review and must not be merged by this task.

The nine [owner decisions](README.md#decisions-still-with-owners), consent, private operations, release and deferred-research gates remain in force. The exact first proposed assignments are in the [operator runbook](operator.md#first-launch-after-implementation-approval); no implementation authorization follows from this recovery.
