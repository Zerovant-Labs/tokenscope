# A05 · Local and hosted service boundary

Master owns deployment policy and the existing lightweight HTTP provider in
[`serve.rs`](../../crates/tokenscope-cli/src/serve.rs). `tokenscope serve` is a
local tool. This decision defines what may be exposed beyond the local machine,
what must stay disabled or protected, and what evidence a future hosted service
needs before it counts as ready. It enables no hosted execution, changes no
route and adds no code.

This decision covers master-02 / A05 in planning revision TS-R2-7CB93BB6-P01.
The reviewed product base is `8d5dbb2aa9c7fb1455a9e52e9b3289eb7d72c533`. The
provider's request and response shapes stay as recorded in the
[HTTP v1 contract](../http-contract.md).

## Acceptance

**Accepted by the owner** under TS-R2-7CB93BB6-P01 as architectural policy (A05, POLICY-1). It
covers local-first execution, Master ownership of the lightweight HTTP provider, disabled
execution routes for untrusted public callers, explicit authorization, containment and network
requirements, liveness kept apart from operational readiness, customer data kept out of the local
provider, and the boundaries of the future customer service. **It approves no hosted execution and
no production activation.**

[What the provider does today](#what-the-provider-does-today) describes base `8d5dbb2`, before the
O13 [access controls](../operations/service-access.md) and the M03 execution switch. Read the
current controls there.

## Decision

1. **Local use is the supported mode.** The default bind is `127.0.0.1:8080`.
   The provider assumes a trusted caller on the same machine.
2. **No hosted execution is enabled.** Nothing in this backlog turns on
   execution for untrusted callers. A hosted deployment that exposes
   `POST /api/sbf-run` requires its own approved task, the containment
   requirements below and owner acceptance.
3. **Execution-facing functionality is protected or disabled in a public
   deployment.** `POST /api/sbf-run` is disabled for any listener reachable by
   untrusted callers. The scan routes require the authorization and egress
   controls below before they are exposed.
4. **Liveness is not readiness.** A passing `/health` or container smoke check
   shows that a process started. It does not show that the service is ready,
   authorized or isolated.
5. **Customer and engagement data stay out of this provider.** Tenant,
   consent and evidence handling belong to the customer service boundary
   (CUSTOMER-1, Web A06) and the approved private system. The product provider
   holds no such data and receives none.

## Route classification

| Route | Effect at the provider | Local use | Public or shared deployment |
| --- | --- | --- | --- |
| `GET /`, `GET /index.html` | Returns the embedded page. No network request. | Supported. | Allowed. Serve only the pinned bundle that the integration manifest records. |
| `GET /health` | Returns a static `ok` body with the package version. It checks nothing else. | Supported. | Allowed as liveness only. |
| `OPTIONS` | Returns `204` for any path. | Supported. | Allowed. Restrict the CORS policy as required below. |
| `GET /api/scan`, `GET /api/scan.txt`, `POST /api/scan` | Makes read-only Solana RPC requests from the server to the configured endpoints and runs the scanner on the returned bytes, including AutoScan. | Supported. | Protected. Require authorization, per-caller limits and controlled egress. |
| `POST /api/sbf-run` | Fetches program bytecode by `config.program_id`, writes it to a temporary file and executes the caller-supplied batch spec against it in the server process. | Supported for a trusted local caller. | **Disabled** until the containment requirements are met and accepted. |

## What the provider does today

These statements come from the source at the reviewed base. They describe the
current provider and are not guarantees of a hosted service.

| Area | Current behavior |
| --- | --- |
| Authentication and authorization | None. Any caller that reaches the listener can use every route. |
| Transport | Plain TCP. The provider has no TLS. |
| CORS | `Access-Control-Allow-Origin: *` on every response. |
| Request limits | 1 MiB for the request, 10 s read timeout and 30 s write timeout. More than eight concurrent workers receive `503`. Web batches are capped at 32 calls, 16 setup calls and 64 checks. |
| Quotas and rate limits | None per caller, per tenant or per time window. The only concurrency control is the global eight-worker cap. |
| Disabling a route | No switch. `POST /api/sbf-run` is always routed. |
| Execution isolation | The batch runs on a worker thread in the server process. `catch_unwind` converts an unwinding panic into a `400`. It does not contain an abort, memory exhaustion or a run that does not finish. The provider sets no wall-clock, memory or output limit. Mollusk's compute budget bounds each instruction. |
| Temporary files | The staged ELF lives in the process temporary directory under a generated name and is removed when the request ends. |
| Network egress | Scan and bytecode fetches go to the endpoints in `TOKENSCOPE_RPC_MAINNET`, `TOKENSCOPE_RPC_DEVNET` and `TOKENSCOPE_RPC_TESTNET`, which default to the public Solana RPC URLs. Supplied ELF paths are discarded and `extra_programs` are rejected. |
| Request logging | The provider emits only its startup banner. It writes no request or audit log. |
| Container default | The [Dockerfile](../../Dockerfile) runs `serve --bind 0.0.0.0:8080`, which makes every route reachable from the container network. |

The consequence is plain. The product as built exposes untrusted-bytecode
execution to anyone who can reach the port. Running it with the container
default on a shared or public network is outside this decision.

## Liveness and readiness

| Check | What it shows | What it does not show |
| --- | --- | --- |
| `GET /health` | The process accepts a connection and answers. | RPC reachability, free worker capacity, configuration validity, authorization or isolation. |
| [Container check](../../scripts/check-container.py) | The image builds and starts with a read-only root filesystem, a non-root user and no capabilities. It serves the embedded routes and returns the documented error statuses. | Service readiness. The [closure evidence](../post-migration-closure.md) lists what the check exercises. |
| Hosted CI | The pinned inputs build and the local checks pass. | Anything about a running deployment. |

The provider has no readiness endpoint and this decision adds none. A hosted
service is ready only when its operator has recorded evidence for each item:

- The authorization layer rejects an unauthenticated request and a request for
  another tenant's engagement.
- The execution routes are disabled, or the containment evidence below is
  accepted.
- Every configured RPC endpoint answers, using operator-held credentials.
- Worker capacity is available and the shedding behavior is tested.
- The embedded Web bundle digest equals the value in
  [`integration/components.toml`](../../integration/components.toml).
- The deployed revision, dependency audit status and rollback revision are
  recorded.

Tenant-isolation acceptance is a separate owner gate. Product liveness and the
Docker smoke check cannot satisfy it.

## Authorization requirements

Any deployment reachable beyond the local machine needs these before it is
exposed:

- Authenticate every request in a layer in front of the provider. The provider
  does not do it.
- Bind each request to an authorized organization and engagement under the
  accepted tenant policy. Use no shared anonymous access for engagement work.
- Replace the wildcard CORS policy with an explicit list of approved origins.
  The wildcard is acceptable only for the unauthenticated local page.
- Keep RPC credentials, signing keys and any other secret server-side. Never
  place them in the Web bundle, a URL or a response.
- Apply per-caller rate and concurrency limits. The global worker cap protects
  the process, not other callers.
- Terminate TLS in front of the provider and keep the provider off any
  interface that does not need it.
- Record who ran what and when, in the operator's private system. The
  provider's lack of a log means an operator-side record is required.

## Containment requirements for execution

These apply before `POST /api/sbf-run`, or any new route that executes target
code, serves an untrusted caller. They are requirements for a separately
approved task. Nothing here is implemented or tested.

- Run each execution in a disposable, separate process or container. Do not
  run it in the server process.
- Give that environment no network, a read-only root filesystem, a private
  temporary directory, a non-root user and no added capabilities.
- Enforce a wall-clock timeout, a memory limit, a CPU limit and an output size
  limit, with a defined result when a limit trips.
- Restrict bytecode to programs inside the authorized engagement scope, not
  any program ID a caller names.
- Delete staged bytes and results on completion, timeout and crash.
- Apply per-tenant quotas, and retain an operator-side audit record.
- Test the limits with deliberately non-terminating, memory-hungry and
  panicking targets in a controlled local environment, and record the result.
- Keep deliberately faulty fixtures out of any deployment. The
  [threat model](../threat-model.md#tool-security-posture) keeps them in local tests.

## Deployments outside this repository

This repository does not record how any public instance of the scanner is
deployed or configured, including the hosted scanner that the README links as
part of the showcase. Its authorization, route exposure and containment are not
verified here and no claim is made about them. The owner confirms that
deployment against this decision. If it exposes `POST /api/sbf-run` to
untrusted callers, treat that as a finding under the requirements above.

## Ownership and unchanged behavior

| Area | Owner |
| --- | --- |
| Deployment policy and the product HTTP provider | Master (this repository) |
| Scanner report semantics | Scan |
| Execution engine and evidence meaning | Framework |
| Browser consumer and customer service | Web |
| Tenant, consent and evidence handling | The accepted customer boundary, with real data in the approved private system |

This decision is consolidated with the other architectural decisions in
[evidence-contract-adoption.md](evidence-contract-adoption.md).

Route paths, request and response shapes, status codes, limits and exit codes
are unchanged. The [local application boundary](local-application-boundary.md)
still governs CLI and TUI behavior. Reverting this document withdraws the
decision without changing executable behavior.

## POLICY-1 handoff

Producer `tokenscope:A05` supplies this policy to the consumers below. The
review artifact is this Markdown file at the implementation PR head. Its
commit and digest accompany the PR. Owner acceptance is recorded separately and
is pending.

| Field | Value |
| --- | --- |
| Decision owner | Master repository owner |
| Scope | Product HTTP provider and its deployment, local and hosted |
| Approval date | Pending owner acceptance |
| Affected version | Product base `8d5dbb2` |
| Cleared evidence reference | Provider source at the base and the [HTTP v1 contract](../http-contract.md) |

| Consumer | Decision consumed and remaining dependency |
| --- | --- |
| tokenscope:M03 | Implement the in-provider restriction and any route switch. It also waits for O13. |
| tokenscope:O10, O11, O12, O13, O14, O18 | Use the route classification, readiness list and containment requirements as the operational baseline. O11 also waits for Framework E17. |
| tokenscope:D09 | Base the runbooks on the readiness and authorization requirements. It also waits for O14 and O20. |
| tokenscope:D13 | Reference this decision with A01 and Framework A02/A03. |
| tokenscope-web:A06 | Take the tenant and evidence handling boundary and the limit on this provider. It also waits for O01 and O23. |
| tokenscope-web:WEB23 | Take the authorization and CORS requirements for any hosted Web deployment. It also waits for O13. |
