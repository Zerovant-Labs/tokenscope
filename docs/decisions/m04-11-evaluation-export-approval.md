# M04-11 · Evaluation export approval

Planning revision TS-R2-7CB93BB6-P01. The owner approved, on request:

> I approve evaluation-source export for exactly Scan revision `66b3105b3627e7ffdfc9a2a6ccdabc592d3d2a82`
> under M04-11, subject to the existing export safeguards.

It approves Scan only, for evaluation, and authorizes no release, no durable distribution and no change to
repository visibility. `v0.2.0` is not rebuilt, republished or modified.

| Component | Approved revision | Previously approved |
| --- | --- | --- |
| Framework and fixtures | unchanged from [M04-9](m04-9-evaluation-export-approval.md): `c263de2231d70c2d06ce0b5377e0b88d6203db20` | same |
| Scan | `66b3105b3627e7ffdfc9a2a6ccdabc592d3d2a82` | `67fa1ef823a8632b72737a6acc486c8cb65b13ed` |
| Web | unchanged from [M04-10](m04-10-evaluation-export-approval.md): `9f01a08fb41b25b8c12d8fb7aef749731d2f2faa` | same |

**Scoped source review of `67fa1ef..66b3105`.** Eight files: the Scan library and RPC module, a contract test,
the scanner document, a synthetic events fixture, two CI scripts and a workflow. All added or modified, none
removed. No license, manifest or lockfile change, no new dependency, no symlink or submodule. A pattern scan of
the diff for credentials, private keys, tokens and local paths found none. Every commit is the owner's. The
[adoption record](../component-updates.md#m04-11) describes the change. No redistribution blocker was found.

The `public-evaluation` job still assembles the archive anonymously, verifies its checksums and builds it with
no network or credentials. **Revert** by restoring the previous Scan revision in
[`evaluation-sources.toml`](../../integration/evaluation-sources.toml) together with the M04-11 revert.
