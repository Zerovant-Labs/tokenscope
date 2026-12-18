# Private support mailbox: requirements and synthetic workflow (O25)

Planning revision TS-R2-7CB93BB6-P01. **The mailbox does not exist.** No address is recorded here, and none may be invented:
creating it is the owner's act. This page says what it must be, how to record it once it exists, and how support runs against
synthetic requests meanwhile. Support is **best-effort with no service level**. No real customer correspondence is accepted
before the professional review of O23 (gate B in the [operating policy](../decisions/o23-operating-policy.md)).

## Channels

| Matter | Channel | Note |
| --- | --- | --- |
| Product questions that contain nothing confidential | [GitHub Issues](https://github.com/Zerovant-Labs/tokenscope/issues), public | Never customer names, evidence or keys |
| Private engagement support | A dedicated mailbox under Zerovant Labs' control (to be created) | Named in each scope record |
| Security vulnerabilities | Private reporting per [`SECURITY.md`](../../SECURITY.md) | Separate from the support mailbox, never merged with it |

## Requirements for the mailbox

1. **Dedicated and organizational.** One mailbox for support, on a domain Zerovant Labs controls, not a personal account.
2. **Control.** Administered by the owner. Administrators use multi-factor authentication. No automatic forwarding to a personal account.
3. **Access.** Limited to the response owner. A second person is added only by a recorded decision.
4. **Transport and sender authentication.** TLS in transit; SPF, DKIM and DMARC pass for the sending domain.
5. **Auto-reply.** One fixed text that says support is best-effort with no response time or service level, and tells senders never to include
   passwords, private keys, tokens or other secrets. It must not promise a time, an outcome or safety.
6. **Retention.** Correspondence is kept at most 30 days after the engagement closes, unless a reviewed override is recorded.
7. **Separation.** Vulnerability reports go through `SECURITY.md`. A security report that reaches this mailbox is routed there, not handled as support.
8. **No real customer correspondence** until gate B is recorded.

## Recording it

`python3 scripts/check-engagement-records.py --example mailbox` prints the record. While the mailbox does not exist the record says
`status: not-created` and the checker refuses an address. Once the owner has created it, the record says `created`, carries the real address and
the facts above (`admin_mfa`, `tls_in_transit`, `sender_authentication`, `access_limited_to_response_owner`, `no_forwarding_to_personal`, retention,
the auto-reply text, and the roles that created and verified it). The checker refuses a personal-account address, a missing control, a retention over 30
days without a reviewed reason, and an auto-reply that promises a time or omits the warning about secrets. It approves nothing: a person confirms the mailbox
really has those properties, and no agent can verify that from here.

## Synthetic workflow (no mailbox needed)

Run against synthetic requests only, with `ENG-SYN-` references.

1. A synthetic request arrives. Write a support record: `python3 scripts/check-engagement-records.py --example support`, then change the fields.
2. Classify it (report question, correction request, access or evidence request, suspected incident, security report, complaint) and route it:
   security reports to `SECURITY.md`, suspected incidents to [incident response](incident-response.md).
3. A person approves the reply. Check the record with `check-engagement-records.py support FILE`.
4. If the request leads to a customer notice or a monitoring judgement, use the `notice` and `change` records ([customer playbooks](customer-playbooks.md)).
5. Close it, keeping correspondence only for the retention period.

## What is still open

The owner must create the mailbox and have the response owner verify its properties, then record it. Real correspondence waits for gate B.
