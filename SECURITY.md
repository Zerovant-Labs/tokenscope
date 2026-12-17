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
Verma**. **Delivery of its notifications to the response owner is not yet confirmed**, so do not
treat the channel as monitored until this notice is removed.

Do not put technical details about an undisclosed vulnerability in a public issue, pull request or
commit. If the private form is unavailable, open an issue titled **Security contact request** with
no technical details and ask for a private channel.

Include the version (`tokenscope --version`), the command and a minimal input file.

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

Until a release is published, only the latest commit of the default branch is supported. From the
first release, the
[product support and update policy](docs/component-updates.md#product-support-and-update-policy)
applies. `0.2.0` is an early evaluation prerelease.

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
