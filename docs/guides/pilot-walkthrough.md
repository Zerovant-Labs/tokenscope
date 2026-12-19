# Pilot walkthrough (synthetic)

A complete local run of the pilot flow: assessment intake, compatibility findings, evidence review, remediation and retest. Every input is synthetic and nothing is sent, deployed or stored outside a temporary directory. It uses three real components and simulates none of them.

```sh
python3 scripts/pilot-walkthrough.py --scan-bin PATH/tokenscope-scan-pilot --web-checkout PATH/tokenscope-web
```

`--scan-bin` is a built Scan `tokenscope-scan-pilot` (Scan PR #32, `a2e23c0` or later); `--web-checkout` is Web at or after PR #49 (`6f358be`). Both repositories are private, so you pass them in. Build the Scan binary with `cargo build --release --bin tokenscope-scan-pilot` in its checkout. Web needs only Node 22 for this run.

## What each stage shows

1. **Scan: compatibility findings.** The command writes a pilot report for three synthetic cases: a first assessment (one finding, retest `no_prior_assessment`), a changed program (no finding, `digest_changed`) and an unchanged program (`digest_unchanged`). Each must be byte-identical to the report Web stores, carry no score and no coverage percentage, and list what it could not check as *unassessed*.
2. **Web: intake, evidence review, remediation and retest.** In-process on loopback with synthetic accounts: an engagement with consent, the first report loaded as evidence, a reviewer's decision on the finding, a remediation, the second report loaded (relation `digest_changed`, the finding *no longer reported*, the four unassessed items still unassessed), a refused retest when the first report is offered as the fix evidence, and the retest decision. The reviewer's decision is the only closure; "no longer reported" is never called fixed.
3. **Lifecycle: records agree.** `scripts/engagement-lifecycle.py` is run over the records of stages 1 and 2 (`--from-walkthrough`), not invented ones. The engagement id, the evidence digests (recomputed from the reports), program digests, finding keys and the review, remediation and retest ids must carry through intake, evidence, findings, report, remediation, retest and withdrawal, with dates and reviewer independence checked too. The Scan fixtures carry no source commit, so the bundle's 40-character revision is a label derived from the program digest. [One command for the whole stack](local-demo.md) does this against the running staging stack.

A pass means the three pieces agree on synthetic data. It is not an assessment of anything.

## What it does not cover

- The staging stack (`bringup.mjs`) has no staff reviewer, so review and retest run in this walkthrough and in Web's tests, not on a running stack. The recorded [monitoring and TLS run](../operations/staging-monitoring-run.md) covers the stack itself.
- A pilot report is checked only against its schema; Scan emits no signature.
- No notification, no staff page of its own, no screen-reader pass, no legal or customer review of the wording, and no external review.
- A finding that appears in neither report is not tracked.
- Real engagement terms, consent wording and service terms need a professional review that has not happened. See the [pilot onboarding](../security/pilot-onboarding.md) draft.
