# Assessment results: `tokenscope assess`

`tokenscope assess` shows the results of the Scan component for saved **synthetic** files. It runs no scan, opens no connection and
writes nothing. Every command takes `--format text` (default) or `--format json` (the versioned document from Scan). Unknown and
unassessed results stay unknown; none is shown as zero or as passing.

Runnable inputs are in [`examples/assess/`](../../examples/assess/). Variants copied from Scan's `fixtures/examples` (revision `046d9b9`),
each directory with a `manifest.json` of the expected results that the tests check:

- `signed/`: authenticated, tampered (`payload_digest_mismatch`), revoked key, unknown key and unsigned reports, with the signers file.
- `monitor/`: four subscriptions (current, stale, never observed, changed metadata) and a retest ledger with approved, pending and declined requests.
- `compare/`: finding disappears, finding appears, program digest differs and nothing changed.

| Command | Answers | Example |
| --- | --- | --- |
| `pilot` | Does a saved scan match the scope's pinned bytecode digest, and what was found? | `tokenscope assess pilot --scope examples/assess/pilot-scope.json --scan examples/assess/pilot-scan.json` |
| `history` | How has a program's upgrade authority, configuration and bytecode changed? `--assessed-slot` says whether the assessment is current or stale. | `tokenscope assess history examples/assess/history.json --assessed-slot 100` |
| `compare` | What changed between an earlier and a later pilot report? Movement is not read as improvement. | `tokenscope assess compare examples/assess/pilot-report-earlier.json examples/assess/pilot-report-later.json` |
| `verify` | Is a signed report authentic? Exit code 1 unless authenticated. `--at` fixes the time keys are judged at. | `tokenscope assess verify examples/assess/signed-pilot-report.json --signers examples/assess/signers.json` |
| `compat` | Wallet, custody, issuer-policy and extension compatibility, and account resolution, of a synthetic scope. | `tokenscope assess compat examples/assess/compat-scope.json` |
| `freshness` | How stale are a monitor's observations, and what about them is authenticated? `--latest-slot` gives the lag. | `tokenscope assess freshness examples/assess/monitor-state.json --latest-slot 999999999` |
| `delivery` | What a monitor sender has delivered: acknowledged count, resends after a kill, replays not counted twice, and where each fact came from. | `tokenscope assess delivery examples/assess/delivery-state.json` |
| `retests` | Retests a person approved from monitoring. Nothing is ever run. | `tokenscope assess retests examples/assess/retest-ledger.json` |

Exit codes: 0 success, 1 `verify` not authenticated, 2 unreadable or invalid input.

Trust notes: monitor state is a local, unsigned file; delivery HMAC authenticates the sender, not the observation; "current" means no
tracked change was seen, not that behavior is unchanged.

## Framework capabilities: `tokenscope capabilities`

The same rule applies: the Framework's views are printed as the Framework returns them (`tokenscope_model::surface`), as text or
`--format json` with a `schema` and `schema_version`. Unknown, unavailable and incomparable results stay as they are.

| Command | Shows | Example |
| --- | --- | --- |
| `capabilities graph FILE [--step N]` | Calls between programs by depth, with signer and writable evidence, and which calls have no established caller. FILE is a saved graph, or the JSON that `tokenscope sbf-run --spec SPEC` prints (then `--step` picks the step; signer and writable evidence is not recorded in that output and shows as not observed). | `tokenscope capabilities graph examples/assess/sbf-run-share-ledger.json --step 1` |
| `capabilities economic --model M [observations]` | Economic assurance of a **synthetic** model (`reserve-ledger`, `share-vault`): `held`, `violated` or `unavailable` per check. A check with no observation is unavailable, never held. Exit 1 if any check is violated. | `tokenscope capabilities economic --model reserve-ledger --fee-bps 100 --assets 90 --liabilities 100` |
| `capabilities runtimes FILE` | One case recorded on two runtimes. A different version or lock is `incomparable` and no parity is stated; both outcomes are still shown. | `tokenscope capabilities runtimes examples/assess/runtime-comparison.json` |

### Campaign analysis and stateful chains

