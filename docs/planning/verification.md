# Verification matrix and receipts

Revision **TS-R2-7CB93BB6-P01**. This matrix is for future authorized implementation. During planning, inspect documents, source declarations, Git objects and existing run metadata. Read the [task register](registry.json) for exact ID-level acceptance and file assignments.

| Gate | Producer → reviewer | Required acceptance evidence |
| --- | --- | --- |
| Property and saved evidence | A02/Q04/Q06/Q22/A04/Q21/F01 → M01/TUI10, W01/WEB05/WEB06 | Distinguish campaign/batch identities and required/observed properties. A legacy artifact with absent applicability, an explicit false, a true with partial required coverage, redaction and a value above 2^53−1 must retain distinct meanings at consumption. |
| Scope and portability | A03/Q23/X25–X27, E14/E15/F02 → X28, WEB10–14 and TUI14 | Bind disposition to profile/runtime/binary scope. A mismatched or missing identity in saved comparisons prevents an unqualified verdict. Check sample, manifest and redaction receipts. |
| Existing scanner | SC01/SC02 → SC03/SC04; Scan → Web and master | Validate mock program, absence, RPC error and missing score against the wire model. Keep list/null distinctions and backend limitations. Accept SC04 as standalone evidence and V17 as provider integration. |
| Local product views | Framework handoffs → M01/M02/TUI10/TUI11 → TUI06/TUI18 and V08/V09 | Import preserves source bytes and never starts a job. Test unsupported versions, malformed/oversize data, unavailable evidence, numeric precision, safe text and terminal restoration. |
| Browser | W01 and producer samples → WEB03–15/WEB21/V16 | Five established Chromium cases are baseline. Use safe mocked responses for denied, unavailable, malformed and stale states, keyboard and viewport checks. WEB21 and V16 share one suite. |
| Composition | Producer SHA → Scan when applicable → master M04 | Exact source revision, single Framework identity, original lock semantics, fixture hashes, rebuilt Web bytes, affected standalone and composed checks, documented rollback. Capture tested trees separately from branch tips. |
| Distribution | C01/C10 baseline → C02/C03/C04/C05/C06 → C07 | Distinguish an offline host compile from complete offline tooling/fixtures. Require approved durable anonymous download and real authorized private fetch, out-of-scope denial and isolated build evidence before visibility approval. |
| Customer controls | Master O01/O23/A05 → Web A06/O08/O09/O15/O16/O17/W02 → master V19/O22/V24 | Exercise a synthetic lifecycle with organization-bound access, denial, revocation, redaction, deletion and recovery. Independent owner and reviewer acceptance precedes any external operation. |
| Release, operations and pilot | R04/R14/R19/V11 → R05; O01/O04/O05/S07 → V21 | Platform-specific archive and content hashes, independent installation and declared support. Private consent and scope precede a pilot; only cleared summaries enter a public receipt. |
| Verification aliases | R11/V10; Q24/V20; E20/V22; WEB21/V16 | Record both IDs against the same evidence and revision. Preserve independent verification where the original checklist calls for it. |
| Held work | Nine deferred IDs plus S13, which depends on A07 | Retain priority and prerequisites. No implementation writer, executable research brief or publication of restricted detail. |

## Known-good revision evidence

- Master migration and baseline allocation: [migration ledger](https://github.com/Zerovant-Labs/tokenscope/blob/f95fed75e9adb8d5577daa7d1fde69213ca0ee4e/docs/migration-status.md) and [cutover CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49264522511). Preserve 373 aggregate default tests, nine overlapping opt-in executions, and 65 release checks.
- Components: [Framework CI](https://github.com/Zerovant-Labs/tokenscope-framework/actions/runs/49263376311), [Scan CI](https://github.com/Zerovant-Labs/tokenscope-scan/actions/runs/49263392219), [Web CI](https://github.com/Zerovant-Labs/tokenscope-web/actions/runs/49257950465).
- Product main `99339396d79cbbe2601b8a92f0a85b234a34a6ac`: [CI](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114486), [live demo](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114375), [audit/SARIF](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114226), [closure](https://github.com/Zerovant-Labs/tokenscope/actions/runs/49322114222).
- [PR #14](https://github.com/Zerovant-Labs/tokenscope/pull/14) and [archive and Docker receipts](https://github.com/Zerovant-Labs/tokenscope/blob/99339396d79cbbe2601b8a92f0a85b234a34a6ac/docs/post-migration-closure.md). The reviewed archive SHA-256 was `3cc09c02ee8e6adbf63351f2adb5397c5454c76ec621deb9b65bd2514526666b`. Private authorization and durable publication still require their own receipts.

## Planning acceptance

Require a one-to-one match between the original index, detailed task cards and master register. Verify ID, owner, priority, original status/gate and the exact prerequisite set. Classify every ID once, check every declared write/read file against its repository tree or proposed-file declaration, and verify that each wave has one writer per repository. Validate the task and contracted packet graphs separately. Compare the distributed execution plan byte-for-byte with its master copy and verify every PR head and tree before issuing the operator receipt.
