# Clean-machine qualification procedure (R19, V11)

Planning revision TS-R2-7CB93BB6-P01. A reusable procedure for any later release candidate on **Linux x86-64** and
**macOS arm64**. It is not tied to one revision: the maintainer supplies the values for the candidate being qualified.
[`independent-verification.md`](independent-verification.md) holds the checklist and receipt rules for candidate
`5a3b421` and stays as that record. Nothing here issues a release, signs anything or claims a platform is qualified.

## What counts

R19 needs an **independent** installation: a person who did not build the files or write the change under test, on a
machine with no TokenScope checkout, build cache or development credentials. A run by an agent, by the maintainer or on a
development machine is a useful check and is recorded as one. It never satisfies R19 or V11, whatever it finds.

## The maintainer gives the verifier, through two channels

| Through | What |
| --- | --- |
| The release location | The archive, its `.sha256`, the provenance, the SBOM and, once a release is signed, `release.sha256` and its signature |
| A second channel (a message the verifier can attribute) | The candidate revision, the archive SHA-256, the `Cargo.lock` SHA-256, the package version, and the maintainer's public signing key |

The expected values must not come from the archive's own files; otherwise a replaced archive vouches for itself.

## Procedure

1. **Prepare.** A machine with no checkout. Copy `scripts/qualify-install.py` and, for a signed release, `scripts/sign-release.py` and the signer
   file. Python 3.11 or newer is the only requirement for the first; `ssh-keygen` for the second.
2. **If the release is signed**, run `python3 sign-release.py verify <release directory> --signers <file> --expect-revision <SHA> --expect-lock-sha256 <HEX> --expect-archive-sha256 <HEX>`. It
   refuses a changed, missing or extra file, a tampered or substituted signature or manifest, a provenance that names another archive or has
   the wrong digest, a modified build tree, a sidecar that disagrees, and values that differ from the ones the maintainer gave.
3. **Run the checks:** `python3 qualify-install.py --archive <archive> --archive-sha256 <HEX> --provenance <file> --expect-revision <SHA> --expect-lock-sha256 <HEX> --version <V> --verifier-role <role> --out receipt-draft.md`.
   It extracts into an empty directory, checks the archive's own checksum list, runs `--version`, `doctor` (`environment OK`), the vulnerable control
   (exit `1`, 8 invariant violations, 0 setup errors), the corrected control (exit `0`, 0 violations, 0 setup errors) and reads the report (it names
   `INV-ACCT-001` and `INV-SOLV-001`). It records which environment observations it could make.
4. **Step 9 by hand.** The three required-property declarations and their strict reports are not automated. Follow the checklist.
5. **Make it a receipt.** The draft is headed *UNATTRIBUTED DRAFT. Not a receipt.* The verifier adds their name, role, an independence statement in their
   own words, how the files were obtained, deviations and a result per platform, then signs it (`ssh-keygen -Y sign -n file ...` with a key the
   maintainer knew beforehand) or posts it from their own GitHub account. An unsigned, unattributed note is not a receipt.
6. **Record both platforms.** Repeat on the second platform. A platform that was not run stays unqualified.

## What the checks cover, and do not

They cover integrity of the files, identity of the build inputs against values obtained separately, installation from nothing, and the two
controls. They do not cover whether the verifier is independent, whether the archive was obtained over a separate channel, supply-chain
attestation (provenance here is generated and unsigned unless the owner enables attestations), a production signing identity (none exists), or
platforms other than the two named.

## Tests

`scripts/test-sign-release.py` and `scripts/test-qualify-install.py` use throwaway keys and a stub binary. They show that each refusal above fires.
They do not exercise a real archive, which only a real packaging run produces.
