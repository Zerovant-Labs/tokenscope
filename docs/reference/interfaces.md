# Interface reference

The interfaces the TokenScope product provides, written for master-14 / D04 under
planning revision TS-R2-7CB93BB6-P01 and updated at product `c65c550`. The command list
and exit codes come from `tokenscope --help` and the source. It lists only what
exists. Anything planned appears in [Not available](#not-available) and nowhere
else.

## Command line

`tokenscope <command>`. Run `tokenscope <command> --help` for the flags.

| Command | Purpose | Effects and trust notes |
| --- | --- | --- |
| `doctor` | Verify the environment: the demo programs, the bundled Token-2022 program and a real execution. | Reads the program directory. Runs a local execution. |
| `inspect` | Show a target's configuration, accounts, instructions and invariants. | Read-only. |
| `run` | Run a campaign: the built-in suite plus seeded scenarios. | Executes locally. Writes artifacts to the output directory. `--declaration` records required-property evidence for one built-in escrow and refuses a known program or lock mismatch before running. `--workers` runs each scenario in its own local worker process with a deadline, cancellation and a resume journal; `--worker-memory-mb`, `--worker-cpu-seconds` and `--worker-max-procs` set per-worker limits and the worker record says which were enforced; `--coverage-limit` records observed program locations ([guide](../guides/assess.md#isolated-workers-and-observed-coverage-tokenscope-run)). |
| `replay` | Re-run one scenario file. | Executes locally. `--against` compares a saved campaign. |
| `minimize` | Minimize a finding's scenario while its invariant stays violated. | Executes locally. Writes the result. |
| `report` | Print a stored campaign's report. | Reads one saved campaign. Renders only. `--junit-policy` and `--declaration` add the [strict and declaration results](../../FORMAT.md#junit-evidence-policy). |
| `scenarios` | List the predefined control scenarios and their identities. | Read-only. Runs and loads nothing. |
| `declaration` | Validate a PROFILE-1 declaration and print what it requires. | Read-only. |
| `view` | Show a saved campaign, trace, report, redacted report or batch result. | Read-only. |
| `tui` | Open the terminal UI: a live campaign, or with `--import`, `--compare`, `--spec` or `--assess` a read-only view. | Live mode executes locally and writes only on the export key. The other modes execute and write nothing. `--assess DIR` shows the saved `assess` results as pages. [Guide](../guides/tui.md) |
| `corpus` | Manage the regression corpus: list, add, replay. | `add` writes a case. `replay` executes locally. |
| `sbf-run` | Run a target-agnostic SBF batch spec. | Executes the spec's program locally. |
| `sbf-session` | Run a persistent newline-delimited JSON-RPC worker over standard input and output. | Executes locally. No network listener. |
| `scan` | Scan a deployed program by ID or explorer link. | Read-only RPC to the configured endpoints. Runs the program in the local SVM. |
| `serve` | Run the HTTP API and the embedded scanner page. | Opens a listener. See the HTTP interface. |
| `assess` | Pilot, program-history, report-comparison, signed-report authenticity, compatibility, monitor-freshness, delivery-state and retest-ledger results from saved synthetic files. [Guide](../guides/assess.md) | Reads the named files only (8 MiB each). Runs no scan and opens no connection. `verify` exits 1 unless the signature is authenticated. `--format json` prints the versioned document. |
| `chain` | Run an ordered chain of built-in scenarios over one or more targets; each link starts from the previous link's final depositor balance. | Executes locally. `--out` writes one new file. Exit 1 if the chain stopped early. |
| `capabilities` | Invocation graph, economic checks on a synthetic model, two-runtime comparison, campaign coverage, differential comparison and stateful chains, as the Framework's versioned views. [Guide](../guides/assess.md#framework-capabilities-tokenscope-capabilities) | Reads the named file only, or takes flags. Executes nothing. `economic` exits 1 if a check is violated. |
| `jobs` | Run, follow and control local jobs. [Guide](../r3/m03.md). | `jobs serve` opens a loopback listener and writes its workspace; `jobs start` executes programs. |
| `runtime` | Show and compare saved EXEC-1 execution records, in text, JSON or a terminal view. [Guide](../r3/b2.md) | Reads the named files only. Executes nothing. `compare` exits 5 if the records cannot be compared; an unsupported record exits 4. |
| `completion` | Print a shell completion script. | Prints only. |

`tokenscope --version` prints the version. `serve` takes one option, `--bind`,
which defaults to `127.0.0.1:8080`.

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | Invariant violations found. |
| `2` | Invalid usage or input. |
| `3` | Setup or environment error. |
| `4` | Expected behavior did not reproduce. |

Per-command detail is in [FORMAT.md](../../FORMAT.md#campaign-and-corpus-exit-codes).

## Environment variables

| Variable | Read by | Effect | Secret |
| --- | --- | --- | --- |
| `TOKENSCOPE_OUT` | Commands that write artifacts | Default output directory when `--out` is absent. Falls back to `tokenscope-out`. | No |
| `TOKENSCOPE_PROGRAM_DIR` | Execution commands and `doctor` | Directory of the demo program ELFs. Falls back to a `target/sbf-programs` directory found from the working directory upward. | No |
| `TOKENSCOPE_RPC_MAINNET`, `TOKENSCOPE_RPC_DEVNET`, `TOKENSCOPE_RPC_TESTNET` | `scan`, `serve` | RPC endpoint per cluster. Default to the public Solana endpoints. | **Yes**, when the URL carries a key |
| `TOKENSCOPE_JOBS_URL` | `jobs` | Address of the local job server. | No |
| `TOKENSCOPE_JOBS_TOKEN` | `jobs` | Access token that `jobs serve` printed. | **Yes** |
| `TOKENSCOPE_SERVE_TOKEN` | `serve` | Bearer token for `/api/*`. | **Yes** |
| `TOKENSCOPE_SERVE_ALLOW_ORIGINS` | `serve` | Browser origin allowlist. | No |
| `TOKENSCOPE_SERVE_RATE_LIMIT` | `serve` | Requests per minute per peer for `/api/*`. | No |
| `TOKENSCOPE_SERVE_MODE` | `serve` | `local` or `public`. | No |
| `TOKENSCOPE_SERVE_EXECUTION` | `serve` | `on` or `off` for `POST /api/sbf-run`. | No |
| `RUST_LOG` | Every command | When unset, TokenScope installs a logger that discards runtime log output. When set, it installs none and the runtime's own logging applies. | No |
| `TOKENSCOPE_TUI_FAULT` | `tui`, in a build with the test-only `fault-injection` feature | Injects a failure to test terminal restoration. Absent from normal builds. | No |

Pass secrets through the environment, never as arguments. See
[secret management](../operations/secret-management.md).

## HTTP interface

`tokenscope serve` provides HTTP contract v1 with unversioned routes. The
[HTTP contract](../http-contract.md) is the reference for every route, status
code and header.

| Route | Purpose |
| --- | --- |
| `GET /`, `GET /index.html` | The embedded scanner page. |
| `GET /health` | Liveness only. |
| `GET /api/scan`, `GET /api/scan.txt`, `POST /api/scan` | A scan report as JSON or plain text. |
| `POST /api/sbf-run` | Execute a batch spec against bytecode fetched by program ID. The execution route. |
| `POST /api/assess/{pilot,history,compare,verify,compat,retests,freshness,delivery,subscriptions,status}` | Read-only views of saved assessment documents sent in the body (see below). |
| `POST /api/capabilities/{graph,chain,session,workers,runtimes,coverage,differential}` | Read-only views of saved capability documents sent in the body (see below). |
| `GET /api/ready`, `GET /api/metrics` | Readiness and counters. Only when an access token is set. |
| `OPTIONS` | `204` for any path. |

The `assess` and `capabilities` routes are additions to contract v1: new routes,
no change to an existing route, status code or header. They take the saved
document as the JSON body, and answer with the JSON that the
[`tokenscope assess`](../guides/assess.md) and `tokenscope capabilities`
commands print, or plain text with `?format=text`. `pilot` takes
`{"scope", "scan"}`, `history` takes `{"history", "assessed_slot"?}`, `compare`
takes `{"earlier", "later"}`, `verify` takes `{"document", "signers", "at"?}`
(the server's clock when `at` is absent), `compat` takes `{"scope"}`, `retests`
takes the ledger itself, and `differential` takes `{"left", "right"}`
campaigns. `graph` takes `?step=N` for saved `sbf-run` output. They read no file
on the server, execute nothing and store nothing, and every one is subject to
the same access token, origin, rate and body limits as the other `/api/` routes.
A refused document is `400` with `{"error": ...}`; a wrong method is `405`.
`freshness` takes `{"state", "latest_finalized_slot"?}`, `delivery` takes the
ledger, `subscriptions` takes the monitor state, and `status` takes
`{"state", "ledger"?}`. Sending, subscribing, polling, signing and key creation
change state or use keys, so they stay command-line only
(`tokenscope monitor`).

The browser consumer's reference is the Web component's
[HTTP contract v1](https://github.com/Zerovant-Labs/tokenscope-web/blob/bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777/docs/http-contract-v1.md)
and its [synthetic fixtures](https://github.com/Zerovant-Labs/tokenscope-web/blob/bbd298ab3dc1db1d1a429bc96a13fc84d7aaf777/tests/http-v1.json),
at the revision the product pins. The product owns the provider. Web owns the
consumer.

## Data models

| Model | Reference |
| --- | --- |
| Scenarios, findings, traces, campaigns, reports and corpus cases, schema version 1 | [FORMAT.md](../../FORMAT.md). Framework owns the semantics. |
| JSON, text, Markdown, JUnit and SARIF report projections | [FORMAT.md](../../FORMAT.md) |
| Declarations, saved-evidence projections and instruction coverage | [FORMAT.md](../../FORMAT.md#required-property-declarations) |
| `ScanReport`, carried by `/api/scan` | The Scan component. The [HTTP contract](../http-contract.md) lists the fields, and [FORMAT.md](../../FORMAT.md) the check outcomes and score rule. |
| `GenericBatchSpec`, the body of `POST /api/sbf-run` | The Framework generic target guide. |

## Trust boundaries

The CLI and the TUI run locally for a trusted operator. The provider is a local
tool and assumes a trusted caller unless it is deployed under the controls in
the [service access policy](../operations/service-access.md), the
[workload isolation policy](../operations/workload-isolation.md) and the
[service boundary](../decisions/service-boundary.md). The
[threat model](../threat-model.md) states what the results mean.

## Not available

These do not exist at this revision. Do not build on them.

| Interface | State |
| --- | --- |
| Configured alerts or an uptime monitor | Not set up. `/health` is liveness only. |
| Versioned HTTP routes | Not implemented. The routes carry no version prefix. |
| Routes that read server-side files or run anything | None. The read-only `/api/assess/*` and `/api/capabilities/*` routes take saved documents in the request body and read no server file. |
| Running a generic spec in the terminal UI | Disabled. `tui --spec` only previews. |
| A compatibility disposition | No command produces one. |
| Hosted execution | Not enabled. |
| Customer persistence, accounts or per-customer authorization | None. The provider holds no customer data. |
| Request logging or an audit trail | None in the provider. |

## Handoff

Producer `tokenscope:D04` supplies this reference to `tokenscope:V17` under
HTTP-1. It adds no route and changes no behavior. Reverting the file withdraws
it.
