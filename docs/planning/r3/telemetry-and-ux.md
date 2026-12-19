# Live operations from G01

Framework and Scan emit bounded semantic updates. Master authenticates requests, owns job state and persists results. CLI and TUI use the same operation service in-process or over loopback. Web subscribes to the real local provider. Blockchain monitoring has its own change ledger. An imported result is always static.

## OPS-1

Keep HTTP v1 endpoints intact. Bind by default to loopback on an allocated port. Require explicit local execution enablement, allowlisted Host and exact origin, workspace-bound short-lived session and authorization per job. Use authenticated fetch streaming with an in-memory bearer supplied through local session bootstrap, never a query, storage, log or embedded page credential. Expire idle sessions after 15 minutes, revoke on shutdown, clear state on workspace change. Deny cross-origin execution and do not expose on the public static site.

| Method and path | Successful response |
|---|---|
| GET /api/v2/capabilities | 200 supported versions, profiles, controls and limits |
| POST /api/v2/jobs | 202 OperationSnapshot for validated OperationRequest and project-scoped idempotency key |
| GET /api/v2/jobs | 200 scoped active and recent list, cursor pagination up to 50 |
| GET /api/v2/jobs/{id} | 200 authoritative snapshot |
| GET /api/v2/jobs/{id}/events | 200 text/event-stream, Last-Event-ID cursor |
| POST /api/v2/jobs/{id}/cancel | 202 cancel request or 200 current terminal state |
| POST /api/v2/jobs/{id}/checkpoint | 202 supported campaign checkpoint |
| POST /api/v2/jobs/{id}/resume | 202 next attempt from compatible checkpoint |
| GET /api/v2/jobs/{id}/result | 200 scoped durable result reference after commit |

OperationRequest carries schema_version, project_id, target_id, kind, input digest and scoped local reference, versioned profile, backend and budget. No untrusted filesystem path. Reject over 1 MiB. Idempotent replay must match request digest. Safe errors contain code, safe message, retryable bool and request_id. Use 400 invalid, 401 expired, 403 prohibited, 404 absent or foreign, 409 conflict or incompatible checkpoint, 413 size, 422 unsupported input, 429 quota and 503 unavailable. No raw stack or payload.

## Producer, event and snapshot

PROGRESS-1 supplies stage, kind, counters, gauges, optional known work and sanitized status. OPS-1 enriches once, independently of engine control flow.

| Field | Wire representation |
|---|---|
| schema, schema_version | tokenscope.operation.v1, u16 1 |
| job_id, parent_id | UUID strings, parent nullable |
| project_id, target_id | scoped opaque IDs |
| kind, attempt | enum below, u32 starting at 1 |
| source, runtime | component/version/revision, optional runtime digest |
| sequence, elapsed_ms | decimal u64, strictly increasing per job across attempts, monotonic accumulated active duration |
| emitted_at | UTC RFC3339 with milliseconds, display only |
| event_type, state, stage | state, metrics, evidence, heartbeat or resync. State and stage are enumerated |
| message, error | allowlisted text up to 512 bytes, nullable classified diagnostic |
| metrics | array of name, counter or gauge, unit, decimal value, optional total, measured/sampled/unavailable/truncated flag |
| evidence | up to 16 scoped digest references |

Snapshot contains the latest full envelope, durable high-water sequence, supported controls, checkpoint reference, most recent heartbeat, terminal result reference and partial flag. Stream events use SSE id equal to sequence with typed JSON deltas. Negotiate major 1 or reject. Obtain snapshot, subscribe after its sequence and discard duplicates. For a gap, out-of-order event beyond the cursor, ring overflow or expired cursor, replace state from an authoritative snapshot before resubscribing. Retry at 1, 2, 4, 8 and at most 15 seconds, stop on authentication failure or terminal result. Distinguish reconnecting, stale and disconnected from execution state.

Queued → preparing → running → completed. Any active stage can fail or interrupt. Cancellation moves through cancel-requested and stopping to cancelled after worker acknowledgment or recorded termination. Supported campaigns allow running → paused → resuming → running and interrupted → resuming. Resume increments attempt, preserves stable completed IDs and checks identity. Terminal completed, failed and cancelled cannot regress. Restart reconciles journal and evidence before declaring interrupted. Persist result, fsync and publish terminal snapshot before completed. Reject incompatible cursor or control state without altering the job.

