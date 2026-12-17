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

Report privately with
[**Report a vulnerability**](https://github.com/Zerovant-Labs/tokenscope/security/advisories/new).
GitHub private vulnerability reporting was enabled on 2026-12-17. The response owner is **Ayush
Verma**, who confirmed the same day that its notifications reach them.

Do not put technical details about an undisclosed vulnerability in a public issue, pull request or
commit. If the private form is unavailable, open an issue titled **Security contact request** with
no technical details and ask for a private channel.

Include the version (`tokenscope --version`), the command and a minimal input file.

## Dependency advisories

The shipped build has two unresolved advisories, `RUSTSEC-2026-0620` (`curve25519-dalek`) and
`RUSTSEC-2026-0387` (`crypto-bigint`), and four unmaintained transitive crates. CI applies the two
exceptions only under stated conditions and stops applying them on 2027-03-15. They were accepted
for `0.2.0` only. [Dependency review](docs/dependency-review.md#unresolved-advisory-register)

## Handling findings from TokenScope itself

A TokenScope finding is an *invariant violation on observed state*. It is not proof of
exploitability. If you use TokenScope to find a bug in someone else's program, follow that
project's disclosure process.

## Supported versions

[`v0.2.0`](https://github.com/Zerovant-Labs/tokenscope/releases/tag/v0.2.0) is an early evaluation prerelease, not a supported release. Fixes go to the latest commit of
the default branch. The
[product support and update policy](docs/component-updates.md#product-support-and-update-policy)
applies from the first full release.

## Disclosure policy

| Step | Rule |
| --- | --- |
| Receive | Reports arrive privately. No technical detail becomes public before a fix or an agreed date. |
| Owner | Ayush Verma. There is no backup responder. |
| Acknowledge | The owner confirms receipt to the reporter. No response time is promised. |
| Assess | The owner reproduces the report, decides severity and records the affected versions. |
| Fix | Supported versions are corrected under the support policy. |
| Disclose | Timing is agreed with the reporter. An advisory then names the affected versions and the fix. |
| Credit | The reporter is credited if they wish. |
