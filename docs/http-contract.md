# TokenScope HTTP contract v1

The `tokenscope serve` command provides this interface. Version 1 identifies
the contract consumed by the [Web component](https://github.com/Zerovant-Labs/tokenscope-web).
The existing route paths carry no version prefix. JSON artifact schemas use
their own [schema versions](../FORMAT.md).

| Method and path | Request | Success response |
| --- | --- | --- |
| `GET /`, `GET /index.html` | None | `200` with identical embedded HTML and `Cache-Control: no-cache` |
| `GET /health` | None | `200` with `ok: true`, `service: "tokenscope"` and the binary's package `version` |
| `GET /api/scan` | Query `input`, optional `cluster` and `profile_only` | `200` with JSON `ScanReport` |
| `GET /api/scan.txt` | Same query as `/api/scan` | `200` with the plain-text report |
| `POST /api/scan` | JSON with required string `input` and optional `cluster`, Boolean `profile_only` and `idl` | `200` with JSON `ScanReport` |
| `POST /api/sbf-run` | JSON `GenericBatchSpec` with a nonempty `config.program_id` and optional top-level `cluster` | `200` with `ok: true`, `cluster`, `program_id`, `output` and `sarif` |
| `OPTIONS` | Any path | `204` with an empty body |

For every command, environment variable and trust boundary, see the
[interface reference](reference/interfaces.md). No read-only route has been added
since version 1.

`/api/v2/*` belongs to the [local operation contract](r3/m01.md). Only the loopback server of
[`tokenscope jobs serve`](r3/m03.md) answers it; `tokenscope serve` does not.

## Status codes

| Status | Cause |
| --- | --- |
| `200` | The request succeeded. A scan can still report an application status such as `not_found` in the body. |
| `204` | `OPTIONS`. |
| `400` | Invalid framing, missing or invalid scan input, an invalid cluster hint, invalid request JSON or a rejected batch. |
| `401` | A configured bearer token is missing or wrong. |
| `403` | A browser origin is not allowed, or execution is disabled. |
| `404` | An unknown path. |
| `405` | An unsupported method on a known path. |
| `413` | A request over the 1 MiB framing and body limit. |
| `429` | A configured rate limit was exceeded. |
| `500` | A staging or serialization failure. |
| `503` | More than eight concurrent worker connections. A small bounded responder sends it with its body. When its queue of 64 is full, the connection is closed with no reply. |

`401`, `403` for origin or execution, and `429` occur only when an
[access policy](#optional-access-policy) is configured.

Scan input is a Solana address or a supported explorer URL. Supported
cluster hints include `mainnet`, `devnet` and `testnet`. For the GET
routes, `profile_only=1` and case-insensitive `profile_only=true` select
profile-only output. An omitted setting defaults to false. The optional POST
`idl` field supplies an Anchor IDL override as a JSON value.

The JSON scan report carries `input`, `status`, `summary`, `address`,
`cluster_hint`, `cluster`, `found_on`, `known_name`, `input_error`,
`program`, `idl`, `idl_note`, `notes`, `autoscan` and `rpc_errors`.
A scan can return HTTP 200 with an application status such as
`invalid_input`, `not_found` or `rpc_error`. The report distinguishes
absent optional values from lists with zero entries.

The service resolves batch bytecode through read-only Solana RPC for the
specified program ID and stages it temporarily for local execution. It
discards supplied `config.elf_path` values, rejects nonempty
`config.extra_programs`, and limits web batches to 32 calls, 16 setup calls
and 64 checks. Successful execution can return findings in `output.findings`
and the SARIF object. The same execution and input boundaries are described
in the [threat model](threat-model.md).

Errors use `{"error":"message"}` with an appropriate status. Invalid framing,
missing scan input, invalid cluster hints, invalid request JSON and rejected
batch requests use `400`. Unknown paths use `404` and unsupported methods on
known paths use `405`. Requests exceeding the 1 MiB framing and body limit
use `413`. Staging and serialization failures use `500`. More than eight
concurrent worker connections can yield `503`.

## Optional access policy

By default none of this applies, and every statement above holds. A deployment
can set `TOKENSCOPE_SERVE_TOKEN`, `TOKENSCOPE_SERVE_ALLOW_ORIGINS` and
`TOKENSCOPE_SERVE_RATE_LIMIT`. These controls are additive. They add no route,
change no request or response shape, and leave the contract at version 1. The
[service access policy](operations/service-access.md) describes them and their
limits. The provider does not establish customer-level authorization.

When a control is set, `/api/*` requests, including unknown paths, can receive:

| Status | Cause | Body and headers |
| --- | --- | --- |
| `401` | Missing or wrong bearer token | `{"error":"authentication required"}` and `WWW-Authenticate: Bearer` |
| `403` | `Origin` header not in the allowlist and not the page's own origin | `{"error":"origin not allowed"}` |
| `403` | `POST /api/sbf-run`, or any method on it, while execution is disabled | `{"error":"execution is disabled by deployment policy"}` |
| `429` | More than the configured requests per minute from one peer address | `{"error":"rate limit exceeded"}` and `Retry-After` in seconds |

The page, `GET /health` and `OPTIONS` never require a token. With an origin
allowlist, `Access-Control-Allow-Origin` echoes the caller's origin with
`Vary: Origin` for a listed or same-origin caller and is omitted for others, and
`Access-Control-Allow-Headers` adds `Authorization`.

## Local defaults and deployment restrictions

The defaults describe a trusted local caller, and they are unchanged: bind
`127.0.0.1:8080`, wildcard CORS, no token, no rate limit, and `POST /api/sbf-run`
served. The container image binds `0.0.0.0:8080` inside the container with the
same defaults.

Two controls restrict a deployment. Neither adds a route or changes a shape.

| Variable | Effect |
| --- | --- |
| `TOKENSCOPE_SERVE_EXECUTION` | `on` or `off`. `off` answers every non-`OPTIONS` request to `/api/sbf-run` with `403`, after the rate, origin and token checks and before the body is read. Defaults to `on`, or to `off` in public mode. |
| `TOKENSCOPE_SERVE_MODE` | `local` (default) or `public`. Public mode keeps execution off, defaults CORS to the page's own origin and never sends a wildcard. |

Public mode refuses to start, with exit code `3` and a message that never shows
a secret, unless all of these hold:

- `TOKENSCOPE_SERVE_TOKEN` is set.
- `TOKENSCOPE_SERVE_RATE_LIMIT` is set.
- `TOKENSCOPE_SERVE_ALLOW_ORIGINS` is unset or an explicit list without `*`.
- `TOKENSCOPE_SERVE_EXECUTION` is unset or `off`. The service enables no hosted
  execution.

An invalid value for any `TOKENSCOPE_SERVE_*` variable also refuses to start.
When the provider listens on a non-loopback address outside public mode, its
startup banner adds a warning that names what is missing: no token, execution
enabled, or both. It still starts, so the container default keeps working. Public
mode is the deployment restriction, not a production-readiness claim. Customer
authorization, TLS, isolation and the other
[service boundary](decisions/service-boundary.md) requirements remain with the
deployment.

Responses include `X-Content-Type-Options: nosniff`, wildcard CORS with
`GET, POST, OPTIONS` and `Content-Type` as the allowed header. API responses
use `Cache-Control: no-store`. The service embeds the UI for startup and
page delivery without a network request. The page's optional font stylesheet
and API actions can make network requests.

## Contract tests

[`crates/tokenscope-cli/tests/http-contract.rs`](../crates/tokenscope-cli/tests/http-contract.rs)
starts the real binary on a loopback port and checks what a caller sees. It is
the master-side record of this contract. The Web component keeps the consumer
tests. Requests are synthetic. Every RPC endpoint points at a closed loopback
port, so nothing reaches a network and no execution runs.

| Area | What the tests check |
| --- | --- |
| Page and liveness | `/` and `/index.html` equal the embedded page byte for byte. `/health` returns exactly `ok`, `service` and `version`. |
| Headers | `nosniff` and wildcard CORS on every response, `no-store` on API responses, the exact `OPTIONS` answer on any path. |
| Scan | The documented statuses and error bodies, application statuses inside a `200`, and the plain-text route. |
| Report shape | The report carries exactly the documented keys. It round-trips through the pinned Scan crate's `ScanReport` with no field added or lost. |
| Execution route | A spec with no program ID, a spec naming companion programs, one over the batch limits and one that fails at the unreachable RPC are all refused with `400` and nothing executes. |
| Errors | `404`, `405`, `413` and malformed framing, each with an error body. |
| Access denial | `401`, `403` for origin and for disabled execution, `429` with `Retry-After`, public mode, and the startup refusals with exit code `3`. No test output contains the token. |
| Defaults | With no policy set, a hostile `Origin`, no token and forty requests are all accepted, as in version 1. |

Run them with `cargo test -p tokenscope-cli --test http-contract`. A deliberate
break of the `401` message and the `nosniff` header failed exactly the two tests
that cover them.

**Scanner samples.** Scan's SCAN-V1 sample pack and its contract tests (SC03 and
SC04) are component evidence at the Scan revision that produced them. The
product pins an earlier Scan revision, so those samples are not compared against
this provider yet. The tests above round-trip real provider output through the
pinned `ScanReport`, which is composed evidence for the pinned revision only.
Comparing the pack needs the Scan pin to move, which only M04 does.

**Not covered.** TLS, a proxy in front, several instances, load, a real RPC
endpoint, a real program execution through HTTP, and the Web consumer. No new
read-only contract exists to test.

## Operations routes (provider only, after `v0.2.0`)

Present only with `TOKENSCOPE_SERVE_TOKEN` set and not part of the consumer contract v1.

| Route | Response |
| --- | --- |
| `GET /api/ready` | `200` or `503`, `{"ready": bool, "checks": {"capacity": bool, "worker": bool}}` |
| `GET /api/metrics` | `200`, counters as JSON |

A scan or batch that exceeds the deadline is answered `504`.
