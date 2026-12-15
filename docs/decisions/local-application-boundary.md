# A01 · Local application boundary

Master owns CLI/TUI command selection, local input and output, presentation, and the HTTP provider. Framework owns artifact types, validation semantics, property meanings and versioned evidence projections. A local saved-evidence view takes validated data as input. Starting a run, contacting a provider, replaying a case and writing artifacts each require an explicit operation.

This decision covers master-01 / A01 in planning revision TS-R2-7CB93BB6-P01. The planning snapshot is `42b28230bf81c4771065a16abf1d1559c4ac8c65` and the reviewed product base is `eb41784441a3153d26139e2125a6b311bd9914af`.

## Existing entry points and effects

| Entry point | Current responsibility and effect |
| --- | --- |
| CLI [run and command definitions](../../crates/tokenscope-cli/src/lib.rs) → [dispatch](../../crates/tokenscope-cli/src/commands.rs) | Parse arguments, select the operation and return the documented output and exit status. Doctor and inspect describe the local setup and targets. Run drives the engine and produces artifacts. Replay executes a scenario even when comparing against a saved campaign. Minimize executes the shrinker and writes its result. |
| CLI report | Validate the campaign ID (cp_ plus 16 hex digits), resolve campaign.json under the selected directory, read it with the bounded document reader and decode with Campaign::from_json. Render JSON, text, Markdown, SARIF or JUnit to the caller's output. This is the existing saved-data path. |
| CLI corpus, SBF and Scan | Corpus list reads cases, add persists a case and replay runs it. SBF run and session dispatch execution requests. Scan uses the selected data source. Keep those capabilities behind their command entry points. |
| CLI tui → [driver](../../crates/tokenscope-tui/src/driver.rs) | Interactive startup loads the corpus and starts a run. Snapshot also starts a run and consumes events before calling render_to_string. Only the render step is suitable for presenting already-loaded state. The interactive driver owns terminal setup and restoration. |
| TUI [App](../../crates/tokenscope-tui/src/app.rs) → driver::execute | App applies events, tracks selection and queues commands. The driver starts another worker for Rerun, writes campaign artifacts for Export and invokes the engine for ReplayCase. Keep these actions distinct from navigation and rendering. |
| CLI serve → [provider](../../crates/tokenscope-cli/src/serve.rs) | Binds a listener and dispatches the existing [HTTP v1 routes](../http-contract.md), including scan and SBF execution. Local import adds no route. Master owns provider behavior and Web consumes its contract. |

## Reading and presenting saved evidence

For a future import, the user selects a local document and its supported artifact kind. Apply the [product format limits](../../FORMAT.md#limits) before decoding (32 MiB local document limit, nesting limit 128). Select the type-specific reader and check its schema version before projecting fields. Malformed, oversized, wrong-kind and unsupported documents produce a local diagnostic. Preserve the source bytes and identifiers. Treat paths and commands found inside a document as display data.

Campaigns contain ordered run records and may lack a trace after setup failure. Reports contain run summaries. A batch result has its own input shape. Master selects the appropriate projection and renders recorded observations as safe text. Framework defines their meaning under [ARTIFACT-1, PROPERTY-1 and VIEW-1](../planning/contracts.md). Carry exact integer quantities, signs, units and scale through presentation. Distinguish absent, redacted and unavailable fields. An absent applicability flag means unknown history. A true flag alone cannot establish complete required-property coverage.

A renderer may format the same validated projection for CLI or TUI. Parsing and projecting saved data must not construct an engine, start a worker, follow embedded paths, perform RPC, export a file or enter the TUI snapshot flow. Preserve the existing live commands, product exit codes and persisted schema v1. Any future HTTP projection requires separate provider review and a versioned sample.

## HANDOFF-1

Producer `tokenscope:A01` supplies this decision for the following consumers. The planning contract versions and current behavior are unchanged. The review artifact is this Markdown file at the implementation PR head. Its commit, digest and static verification accompany the PR. Owner acceptance is recorded separately.

| Consumer | Decision consumed and remaining dependency |
| --- | --- |
| tokenscope:M01 | Adopt the Framework projection after both tokenscope-framework:Q21 and tokenscope-framework:F01 are accepted. F01 supplies checksummed campaign, report, batch, legacy, missing-field and exact-amount examples. |
| tokenscope:TUI10 | Wait for F01 before implementing local generic campaign import. Validate and display without entering the live driver startup path. |
| tokenscope:E10 | Coordinate explicit live cancellation and incomplete status with accepted Framework E09. |
| tokenscope:TUI09 | Explain the effective mode, limits and available commands in local help. |
| tokenscope:TUI12 | Wait for TUI10 and review local configuration separately from opening saved data. |
| tokenscope:D13 | Reference this decision alongside A05 and Framework A02/A03 when collecting architectural decisions. |

This decision is consolidated with the other architectural decisions in
[evidence-contract-adoption.md](evidence-contract-adoption.md).

A01 supplies a design decision only. Runtime evidence and sample compatibility belong to their respective adoption tasks. Reverting this document withdraws the decision without changing executable behavior.