| Command | Shows | Example |
| --- | --- | --- |
| `capabilities coverage CAMPAIGN` | Observed program locations a saved campaign reached, per binary and per step. Never a percentage (no denominator is established). A campaign that did not record coverage is `unavailable`, not zero. | `tokenscope capabilities coverage out/cp_*/campaign.json` |
| `capabilities differential LEFT RIGHT` | Reproducible comparison of two saved campaigns, case by case: same, outcome differs, findings differ, only on one side. Executes nothing; the same two files give the same bytes. | `tokenscope capabilities differential vuln/cp_*/campaign.json fixed/cp_*/campaign.json` |
| `capabilities session FILE` | A saved session chain (`tokenscope.session-chain`): links run in one persistent harness, with the state digests before and after each link that prove whether account state was carried. The id is recomputed and an edited document is refused. | `tokenscope capabilities session examples/assess/session-chain.json` |
| `capabilities workers FILE` | A saved isolated-worker run (`tokenscope.worker-run`): which scenarios completed, were interrupted or never started, the limits asked for, and whether each limit was enforced, unsupported or failed on this platform. Counts that do not match the slots are refused. | `tokenscope capabilities workers examples/assess/worker-run.json` |
| `capabilities chain FILE` | A saved stateful chain. The document's id is recomputed and an edited document is refused. | `tokenscope capabilities chain examples/assess/stateful-chain.json` |
| `chain --step TARGET:SCENARIO ...` | **Runs** an ordered chain over one or more targets locally. Each link starts from the depositor balance the previous link ended with; every link uses a fresh harness and only that balance is carried, which the record states. Exit 1 if it stopped early. `--out FILE` writes the document to a new file. | `tokenscope chain --step demo-escrow-vulnerable:control-no-fee --step demo-escrow-corrected:fee-2pct-deposit` |

`tokenscope tui --assess examples/assess` shows these as the Graph, Chain and Runtimes pages beside the Scan pages. The economic model is a
control on synthetic accounts: it is not a result for any customer program.

### Isolated workers and observed coverage (`tokenscope run`)

