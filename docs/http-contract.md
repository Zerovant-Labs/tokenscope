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
| `429` | More than the configured requests per minute from one peer address | `{"error":"rate limit exceeded"}` and `Retry-After` in seconds |

The page, `GET /health` and `OPTIONS` never require a token. With an origin
allowlist, `Access-Control-Allow-Origin` echoes the caller's origin with
`Vary: Origin` for a listed or same-origin caller and is omitted for others, and
`Access-Control-Allow-Headers` adds `Authorization`.

Responses include `X-Content-Type-Options: nosniff`, wildcard CORS with
`GET, POST, OPTIONS` and `Content-Type` as the allowed header. API responses
use `Cache-Control: no-store`. The service embeds the UI for startup and
page delivery without a network request. The page's optional font stylesheet
and API actions can make network requests.
