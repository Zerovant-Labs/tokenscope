# Secret management

Secret handling for master-13 / O14 under planning revision TS-R2-7CB93BB6-P01.
The rule is simple. **No customer key or other secret belongs in a browser, in
the repository, in a log, or in evidence.** This document names the secrets the
product has, where each may live, how to rotate it and how access is reviewed.
It provisions nothing.

## What the product holds

| Secret | Used for | Holder |
| --- | --- | --- |
| `TOKENSCOPE_SERVE_TOKEN` | The shared bearer token for `/api/*` ([access policy](service-access.md)). | The provider's environment and the callers the operator gives it to. |
| `TOKENSCOPE_RPC_MAINNET`, `TOKENSCOPE_RPC_DEVNET`, `TOKENSCOPE_RPC_TESTNET` | Read-only Solana RPC endpoints. A hosted RPC provider often puts an API key in the URL. | The provider's environment. |
| CI credentials | The workflows use the built-in `GITHUB_TOKEN` with read access. No repository secret or variable is configured. | GitHub. |
| A private-integration App key | Designed in the [distribution policy](../distribution-policy.md#authenticated-private-integration-pipeline). Not provisioned. | None yet. |

The product never needs a customer's private key. Assessments read program
bytecode and run it against synthetic state. Keypairs the tests generate stay in
build output.

## Rules

1. **Browser.** No secret in the embedded page, a Web bundle, a URL or a
   response. The page cannot hold the bearer token, so browser access with
   authentication is a Web task.
2. **Repository.** No secret in source, history, configuration, a Dockerfile, an
   image layer, a script, an issue or a pull request. Supply secrets at run time.
3. **Logs.** No secret in a log or an error. The provider writes no request log.
   It never prints the token, and the startup banner shows the policy without it.
4. **Evidence.** No secret in a saved campaign, report, finding or engagement
   artifact. The documented formats have no field for a credential or an
   endpoint. Check any artifact before it leaves the private system.
5. **Command lines.** Pass secrets through the environment or a mounted secret
   file, never as an argument. Arguments appear in process listings.

## Storage

- Keep each secret in a secret manager the operator controls, or in a file
  mount readable only by the service user. Inject it into the process
  environment at start.
- Scope each secret to one environment. Do not reuse the token across
  deployments or the RPC key across services.
- Restrict who can read the process environment on the host. The same user and
  administrators can read it.
- Keep backups of secrets out of the repository and out of build caches.

## Rotation

Rotate on a schedule the owner sets, on a staff change, and at once on any
suspected exposure.

For the bearer token:

1. Generate at least 32 random bytes, for example with `openssl rand -base64 36`.
2. Store the new value in the secret manager.
3. Restart the provider. It reads the token only at startup, and one value serves
   all callers, so there is a short gap while it restarts.
4. Give the new value to authorized callers and retire the old one.
5. Confirm the old value now receives `401` and the new one `200`.

For an RPC key, rotate it at the RPC provider, update the stored endpoint, restart
the provider and confirm a scan succeeds.

## Access review

- List who can read each secret and the secret manager's audit trail. Remove
  anyone without a current need.
- Review at each deployment change, each staff change and at the cadence the
  owner sets. This document sets no cadence. That is an owner decision.
- Record the reviewer, the date and the result in the approved private system.

## If a secret is exposed

Treat it as compromised. Revoke or rotate it first. Then find where it was
exposed and what it could reach, and record the incident in the private system.
Removing a secret from Git history does not undo exposure, so rotation is the
fix. Never post the value in an issue or pull request.

## Verification at this revision

| Check | Result |
| --- | --- |
| Token never printed | Unit tests show the token absent from the debug output and the banner summary. A live run with a synthetic token showed it absent from the banner. |
| RPC endpoint not echoed | A local probe pointed an endpoint carrying a synthetic key at unresolvable and malformed hosts, with the key in the query and in the path. No response contained the key in any of the three cases. |
| Startup validation | A token under 16 characters is refused with exit code 3 and a message that omits the value. |
| CI | No repository secret or variable is configured. Workflow permissions are read-only, plus `security-events: write` for the SARIF upload. |

Not verified, and not claimed:

- Text an RPC server returns in its own error body is forwarded verbatim in
  `rpc_errors`. A provider that echoes its own URL or key there would reach the
  caller. The provider does not filter it.
- No secret manager, rotation or access review has been run. This is policy.

## Open gaps for the owner

These are settings and files outside this task's claim. They are recorded so the
owner can decide.

- GitHub secret scanning and push protection report `disabled` for this
  repository as of 2026-12-15.
- No workflow scans for secrets. The migration ledger records a one-time scan
  with no findings, which is historical evidence only.
- `.gitignore` names one keypair file. It has no pattern for `.env` files,
  `*.pem` or other key files.

## POLICY-1 handoff

Producer `tokenscope:O14` supplies this policy to `tokenscope:O20`,
`tokenscope:O22` and `tokenscope:D09`. Owner acceptance is pending.

## Access review, 2026-12-17

Planning revision TS-R2-7CB93BB6-P01, O14. Read from GitHub settings; no secret value was read.

| Item | Finding |
| --- | --- |
| Organization members | Two, both owners. No outside collaborator, team or pending invitation. |
| Default repository permission | Was `admin`; set to `none`. Both members are owners, who keep admin on every repository, so no current access changed on any of the organization's repositories. |
| Direct collaborators | The two owners only |
| Deploy keys and webhooks | None on any repository |
| Secrets and variables | `tokenscope-integration`: `APP_PRIVATE_KEY`, `APP_CLIENT_ID`. TokenScope's public repositories: none. Another organization project holds its own deployment secrets, outside this review. |
| GitHub Apps | One, `tokenscope-integration`, selected repositories, contents and metadata read |
| Workflow token default | Read on every repository |
| Secret scanning alerts | None open on the public TokenScope repositories. Scanning is not available to private repositories on this plan. |
| Two-factor requirement | Not enforced by the organization. Neither owner is listed with it disabled. |

**Rotation.** Replace the App private key when a maintainer changes, when exposure is suspected, and
at least yearly (first due 2027-12-17): generate a new key, replace the secret, delete the old key.
Delete downloaded key files after the secret is set. **Review cadence:** every 90 days and at any
membership change; next by 2027-03-17.

Not covered: the owners' account security, personal access tokens, and the organization-level
secrets listing, which the reviewing login cannot read.
