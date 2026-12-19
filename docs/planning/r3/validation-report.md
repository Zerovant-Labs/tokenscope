# P01 planning validation

From the planning worktree root run `python3 docs/planning/r3/validate-plan.py --root docs/planning/r3 --workers 2 3 8 --strict`. Standard library only. Checks use bundle data only.

82 parents, 560 children, 46 integration obligations, 129 tasks, 35 milestones, 21 gates, 287 hard edges, 81 cross-repository edges, 369 external conditions and 873 planned acceptance records. No cycles, missing edges, uncovered children, unscheduled tasks, orphan producers, duplicate packet assignments or concurrent exclusive-write and resource conflicts. No unresolved structural planning errors.

Critical path · F01 → F04 → F06 → F07 → F18 → F27 → A8 → D8 → M07 → I02 → M08 (25 units before resource constraints).

| Workers | Batches | Weighted duration | Idle slots |
| --- | --- | --- | --- |
| 2 | 67 | 147 | 5 |
| 3 | 48 | 111 | 15 |
| 8 | 33 | 65 | 135 |

This checks plan integrity and projection agreement. Runtime behavior, future hashes, authorization, capacity and actual acceptance remain unverified. No product execution is involved.
