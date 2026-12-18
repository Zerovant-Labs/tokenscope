# TokenScope 0.3.0-rc.1 release notes

**An internal evaluation candidate. It is not published, not signed with a production key, and not independently verified.** Its signatures are development signatures made with a disposable key that has been deleted. Read [what this candidate is not](#what-this-candidate-is-not) before relying on it.

## What changed since v0.2.0

- **Confidential-transfer awareness.** Confidential-transfer mint and account configuration is decoded. An invalid combination of confidential extensions is rejected on the pinned runtime. A token amount that cannot be observed, such as a confidential balance, is reported as not applicable with a reason and is never reported as held. A generic check that used to read a missing balance flow as zero, and could report it held, is fixed. No proof is generated and no confidential amount is recovered. Run output can now list a `balance_unobservable` flow for such an account.
- **Evidence and assurance wording.** One table of evidence classes, runtime-keyed assurance scope, and a regression matrix that refuses mismatched imports without comparing values.
- **Evaluation fixtures.** A recorded comparison of the seeded, guided and stateful scenario strategies on the owned escrows. It does not rank them for finding unknown defects.
- **Provider.** Scans and batches run in bounded worker processes and stop when the client disconnects or at a deadline (`504`). Token-protected `/api/ready` and `/api/metrics`. A run no longer overwrites a different campaign with the same ID; it exits `3`.
- **Scanner page.** `not-compared` checks are labelled, an earlier `ok` is explained, a security and trust section is added, and import and heading accessibility are improved. HTTP contract v1 is unchanged.
- **Operations tooling.** Offline release qualification in one command, local monitoring with alert de-duplication, recovery and history, a Prometheus text export with alert rules, a TLS termination guide, and a synthetic engagement lifecycle check.
- **Release signing.** `scripts/sign-release.py` signs and verifies a release directory offline.
- **Pilot assessment profile (library only).** Scan carries a fixed scoping checklist and report layout for a first pilot. No command calls it yet.

Components: Framework `2db6f7b`, Scan `4f390e8`, Web `9f01a08`. The full list is in the [changelog](../CHANGELOG.md).

## Upgrading from v0.2.0

The product lock changed, so a declaration written for v0.2.0 names a lock that no longer matches. Update `runtime.dependency_lock_sha256` in new declarations and keep saved declarations and campaigns unchanged; they describe the build that ran them. See [product lock identity](../FORMAT.md#product-lock-identity). Run output may show a `balance_unobservable` flow where earlier output showed none.

## What this candidate is not

- It is not published. No release tag is created for it and `v0.2.0` is unchanged.
- It carries no production signature. The release directory is signed with a development key; the matching public key and the signing record are retained so the signature can be checked, and the private key is deleted. A development signature says only that the holder of that key approved these bytes.
- It has not been independently verified. Its release evidence is generated and has not been checked by anyone but the build and the project's own scripts.
- It has candidate-specific owner exceptions for R19, V11 and R20. They bind to this candidate's exact revision and archive digests, do not carry forward to any later release, and claim no independent verification. The exception record names what was and was not checked.
- It makes no claim about production readiness, about customer-facing service, or about any real third-party program.

The archives, checksums, SBOM, provenance, third-party notices and the qualification record are named in the candidate record, which is added once the archives exist.
