# Security policy

## Scope

TokenScope is a testing tool. Security-relevant reports include: memory-safety or parsing issues
in the tool, ways untrusted scenario/finding/config/corpus files could cause harm (path
traversal, unbounded resource use, code execution), and incorrect results that could lead users to
believe a vulnerable program is safe.

The deliberately faulty escrow and share-ledger fixtures are for local tests.
Their known test behavior is documented in the [local demo](docs/demo.md) and
[fixture contract](docs/roadmap.md#non-escrow-fixture-contract).

## Reporting

GitHub private vulnerability reporting is the preferred channel. **It is not enabled and nobody
is confirmed to be monitoring it.** It counts as monitored only once a named responsible person
has confirmed that its notifications reach them.

Share technical details about an undisclosed vulnerability through a private
channel.

- On GitHub, use **Report a vulnerability** when available. If the private
  reporting form is unavailable, open an issue titled **Security contact
  request** with no technical details and ask for a private channel.
  [GitHub security advisories](https://github.com/Zerovant-Labs/tokenscope/security/advisories)
- On other hosts, use the host's private message or confidential issue feature.

GitHub reported private vulnerability reporting disabled on 2026-12-09 and
again on 2026-12-15. The maintainer needs to enable it and confirm a monitored
contact before the first public release. No release is published.
[Release handoff](docs/release-candidate.md#hosted-status-and-remaining-release-gates)

Include the version (`tokenscope --version`), command, and a minimal input file
in the private report. Response times depend on maintainer availability.

## Known, accepted dependency advisory

The project audit policy records the exception for `RUSTSEC-2026-0387`
(`crypto-bigint`). The dependency review records its rationale, the separate
open Dalek finding, and the scope of each recorded audit.
[Audit policy](.cargo/audit.toml) · [Dependency review](docs/dependency-review.md#dependency-audit)

## Handling findings from TokenScope itself

A TokenScope finding is an *invariant violation on observed state*. It is not proof of
exploitability. If you use TokenScope to find a bug in someone else's program, follow that
project's disclosure process.

## Supported versions

No release exists, so only the latest commit of the default branch is supported. From the first
release, the [product support and update policy](docs/component-updates.md#product-support-and-update-policy)
applies.

## Disclosure handling (draft, not adopted)

A draft for the owner (O07). It commits to nothing until adopted.

| Step | Draft rule | Still to decide |
| --- | --- | --- |
| Receive | Reports arrive privately. No technical detail goes into a public issue, pull request or commit before a fix. | Named response owner and backup |
| Acknowledge | Confirm receipt to the reporter. | Time target, if any. None is promised now. |
| Assess | Reproduce, rate impact, record affected versions. | Who decides severity |
| Fix | Correct the supported versions under the support policy. | |
| Disclose | Agree timing with the reporter, then publish an advisory with affected versions and the fix. | Default maximum embargo |
| Credit | Credit the reporter if they wish. | |
