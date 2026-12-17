# Independent verification checklist (R19, V11)

Planning revision TS-R2-7CB93BB6-P01. Run it once per platform, Linux x86-64 and macOS arm64, on
the **replacement** `0.2.0` candidate. Candidate `b3df807` is superseded for release, so do not
request full qualification of it.

## Before starting

The maintainer fills these in and gives the verifier the files.

| Item | Value |
| --- | --- |
| Candidate revision (40 characters) | |
| Package version | |
| Archive name and SHA-256, per platform | |
| Provenance and SBOM SHA-256 | |
| `Cargo.lock` SHA-256 | |

The verifier did not build the files and did not write the change under test. The environment has
no TokenScope checkout, build cache or development credentials.

## Steps

| # | Check | Command | Expected |
| --- | --- | --- | --- |
| 1 | Identity | Compare the revision in `*.provenance.json` with the table | Same revision, `generated, unsigned` or an authorized attestation |
| 2 | Checksums | `shasum -a 256 -c <archive>.sha256` and the provenance and SBOM sidecars (`sha256sum -c` on Linux) | All `OK`, and the digests equal the table |
| 3 | Fresh installation | Extract into an empty directory, then `shasum -a 256 -c SHA256SUMS` inside `tokenscope/` | All `OK` |
| 4 | Version | `./tokenscope --version` | The candidate version |
| 5 | Doctor | `TOKENSCOPE_PROGRAM_DIR="$PWD/programs" ./tokenscope doctor` | `environment OK` |
| 6 | Vulnerable control | `./tokenscope run --target demo-escrow-vulnerable --suite core --count 0 --out ../v` | Exit `1`, 8 invariant violations, 0 setup errors |
| 7 | Corrected control | `./tokenscope run --target demo-escrow-corrected --suite core --count 0 --out ../c` | Exit `0`, 0 violations, 0 setup errors |
| 8 | Report reading | `./tokenscope report <id> --out ../v --format markdown` | The violated invariant IDs and scenarios are readable and match step 6 |

Reports currently give the tool version as `0.1.0`, which comes from the Framework crate, not the
product version. Record it rather than treating it as a different build.

Run steps 5 to 7 with the same `TOKENSCOPE_PROGRAM_DIR` and no other TokenScope variable.

## Receipt

Record: verifier name and role; independence statement; date; OS version and hardware; how the
files were obtained; every digest checked; each command's exit code; deviations; and a result of
**passed**, **failed** or **incomplete** per platform.

The receipt must be attributable: sign it (`ssh-keygen -Y sign -n file -f <key> receipt.md`, with
the public key known to the maintainer beforehand) or post it from the verifier's own GitHub
account. An unsigned, unattributed note is not a receipt.
