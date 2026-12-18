# Report approval, integrity and delivery

Planning revision TS-R2-7CB93BB6-P01, O05. **Accepted for internal synthetic use under the owner's
[operating policy](../decisions/o23-operating-policy.md). No report has been approved or delivered to a customer, and a real
delivery waits for the professional review of [O23](service-terms-requirements.md).**

## Approval

| State | Entered by | Condition |
| --- | --- | --- |
| Draft | Assessor | Findings reviewed under [finding review](finding-review.md) |
| In review | Assessor | Scope version, target digests, runtime, properties, limits and every non-passing run are stated |
| Returned | Reviewer | Reasons recorded; back to draft |
| Approved | Reviewer, not the assessor | Every finding has a disposition and the report claims no more than the evidence shows |
| Superseded or withdrawn | Reviewer | New version or reason recorded; recipients told |

Sign-off records: report version, manifest SHA-256, reviewer role, date, and disposition. An
approved report is never edited; a correction is a new version.

## Authorized recipient

Only the people named in the engagement record, confirmed through the agreed channel before
delivery. A new recipient needs the authorizing party's written instruction.

## Integrity

The reviewer signs a manifest of the delivered files with their own key, under the namespace
`tokenscope-report` so a report signature can never verify as a release:

```sh
shasum -a 256 report.md scope.md evidence.json > report.sha256
ssh-keygen -Y sign -f <reviewer key> -n tokenscope-report report.sha256
```

The recipient, holding the reviewer's public key from the engagement record:

```sh
ssh-keygen -Y verify -f reviewers -I <reviewer> -n tokenscope-report -s report.sha256.sig < report.sha256
shasum -a 256 -c report.sha256
```

## Delivery

1. Include only what the scope allows; remove secrets, local paths and other customers' data.
2. Encrypt to the recipient or use an access-controlled location with named accounts. No public link,
   repository, CI artifact or unencrypted attachment.
3. Send the public key and the manifest digest by a second channel.
4. Record the delivery receipt: reference, version, manifest digest, recipient role, date, method.
5. Apply the retention date and record deletion.

## Sanitized receipt

| Field | Synthetic entry |
| --- | --- |
| Reference | `ENG-SYN-0001` |
| Report version | 1 |
| Manifest SHA-256 | recorded at signing |
| Reviewer disposition | Example only, not approved |
| Delivered | Not delivered |

## Checking a receipt

`python3 scripts/check-engagement-records.py receipt FILE.json` checks the approval and delivery receipt: a different
reviewer, a manifest digest, human approval, an encrypted or access-controlled method, a second channel for the digest, a
deletion date, no certification or guarantee, and human approval for a retest. `--example receipt` prints a synthetic one.

## Retest reports

A retest report is a new version that names the original report's manifest SHA-256, the fix revision
and artifact digest, and each finding's retest result. It is approved, signed and delivered the same
way. The original is not edited.
