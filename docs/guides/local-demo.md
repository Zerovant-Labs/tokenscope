# Local demonstration

One command runs the whole synthetic workflow on your machine, against the real components on loopback: PostgreSQL, OpenBao, Keycloak and the Web customer API from Web's staging bring-up, and Scan's pilot binary. Every account, engagement and key is synthetic and disposable. Nothing is published, sent or deployed.

```sh
python3 scripts/demo-local.py --scan-bin PATH/tokenscope-scan-pilot --web-checkout PATH/tokenscope-web [--instance NAME | --home DIR] [--port-base N] [--out DIR] [--keep-running]
```

You need `node`, a checkout of the Web repository (revision `a931fd9` or later), and the Scan pilot binary (`cargo build --release -p tokenscope-scan-pilot` in the Scan repository). The first start downloads and builds the pinned stack sources under `--home` (default `~/.tokenscope-staging`) and takes a while; later runs reuse them.

| Step | What happens |
|---|---|
| 1 scan | Scan's pilot assesses the recorded fixtures: a first assessment, then the fixed program. Both reports must equal Web's stored copies. |
| 2 stack | Starts the stack if it is not running (`up`, `seed`). A stack that is already running is left as it is. |
| 3 workflow | A staff reviewer is invited, enrolled, linked and signs in with a second factor. An authorized engagement imports both reports; review, remediation, a retest refused on the wrong evidence, and an approved retest follow. Pilot reports are signed with Scan's synthetic publisher keys (a rotation included) and verified by Web against the signers the organization registered; synthetic monitor events are delivered to Web's receiver (a repeat, a gap and a bad signature are handled) and the retest requests they raise are approved but never run. Isolation and consent withdrawal are checked live; the API is restarted and every record is read again from PostgreSQL. |
| 4 lifecycle | `engagement-lifecycle.py` runs over that run's records: one engagement id, evidence digests recomputed from the reports, program digests, finding keys, and the review, remediation and retest ids. The signed origin of each report and the delivery sequence are checked when the run recorded them. Delivery, withdrawal and retention dates are checked. |
| 5 package | A sanitized package is written to `--out`: reports, run result, lifecycle records, `MANIFEST.json` with SHA-256 digests, and a README. A file that looks like a credential stops the run. |
| 6 shutdown | Stops only what this run started. `--keep-running` leaves it up. |

**Running several stacks side by side.** The default stack uses fixed ports (customer API 41901, Keycloak 41080 and 41090, OpenBao 41200 and 41201, PostgreSQL 41432). `--instance NAME` gives a stack its own data directory (`~/.tokenscope-staging-NAME`) and a free block of 20 ports chosen when it is first set up; the choice is saved in that directory and kept on every later run. `--port-base N` places the block yourself. Before it starts anything the demo refuses, naming the ports, if one is held by another stack, and it never stops a process it did not start. The ports in use are printed in step 2.

Your data is kept: `--home` is reused, never reset or deleted, and each run adds a new synthetic engagement. To remove the demo stack's data yourself, use Web's own `reset` command.

Repeatability: run it twice and each run creates its own engagement and a consistent package.

What a pass shows: the workflow runs end to end and its records agree. What it does not: that an assessment was good (a person still approves any real report), that the browser sign-in uses Keycloak (it is password and one-time code today), or anything about a real customer, host or production system. Unassessed items stay unassessed in the reports, and nothing carries a score.