| Flag | Effect |
| --- | --- |
| `--workers N` | Each scenario runs in its own local worker process (this binary's hidden `scenario-worker` command), up to N at once (1-16). When every scenario completes the campaign is **byte-identical** to the in-process one (same id). Built-in targets only; refused with `--spec`, `--config` or `--coverage-limit`. With `--declaration` the same identity check as an in-process declared run happens before any worker starts, the requirements go to each worker, and the campaign is the same one an in-process declared run gives. |
| `--scenario-timeout SECONDS` | Wall-clock deadline for one scenario in one attempt (default 60). A scenario over it is killed with its process group and reported as `timed_out`. |
| `--attempts N` | Attempts per scenario after a recoverable failure (1-3, default 2). |
| `--journal DIR` | Each finished scenario is saved here as it completes, and ones already here are reused, so an interrupted run resumes. Use one directory per campaign configuration. |
| Ctrl-C | Cancels: running workers are stopped, finished evidence stays in the journal. |
| `--worker-memory-mb MIB`, `--worker-cpu-seconds N`, `--worker-max-procs N` | With `--workers`: per-worker limits applied through the shell's `ulimit` (address space, CPU time, process count). The worker record states for each whether it was **enforced**, **unsupported** or **failed** on this platform; a limit is never assumed. The process-count limit counts all of the user's processes, so a low value can block unrelated ones. |
| `--worker-require memory,cpu,processes` | With `--workers`: which limits are **mandatory**. A mandatory limit with no value, or one the platform cannot enforce (enforced, or enforced by watchdog), refuses the run before any worker starts and the worker record says why. A limit that is not mandatory is reported as enforced, enforced by watchdog (macOS memory: the worker's resident size is polled every 50 ms and its process group is killed over the limit; a short spike can be missed), unsupported or failed. Linux uses `ulimit`; cgroup v2 is not implemented. |
| `--worker-allow-approximate memory` | With `--workers`: lets a mandatory limit be met approximately. Without it a mandatory limit that only an approximation can satisfy (memory on macOS, where the watchdog is the only mechanism) refuses the run before any worker starts; it is never downgraded silently. Only a limit that is also in `--worker-require` can be approximated. The worker record says which status satisfied each mandatory limit. |
| `--coverage-limit N` | Records the unique program locations executed (up to N per run) in this process, for built-in escrow targets, so `capabilities coverage` shows a real number. |

If any scenario does not complete, no campaign is written for that target; the worker record (`worker-run-TARGET.json`, schema `tokenscope.worker-run`) lists each scenario as completed, interrupted (exited, signaled, timed out, cancelled, result too large, start failed or bad result) or not started, the exit code is 3, and the message says how to resume. Memory limits are **not enforced** by the workers and the record says so.

## Read-only HTTP views

`tokenscope serve` also answers `POST /api/assess/{pilot,history,compare,verify,compat,retests,freshness,delivery,subscriptions,status}` and `POST /api/capabilities/{graph,chain,session,workers,runtimes,coverage,differential}` with the same versioned JSON (or text with `?format=text`) as the commands, for a saved document sent in the body. They read no file on the server and execute nothing. See the [HTTP interface](../reference/interfaces.md#http-interface).

## The TUI pages

`tokenscope tui --assess DIR` adds a page for each of these files it finds in `DIR`: `stateful-chain.json` (Chain), `session-chain.json` (Session), `worker-run.json` (Workers), `campaign.json` (Coverage) and, with `campaign-other.json`, Differential.

## Monitoring and signing: `tokenscope monitor`

Scan's local monitoring operations and synthetic report signing. Nothing reaches a network unless it is told where, and keys are synthetic development keys only.

| Command | What it does |
| --- | --- |
| `monitor send --state S --delivery-state D --consumer C --url URL --secret-file F` | Delivers the saved events to a receiver, resuming from the consumer's cursor. Plain `http` goes only to loopback. A remote receiver must be `https` and needs `--allow-non-loopback` (alias `--allow-remote`); certificate and host name are always validated (platform roots plus an optional `--ca-file`), and remote `http` is refused even with the flag. A failed handshake stops the run as a `tls` failure and is not retried. The secret is read from the file and never printed. |
| `monitor subscribe --state S --report R --cluster C --rpc-url URL [--account ADDR]...` | Subscribes to a program from a saved synthetic scan report, reading its accounts from the endpoint given. No default endpoint exists. |
| `monitor poll --state S SUBSCRIPTION --cluster C --rpc-url URL` | Polls one subscription once and records any change as an event. |
| `monitor subscriptions`, `monitor unsubscribe`, `monitor prune`, `monitor status [--ledger L]` | Subscription management and delivery status. A missing state file is refused, never created. |
| `monitor keygen --seed-file F --key-id synthetic-NAME` | Creates an owner-only synthetic seed file (never overwritten, never printed) and the entry for a signers file. |
| `monitor sign REPORT --key-id synthetic-NAME --seed-file F` | Signs a saved report. Refuses a key id that does not start with `synthetic-` and a seed that is not marked `SYNTHETIC`. Check the result with `assess verify`. |

`tui --assess DIR` adds Subscriptions and Delivery status pages for a `monitor-state.json`. The HTTP views stay read-only: only the read views (`subscriptions`, `status`) are served; sending, polling, signing and key creation are command line only.

## Live worker progress: `tokenscope tui --workers N`

`tokenscope tui --workers N [--scenario-timeout S] [--attempts N] [--worker-memory-mb M] [--worker-cpu-seconds S] [--worker-require LIMITS] [--worker-allow-approximate LIMITS]` runs the campaign with every scenario in its own worker process. The Analysis screen (key `0`) updates while it runs: workers active and queued, scenarios completed and failed with the cause the parent established (timeout, signal, exit status), cancellation (`c`), the status of each requested limit, and live findings (scenarios that violated an invariant so far). A failed scenario does not stop the others. If any scenario fails, or a mandatory limit refuses the run, the campaign is **incomplete**: nothing is exportable and the screen says why. When every scenario completes, the campaign is the one an in-process run gives (same id). Per-process resource usage and coverage progress are not collected in worker mode; coverage needs the in-process observing engine (`run --coverage-limit`).
