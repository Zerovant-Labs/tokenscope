# Assessment results: `tokenscope assess`

`tokenscope assess` shows the results of the Scan component for saved **synthetic** files. It runs no scan, opens no connection and
writes nothing. Every command takes `--format text` (default) or `--format json` (the versioned document from Scan). Unknown and
unassessed results stay unknown; none is shown as zero or as passing.

Runnable inputs are in [`examples/assess/`](../../examples/assess/).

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
