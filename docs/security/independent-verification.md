# Independent verification checklist (R19, V11)

The reusable procedure for later candidates is [clean-machine qualification](clean-machine-qualification.md); this page is the record for `5a3b421`.

Planning revision TS-R2-7CB93BB6-P01. **For `5a3b421` only, the owner
[excepted](../release-approval-0.2.0.md#exception-independent-verification-r19-v11) this requirement;
it applies to every later release.** Run it once per platform, Linux x86-64 and macOS arm64, on
candidate `5a3b421`. Candidate `b3df807` is superseded, so do not request qualification of it.

## Before starting

The maintainer gives the verifier the files named here.

| Item | Value |
| --- | --- |
| Candidate revision | `5a3b421a046dde861898eac5365467e1f5073d92` |
| Package version | `0.2.0` |
| Linux x86-64 archive SHA-256 | `6a69d7bd314c386ad92429dd35feb7271fba2641de0489fdbf80cd25fa25e03e` |
| macOS arm64 archive SHA-256 | `d84a6c2c04f8e209d6b3fd22b518c93801eee1270bcb6f93547693a1b2340b54` |
| Provenance and SBOM SHA-256 | in the sidecar files and the packet's `SHA256SUMS` |
| `Cargo.lock` SHA-256 | `7866949f938452b85175ba221aa5cf1392bd73d63efd87c95886bacaa08661eb` |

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

For step 8, the report must name `INV-ACCT-001` and `INV-SOLV-001`.

Before step 9, copy the packet's `rg1/declaration-*.json` files into an `rg1` directory next to the
extracted `tokenscope` directory.

| # | Check | Command | Expected |
| --- | --- | --- | --- |
| 9 | Required properties, `n` = 1, 2, 3 | `./tokenscope run --target demo-escrow-corrected --suite core --count 0 --declaration ../rg1/declaration-<n>step.json --out ../rg<n>`, then `./tokenscope report <id> --out ../rg<n> --format junit --junit-policy require-complete-evidence --declaration ../rg1/declaration-<n>step.json` | `declared_scope` is `satisfied`. The report exits `1` with `campaign_disposition` `not_accepted`; only the two [expected negative controls](rg1-regression-cases.md#how-the-corrected-control-is-judged) did not pass |

The declarations are valid from 2026-12-17 UTC until 2027-03-15.

## Receipt

Record: verifier name and role; independence statement; date; OS version and hardware; how the
files were obtained; every digest checked; each command's exit code; deviations; and a result of
**passed**, **failed** or **incomplete** per platform.

The receipt must be attributable: sign it (`ssh-keygen -Y sign -n file -f <key> receipt.md`, with
the public key known to the maintainer beforehand) or post it from the verifier's own GitHub
account. An unsigned, unattributed note is not a receipt.
