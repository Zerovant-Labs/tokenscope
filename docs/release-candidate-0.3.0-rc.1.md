# TokenScope 0.3.0-rc.1: candidate record

**An internal evaluation candidate. Not published, no tag, no production signature, not independently verified. It makes no production-readiness claim.** `v0.2.0` is unchanged. Owner authorization: 2026-12-18, "TokenScope v0.3.0-rc.1".

## Candidate

| | |
| --- | --- |
| Source revision | `aedfb11e1f463fa327731bddb7366fda4c2172a2` (an ancestor of `main`; merged by `c9e988e`) |
| Version | `0.3.0-rc.1` |
| Product lock SHA-256 | `e7bf51de714b563dd425567d59c83f65e4aebb8b2cf18dc767cb4b244bb0ef93` |
| Components | Framework `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7`, Scan `4f390e8278cc74220326b0ded1abf38a07fb609d`, Web `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` (bundle SHA-256 `277a51ae97ca626ff9c0c93c2f980134880c9bea9128ac5b427c3301f604a6fe`) |

## Archives

Each platform is a separate directory with its archive, checksum sidecars, SBOM, provenance, third-party notices, release notes, changelog, a `DEVELOPMENT-SIGNATURE.txt` and a `release.sha256` signed with the development key. Local copies are in `~/tokenscope-releases/0.3.0-rc.1/` on the maintainer's machine; nothing is uploaded.

| Platform | Archive | SHA-256 | Bytes |
| --- | --- | --- | --- |
| Linux x86-64 | `tokenscope-linux-x86_64.tar.gz` | `ca78dbf50aa9e74f3093db30291a6ed6bf639108abbfca9784848ff565fd8b30` | 7,439,336 |
| macOS arm64 | `tokenscope-darwin-arm64.tar.gz` | `29fe7403441454a1b983e8c5da14fff67cf863f1796e172846b2a6c951556bfe` | 6,846,487 |

Signed file lists (`release.sha256`): Linux `6463dafa56827ebfd6487997aac24bdbe3c44157ecef6fcef0c425842ac84f76`, macOS `22b2ffbd1c8a167c3427e4e7f3dfe6b75da72ac106aa815f86e668ffbc43d575`.

How each was built: **Linux** in the private Verify workflow ([run 50357396957](https://github.com/Zerovant-Labs/tokenscope-integration/actions/runs/50357396957), a private repository; no archive can be built in public CI because the pinned component sources are not public). Its provenance therefore names that private workflow run, not a public one. **macOS** on the maintainer's Apple silicon machine, from a clean tree at the same revision. Each build ran once.

## Development signature

Both directories are signed with a disposable ed25519 key (`SHA256:rEFEUydqVatPcYXyssrL8FYsmoJTEtGhGSzgBIuVMDA`, comment `tokenscope-0.3.0-rc.1-dev-only`). The private key was deleted after signing; the public key and an allowed-signers file are kept with the evidence in `~/tokenscope-releases/0.3.0-rc.1/evidence/`. `integration/release-signers` stays empty: this key is not a release signer and a development signature does not make the candidate releasable.

## Qualification results

`scripts/qualify-release.py` was run once per platform directory with the C06 receipt and the C04 exception record. `sign-release.py verify` with the development signers passes for both: signed by the development identity, and provenance, archive and SBOM agree on revision `aedfb11` and the lock.

| Stage | Result |
| --- | --- |
| Dependency review (R15/O21) | PASS |
| Component pins (R04) | PASS |
| Evidence register | PASS |
| Checksums, SBOM, provenance (R15) | PASS: Linux 472 components (460 runtime), macOS 469 (457 runtime) |
| Signing readiness (R15) | MISSING-EXTERNAL: no maintainer key is listed |
| Clean-machine receipts (R19/V11) | MISSING-EXTERNAL: none; owner exception below |
| Distribution receipts (R20) | PASS as a file check only; the C04 file is an exception record, see below |

Overall: **NOT qualified** by the tool's own rule, because external evidence is missing. That is the expected result and it is not hidden here.

Other evidence for this exact revision: the private Verify run above passed every required check (fmt, both clippy runs, fixtures, Web rebuild, tests, release-check, package evidence, doctor, terminal, cargo-audit, live demo, SC02 scan case, invariant audit) and is the C06 receipt (`receipt.json`, inputs digest `55ea56cc46cd4222549502c0b83f47b35036a8a2a9f5b60de0233ccf38eeb9d5`, not reused). The hosted audit passed on the PR. On the macOS archive the maintainer extracted it, checked `SHA256SUMS`, and ran `tokenscope --version` (`tokenscope 0.3.0-rc.1`), `doctor` and the 65-check release script. The Linux archive was extracted and `doctor` was run on a hosted runner in the Verify run. These are the project's own runs.

## Owner exceptions (this candidate only)

The owner authorized candidate-specific internal evaluation exceptions for R19, V11 and R20 wherever existing evidence does not satisfy them. They are bound to source revision `aedfb11e1f463fa327731bddb7366fda4c2172a2` and to the two archive digests above. They do not carry forward to any later release candidate, to production, or to any other build, and they claim no independent verification.

- **R19** (installation on a clean machine, per platform): not met. No independent clean-machine receipt exists for Linux x86-64 or macOS arm64. Existing evidence is above and is not a clean-machine receipt.
- **V11** (independent verification of the release evidence): not met. Nobody outside the project has checked the archives, SBOM or provenance.
- **R20** (C04 and C06 receipts): C06 is met by the private Verify receipt. **C04 is not met**: the public snapshot verifies only the frozen `v0.2.0` source (`5a3b421`), the sources in this candidate have no public export and none is authorized. The file given to the qualification tool for C04 states this and is not a receipt.

## Timings (actual, from the runs that were needed)

| Step | Time |
| --- | --- |
| Private Verify with archive, Linux (caches warm) | 5m 45s of job time, 6m 0s wall clock |
| Hosted audit on the PR (pinned `cargo-audit` restored from the default-branch cache) | 19 s; the two earlier cold runs took 2m 33s and 2m 41s |
| macOS: fixtures verified | 10.7 s |
| macOS: release build (incremental) | 20.8 s |
| macOS: packaging | 2.3 s |

Each platform was built once. No benchmark runs were made.

## Remaining requirements before any publication

1. A maintainer production signing key, added to `integration/release-signers` in a reviewed change, and a production signature over the final bytes.
2. Real clean-machine receipts from a person other than the build's author for Linux x86-64 and macOS arm64 (R19), and an independent check of the evidence (V11), or a decision to publish without them.
3. A public export of the Framework and Scan revisions (C04), or the same decision about C04, and an owner decision on whether a build whose sources are private can be offered at all.
4. The owner's explicit decision to tag and publish. None of this was done, and none is authorized.
