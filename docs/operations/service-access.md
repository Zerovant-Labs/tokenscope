# Service access policy

Request authentication, quotas and origin policy for master-13 / O13 under
planning revision TS-R2-7CB93BB6-P01. It describes the controls in
[`serve.rs`](../../crates/tokenscope-cli/src/serve.rs) and what they do not do.
It follows the [service boundary](../decisions/service-boundary.md) and enables
no hosted execution.

## Acceptance

**Accepted by the owner** under TS-R2-7CB93BB6-P01 (O13, POLICY-1): the request authentication,
quota and CORS controls below, with the later M03 HTTP boundary corrections, as the bounded
provider-control task. It is not a customer authorization system. The acceptance keeps these
limits:

- A shared bearer token, not customer identity.
- Rate limiting per peer, not per tenant.
- Counters held in memory.
- No native TLS and no native `Host` validation.
- Authentication and TLS at a proxy remain requirements.
- No tenant isolation is established and no production deployment is accepted.

## What this is not

The lightweight server **does not establish customer-level authorization**. A
bearer token proves that a caller holds one shared secret. It carries no
identity, no organization, no engagement and no permission. Tenant and
engagement binding belongs to the customer service boundary (CUSTOMER-1) and the
authenticating layer in front of the provider.

## Controls

Each control is off unless its environment variable is set. With none set, the
provider behaves exactly as [HTTP v1](../http-contract.md) documents. The
provider reads them once at startup and refuses to start on an invalid value.

| Variable | Effect | Constraint |
| --- | --- | --- |
| `TOKENSCOPE_SERVE_TOKEN` | Every `/api/*` request must send `Authorization: Bearer <token>`. | At least 16 printable ASCII characters. Compared in constant time. Never printed, logged or returned. |
| `TOKENSCOPE_SERVE_ALLOW_ORIGINS` | A comma-separated list of browser origins that may call `/api/*`, or `*` for any. A listed or same-origin caller gets its origin echoed. | Each entry is `http(s)://host[:port]`, no path. `*` stands alone. |
| `TOKENSCOPE_SERVE_RATE_LIMIT` | At most this many `/api/*` requests per minute per peer address. | A whole number, at least 1. |

Pass the token through the environment or a secret mount. Never put it on a
command line or in an image. Secret management guidance follows in the
secret management document.

## Evaluation order and denial behavior

Every `/api/*` request is checked, including unknown paths, so a caller learns
nothing about which routes exist without passing. The page, `/health` and
`OPTIONS` need no token.

| Order | Check | Denied response | Notes |
| --- | --- | --- | --- |
| 1 | Rate limit | `429`, `{"error":"rate limit exceeded"}`, `Retry-After: <seconds>` | Counts every `/api/*` request, including denied ones, so guessing a token spends the budget. |
| 2 | Origin | `403`, `{"error":"origin not allowed"}` | Applies when the request carries an `Origin` header and an allowlist is set. A request with no `Origin` is not affected. |
| 3 | Token | `401`, `{"error":"authentication required"}`, `WWW-Authenticate: Bearer` | Applies to every method except `OPTIONS`. |

`OPTIONS` skips the origin and token checks. A preflight from an unlisted origin
receives `204` with no `Access-Control-Allow-Origin`, so the browser blocks the
call. With an allowlist set, a response carries
`Access-Control-Allow-Origin: <origin>` and `Vary: Origin` only for a listed or
same-origin caller, and nothing for others.

## Limits to know

- **The embedded page cannot hold a secret.** With a token set, the page's own
  API calls receive `401`. A browser client with authentication is a Web task
  (WEB23, A06). Never put the token in the page or any bundle.
- **One shared secret.** Rotating it means restarting the provider. Every caller
  shares it.
- **Quota is per peer address.** Behind a proxy every request shares the
  proxy's address, so the quota becomes one global budget. The provider does not
  trust `X-Forwarded-For`. Apply per-caller limits at the proxy.
- **Counters live in memory.** They reset on restart and are not shared across
  instances. The tracker keeps at most 4096 peers and evicts the oldest.
- **No TLS.** Terminate it in front of the provider. A token sent over plain
  HTTP is exposed.
- **No `Host` validation.** DNS rebinding protection is a proxy requirement.
- **A slow upstream still occupies a worker.** The quota limits request rate,
  not how long one request runs. See [workload isolation](workload-isolation.md#network-policy).
- **The execution route is not separately gated here.** It is protected by the
  same token, origin and quota checks as the scan routes. Disabling it is a
  separate control.

## Deployment requirements

Before the provider is reachable beyond the local machine:

1. Put an authenticating, TLS-terminating proxy in front. It owns identity,
   tenant binding, per-caller limits and `Host` checks.
2. Set the token as a second layer, and set an origin allowlist and a quota.
3. Keep `POST /api/sbf-run` off any listener an untrusted caller can reach.
4. Follow the [workload isolation policy](workload-isolation.md) for anything
   that runs target code.

None of this is provisioned by this repository.

## Verification at this revision

Unit and loopback tests in `serve.rs` use synthetic requests and an empty RPC
source. They cover startup validation, token redaction, the origin allowlist and
preflight, the token gate on known, unknown and execution paths, the rate limit
per peer and window, bounded memory, header parsing with duplicate rejection, a
byte-for-byte check that the default response is unchanged, and one real
loopback connection. They do not cover TLS, a proxy, several instances, or load.

## POLICY-1 handoff

Producer `tokenscope:O13` supplies this policy to `tokenscope:M03`,
`tokenscope:O22`, `tokenscope:V18` and `tokenscope-web:WEB23`.
[Accepted](#acceptance) by the owner. Customer-level authorization stays an open requirement.
