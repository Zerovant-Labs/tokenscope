# TokenScope 0.3.0-rc.2 release notes

**An internal evaluation candidate. It is not published, not signed with a production key, and not independently verified.** Its signatures are development signatures made with a disposable key that has been deleted. [`0.3.0-rc.1`](release-notes-0.3.0-rc.1.md) is preserved unchanged and is not retracted; this candidate replaces it for evaluation because its binaries and notices are cleaner.

## What changed since 0.3.0-rc.1

The product is unchanged: same Framework `2db6f7b`, Scan `4f390e8` and Web `9f01a08`, same commands and HTTP contract v1. The version string and the product lock (its version entries) differ.

- **Paths.** The release binaries are built with every machine path remapped (`scripts/release-rustflags.py`), so they do not embed a builder's username, home directory, Cargo directories or the private component checkout identifiers. `scripts/check-binary-distribution.py` verifies it.
- **Third-party notices.** Licence texts are found for more components: the crate, a declared licence-file path, a licence directory, a git checkout, or the upstream repository at the commit the crate records. Three components still have no text and are listed with what was investigated. Six `mollusk-svm` crates declare a licence file but no SPDX expression; the notices say so instead of asserting one.
- **Qualification.** `scripts/qualify-release.py` reports satisfied, excepted, missing and failed evidence separately, and binds receipts and exceptions to this revision and these archive digests.
- **Repository.** Compiled Python files are no longer tracked.

## Known third-party content

Both binaries still contain build paths from the deployed SPL Memo program that the `mollusk-svm-programs-memo` crate ships as compiled bytes (a former developer's home directory, 21 occurrences). Every published version of that crate carries it, so no supported upstream alternative exists today. The compiled program is not patched. The record is in `docs/release-evidence/accepted-third-party-paths.json`.

## What this candidate is not

- It is not published. No release tag is created for it and `v0.2.0` is unchanged.
- It carries no production signature, and has not been independently verified.
- It has candidate-specific owner exceptions for R19, V11 and C04. They bind to this candidate's exact revision and archive digests, do not carry forward, and claim no independent verification. C06 is satisfied by a genuine private Verify receipt for this revision.
- Three third-party components have no licence text, and the licence notices are not a legal review. They need professional review before any publication.
- It makes no claim about production readiness, customer-facing service or any real third-party program.

The archives, digests and the qualification record are in the candidate record, added once the archives exist.
