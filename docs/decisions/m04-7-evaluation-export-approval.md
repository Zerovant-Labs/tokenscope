# M04-7 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner authorized evaluation-only redistribution of the
final Web revision if its licensing, source scope, credential exclusion, bundle identity and
required checks are satisfactory. This record follows the
[component update policy](../component-updates.md#public-export-approval-is-separate).
**It authorizes no GitHub Release and no durable anonymous distribution.**

## Scope

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Web | `bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777` | `d406fa49f6fa814fb7a768fc2c453e1d15c042da` |
| Framework and Scan | unchanged from [M04-6](m04-6-evaluation-export-approval.md) | same |

No newer or broader revision is approved, and no visibility change follows.

## Review against `d406fa4`

| Condition | Finding |
| --- | --- |
| Licensing | No license, notice, manifest or lockfile changed. No dependency or asset added. Every commit in the range is the owner's. |
| Source scope | `web.html`, its browser tests and three documents. The repository was public at review time. No symlink, submodule or binary. |
| Credential exclusion | A pattern scan of the added lines found no key, token, credential or email address. The one local-path match is a secret-search command quoted in `docs/deployment.md`. No credential-like file name. |
| Bundle identity | Rebuilt from source: SHA-256 `4591a81c5f01190ece41d5b2bd46e11e12bfc6d5d6d714c888f4cbe16f55524d`, 159,827 bytes. |
| Page changes | Documentation links move to the pinned Framework, Scan and product revisions. No new external origin. |

No redistribution blocker was found.

## Verification

The `public-evaluation` job assembles the archive anonymously, verifies its checksums and builds
it with no network or credentials. Receipts are recorded on the approval pull request.
