# Release candidate 0.3.0-rc.2: record

An internal evaluation candidate. **Not published, not signed with a production key, not independently verified.** [`0.3.0-rc.1`](release-candidate-0.3.0-rc.1.md) is preserved unchanged. Release notes: [`release-notes-0.3.0-rc.2.md`](release-notes-0.3.0-rc.2.md).

## Candidate

- Revision `99f3edc8f797b6a29187db6a97dccfff138c0c1c` (the merge of PR #143). Product lock SHA-256 `da52521ed2a78c631fd390ab8d80ffa4f37122dfa22d0590e82afc9fc75cbe9e`.
- Pins: Framework `2db6f7b5ffc328f24c0d08facef8453eeeaf57b7`, Scan `4f390e8278cc74220326b0ded1abf38a07fb609d`, Web `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa`. Unchanged from rc.1.
- Each platform was built once, with `scripts/release-rustflags.py` flags.

| Platform | Built | Archive SHA-256 | Size | Signed file list SHA-256 |
| --- | --- | --- | --- | --- |
| Linux x86-64 | private Verify run [50371640781](https://github.com/Zerovant-Labs/tokenscope-integration/actions/runs/50371640781), job 10 m 40 s | `404083feadcd979aef068320efd6c8bd1d89af4af32d6f94132eac632cdb11cd` | 7,438,433 | `189c44c327ea5380d0932eb04dbd8e967981c9da88fefa9ce3996802c23b97aa` |
| macOS arm64 | local, one build | `401a6bb6e443d9ba7b05d29c13b3de6223dcaa87b5724fcb76db5b9865dee126` | 6,845,150 | `cedbb0788f44307eff85b0d5ff870c307194c840e28311bd49e29887d5ab5b28` |

Each release directory holds the archive, SBOM, provenance, third-party notices, changelog, release notes, a development-signature note, checksum sidecars, and `release.sha256` with its signature. The archives are kept outside the repository. The Linux job was longer than rc.1's because the changed flags rebuilt the release dependencies.

## Signing

Signed with a disposable development key (fingerprint `SHA256:c3yhA5UOqTPeWoYvDHlm9eG27GTu6uk5Jud1DygJfgY`); the private key was deleted after signing. `integration/release-signers` stays empty on purpose. A development signature says only that the holder approved these bytes. `scripts/sign-release.py verify` accepts both directories against `evidence/signers`, the expected revision and the lock digest.

## Qualification

`scripts/qualify-release.py --revision 99f3edc… --c06 … --exception …` on each directory (records in [`release-evidence/0.3.0-rc.2/`](release-evidence/0.3.0-rc.2)):

| Stage | Result |
| --- | --- |
| revision, dependency review, component pins, register | PASS |
| checksums, SBOM, provenance | PASS (Linux 472 components, 460 runtime; macOS 469, 457) |
| signing readiness (R15) | MISSING-EXTERNAL: no production key; not excepted |
| R19 and V11 clean-machine and independent review | EXCEPTED (owner exceptions, below) |
| R20: C06 | satisfied: genuine private Verify receipt for this revision (inputs digest `37f3b415a44e…`, 14 checks, no credentials) |
| R20: C04 | EXCEPTED |

Exit status 3: not releasable, because the production signing key is still missing. Without the exception files the same run exits 3 with R19, V11 and C04 missing.

## Owner exceptions

R19, V11 and C04 are excepted for this candidate by the owner's approval of 2026-12-19. Each record is bound to the revision above and to both archive digests, applies to nothing else, and claims no independent verification. C06 is not excepted: its receipt is real. An exception is never counted as evidence.

## Distribution check

`scripts/check-binary-distribution.py --accepted docs/release-evidence/accepted-third-party-paths.json` on both directories:

- No builder username or home directory, no development path and no private checkout hash in either binary. rc.1's macOS binary embedded the builder's home 622 times.
- Remaining third-party paths: 21 occurrences of a former developer's home directory, from the compiled SPL Memo program in `mollusk-svm-programs-memo`. Investigated: every published version carries it, so there is no upstream alternative. Not patched; recorded as accepted information.
- The notices list 3 components with no licence text and what was found for each (`licence-investigation.json`). Six `mollusk-svm` crates are recorded as licence-file-only. Result: REVIEW for the three, which needs a person, not a rebuild.
- Private component file names (Framework, Scan) appear in panic locations as `/deps/<name>/…`; no source is shipped.

## Remaining before any publication

A production signing key and signature (R15); independent clean-machine receipts and verification (R19, V11); a decision on C04 for a binary-only release; professional review of the three unresolved licences and of the licence notices; the binary licence terms; the publication decision. None of these needs another candidate unless the product changes.