Coalesce producer updates to 4 Hz per job. Heartbeats every 5 seconds, stale at 15 seconds. Bound events to 16 KiB, replay to 512 events/job and subscriber queues to 64. Drop intermediate samples and force resync on saturation. Persist checkpoints and terminal evidence independently. Default 4 active and 16 queued jobs per workspace subject to stricter resource policy. Five-second rolling rates use actual monotonic intervals. Counters accumulate, gauges replace. Show percentage only for known meaningful totals. Open-ended campaigns show elapsed and budget, never invented ETA. No raw cases, account bytes, secret identifiers, unrestricted logs or sensitive findings. Sanitize opt-in diagnostics locally. Keep volatile samples in memory, private result history under the retention policy.

## Operations and companion acceptance

| Kind | Producers | Required status and controls | Consumers |
|---|---|---|---|
| setup/discovery | S01–03, F02 | stage, fetch count, missing dependencies, readiness, eligibility, cancel | M03/W01, B2/C2, B3/C3 |
| assessment | S04, F08–13 | selected property, applicable/completed/skipped/failed, findings, elapsed, cancel | B3/C3 |
| campaign | F14–18 | campaign, target/runtime, safe seed digest, case and transaction rates, active/finished workers, observed coverage definition, corpus, findings/dedup, errors, budget, checkpoint, pause/resume/cancel | B4/C4 |
| differential | F06–07 | scenario, comparable and missing counts, divergences, reference replay, backend limits, cancel | B2/C2 |
| replay/minimize | F17 | attempts, accepted reductions, size, reproduction state and final link, cancel | B4/C4 |
| compatibility | F19–23, S05 | extension, combinations, expected rejection, unsupported and disposition, cancel | B5/C5 |
| pack | Tnn, S06 | profile, target, properties, scenario counts, limitations and evidence, cancel | B6/C6 |
| analysis | S07–10, F26, M04 | tool/version, analyzed inputs, signals, errors, proof/build and reviewed suggestions, cancel | B7/C7 |
| upgrade | F27, S11 | identity pair, comparable, fixed, new, changed, stale and resource deltas, cancel | B8/C8 |
| monitor | S11–12, M05 | target, observation time/slot, next poll, changes, pending/retry, stale and alarms, stop watch or approve retest | B8/C8, W02 |
| export | F03, F25, M02 | collect, validate, format, persist, scoped access or error, cancel before commit | All applicable gates |

CLI adds jobs list, show, cancel, checkpoint and resume plus structured progress. Interactive output goes to stderr, optional newline-delimited JSON progress stays separate from stable stdout. Quiet mode suppresses progress. Preserve legacy command semantics. New exits are 0 applicable clean, 1 confirmed violation, 2 invalid config, 3 setup/operational failure, 4 unsupported, 5 no comparable evidence, 6 cancelled/interrupted. For incomplete execution return the responsible failure code and retain any observed finding.

TUI shows active/recent jobs, elapsed time, metrics, workers, status, controls and final evidence. Support Tab, arrows, Enter, Escape, cancel confirmation, keyboard-only navigation and resize. Refresh on coalesced state. Web shows concurrent list, filter and detail, empty/loading/error states, live versus imported badge, accessible indeterminate progress, focus restoration, polite stage announcements and evidence navigation. Keep web.html within 192 KiB and validate same-origin CSP, 320 px viewport, reduced motion, keyboard, Chromium, Firefox and WebKit. Use one registry-driven view. No browser credentials in static exports.

G01 requires two real jobs, setup failure, cancellation, late subscription, slow and disconnected clients, overflow, stale recovery, crash and durable terminal behavior. G04 adds actual checkpoint recovery. At every D gate check agreement with CLI, TUI, Web and saved assessment, redaction and no semantic change with telemetry on/off. Require bounded queue memory, identical deterministic result digest, no missing terminal result and measured throughput impact. Investigate median slowdown over 5% on three matched runs before acceptance.
