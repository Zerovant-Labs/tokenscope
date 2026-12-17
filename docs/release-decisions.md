# Release decision sheet: 0.2.0

Planning revision TS-R2-7CB93BB6-P01. Candidate `5a3b421a046dde861898eac5365467e1f5073d92`.
**Nothing here is decided until the owner records it.** Evidence: [release handoff](release-candidate.md).

| # | Decision | Options | Recommendation | Blocks release |
| --- | --- | --- | --- | --- |
| 1 | Accept the R04 receipt for `5a3b421` | **Decided: accepted** | — | Done |
| 2 | Name the independent verifier for R19 and V11, and their public key or GitHub account | A person other than the builder | Choose one with access to both platforms | Yes |
| 3 | Dependency exceptions for this release | Accept both with an expiry; wait for upstream | Accept until 2027-03-15, recorded as residual risk | Yes |
| 4 | Residual risks, including 1 held position for `INV-AUTH-001` | Accept; require more scenarios in a new scope record | Accept for this scope and say so in the notes | Yes |
| 5 | RG-1 record, after 1 to 4 and verification | Approved; returned; rejected | Decide after verification | Yes |
| 6 | Signing and attestation | Unsigned and labelled; GitHub attestation, which writes a permanent public log entry | Unsigned for `0.2.0` | Yes |
| 7 | Private vulnerability reporting (R06) and disclosure policy (O07) | Enable and name who is notified; defer | Enable before any release | Yes |
| 8 | Distribution (C02, C03, C07) | Where archives are published; retention; component visibility | GitHub Release; keep components public | Yes |
| 9 | Version tag and publication | New tag for `0.2.0`; never move `v0.1.0` | Only after 5 | Yes |
| 10 | Repository rules (C08), secret scanning, push protection | Apply; defer | Apply | No |
| 11 | Service terms (O23), which also unblock later commercial and Web work | Obtain review; defer | Defer until after the release | No |
