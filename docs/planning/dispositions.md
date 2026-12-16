# Task dispositions

Planning revision TS-R2-7CB93BB6-P01, product `59def88`. One row for each of the 246 tasks in
[`registry.json`](registry.json). The registry holds each task's criterion and prerequisites; this
file holds its current disposition. Update both counts and rows together.

| Disposition | Count |
| --- | --- |
| Completed | 169 |
| Blocked by another task | 25 |
| Blocked by owner decision | 20 |
| Partial | 10 |
| Deferred research | 9 |
| Awaiting acceptance | 7 |
| Blocked (reviewed) | 3 |
| Requires correction | 2 |
| Recurring maintenance | 1 |

- **Completed** includes owner acceptances, within each task's original scope.
- **Unmet** lists prerequisites that are not completed.

## tokenscope

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| R01 | Completed | — | — |
| R02 | Completed | — | — |
| R03 | Completed | — | — |
| R04 | Blocked by owner decision | — | owner-selected release revision |
| R05 | Blocked by owner decision | R04, R06, R07, R20, V11, C02, C03 | — |
| R06 | Blocked by owner decision | — | — |
| R07 | Requires correction | — | refresh against the selected candidate |
| R09 | Completed | — | — |
| R14 | Completed | — | — |
| R15 | Partial | — | Nothing is signed or attested (owner decision). |
| R16 | Completed | — | owner approved the support policy |
| R17 | Completed | — | — |
| R18 | Completed | — | — |
| R19 | Blocked by owner decision | R04 | tokenscope:R04 |
| R20 | Blocked by another task | C04, C06 | tokenscope:C04, tokenscope:C06 (ultimately owner: tokenscope:C02, tokenscope:C05) |
| C01 | Completed | — | — |
| C02 | Blocked by owner decision | — | — |
| C03 | Blocked by owner decision | C02 | — |
| C04 | Blocked by owner decision | C02 | tokenscope:C02 |
| C05 | Blocked by owner decision | — | — |
| C06 | Blocked by owner decision | C05 | tokenscope:C05 |
| C07 | Blocked by owner decision | C03, C04, C06 | — |
| C08 | Blocked by owner decision | — | — |
| C09 | Blocked by owner decision | C02 | tokenscope:C02 |
| C10 | Completed | — | — |
| A01 | Completed | — | — |
| A05 | Completed | — | — |
| M01 | Completed | — | — |
| M02 | Completed | — | — |
| M03 | Completed | — | — |
| M04 | Recurring maintenance | — | — |
| E10 | Completed | — | — |
| E19 | Deferred research | O11, O22 | — |
| S07 | Blocked (reviewed) | — | Needs an authorized participant, consent and a reviewer. None exists. |
| S09 | Blocked by owner decision | O23 | tokenscope:O23 |
| S15 | Completed | — | — |
| S16 | Blocked by another task | O05 | tokenscope:O05 (ultimately owner: tokenscope:O23) |
| S17 | Blocked by another task | O20, O23 | tokenscope:O20 (ultimately owner: tokenscope:O07, tokenscope:O23) |
| TUI01 | Completed | — | — |
| TUI02 | Completed | — | — |
| TUI03 | Completed | — | — |
| TUI04 | Completed | — | — |
| TUI05 | Completed | — | — |
| TUI06 | Completed | — | — |
| TUI07 | Completed | — | — |
| TUI08 | Completed | — | — |
| TUI09 | Completed | — | accepted after correction |
| TUI10 | Completed | — | — |
| TUI11 | Completed | — | — |
| TUI12 | Completed | — | — |
| TUI13 | Completed | — | — |
| TUI14 | Completed | — | — |
| TUI15 | Completed | — | — |
| TUI16 | Completed | — | — |
| TUI17 | Completed | — | — |
| TUI18 | Completed | — | — |
| O01 | Completed | — | — |
| O02 | Blocked by owner decision | O23 | tokenscope:O23 |
| O03 | Completed | — | accepted after correction |
| O04 | Completed | — | accepted after correction |
| O05 | Blocked by owner decision | O23 | tokenscope:O23 |
| O06 | Completed | — | accepted after correction |
| O07 | Blocked by owner decision | R06 | — |
| O10 | Completed | — | — |
| O11 | Partial | — | Linux, cgroup, process-count and temporary-space limits unverified; deployment values unset (owner). |
| O12 | Partial | — | The intended deployment boundary is not verified. |
| O13 | Completed | — | — |
| O14 | Partial | — | No access review performed and cadence unset (owner). Secret scanning and push protection are disabled today. |
| O18 | Partial | — | Protected readiness, metrics and alerts are specified, not implemented. |
| O20 | Blocked by owner decision | O07, O14 | tokenscope:O07 |
| O21 | Partial | R15 | R10 open; register cites an earlier lock; 90-day review cadence unapproved; nothing enforces the crypto-bigint exception. |
| O22 | Blocked by another task | O11, O12, O14, V18, V19, tokenscope-web:O09, tokenscope-web:O15, tokenscope-web:O16, tokenscope-web:O17 | tokenscope:V19, tokenscope-web:O09, tokenscope-web:O15, tokenscope-web:O16, tokenscope-web:O17 (ultimately owner: tokenscope:O23) |
| O23 | Blocked by owner decision | — | — |
| O24 | Completed | — | — |
| O25 | Blocked by another task | O02, O07 | tokenscope:O02 (ultimately owner: tokenscope:O07, tokenscope:O23) |
| O26 | Blocked by another task | V21 | tokenscope:V21 (ultimately owner: tokenscope:O23) |
| O27 | Blocked by another task | S16, V21, O25 | tokenscope:S16, tokenscope:V21, tokenscope:O25 (ultimately owner: tokenscope:O07, tokenscope:O23) |
| V01 | Completed | — | — |
| V03 | Completed | — | — |
| V04 | Completed | — | — |
| V05 | Completed | — | — |
| V08 | Completed | — | — |
| V09 | Completed | — | — |
| V11 | Blocked by another task | R04, R19 | tokenscope:R19 (ultimately owner: tokenscope:R04) |
| V17 | Completed | — | — |
| V18 | Partial | O11, O12 | Linux and container enforcement unverified; tenants sharing an output directory silently replace each other's campaign. |
| V19 | Blocked by another task | tokenscope-web:O15, tokenscope-web:O16 | tokenscope-web:O15, tokenscope-web:O16 (ultimately owner: tokenscope:O23) |
| V21 | Blocked by another task | O05, S07, O23 | tokenscope:O05, tokenscope:S07 (ultimately owner: tokenscope:O23) |
| V23 | Blocked by another task | O20, tokenscope-web:O19 | tokenscope:O20, tokenscope-web:O19 (ultimately owner: tokenscope:O07, tokenscope:O23) |
| V24 | Blocked by another task | O22 | tokenscope:O22 (ultimately owner: tokenscope:O23) |
| D01 | Completed | — | — |
| D02 | Requires correction | R07 | refresh against the selected candidate |
| D04 | Completed | — | accepted after correction |
| D06 | Completed | — | accepted after correction |
| D08 | Completed | — | — |
| D09 | Blocked (reviewed) | O14, O20 | Needs O20, which needs the O07 disclosure policy. |
| D12 | Awaiting acceptance | — | delivered in #72; no acceptance statement recorded |
| D13 | Completed | — | — |
| D14 | Completed | — | — |

## tokenscope-framework

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| R08 | Completed | — | — |
| R10 | Completed | — | — |
| R11 | Completed | — | — |
| R12 | Completed | — | text corrected in Framework #36 |
| R13 | Completed | — | — |
| A02 | Completed | — | — |
| A03 | Completed | — | — |
| A04 | Completed | — | — |
| A07 | Deferred research | — | — |
| E01 | Completed | — | — |
| E02 | Completed | — | — |
| E03 | Completed | — | — |
| E04 | Completed | — | — |
| E05 | Completed | — | — |
| E06 | Completed | — | — |
| E07 | Completed | — | — |
| E08 | Completed | — | — |
| E09 | Completed | — | — |
| E11 | Completed | — | — |
| E12 | Awaiting acceptance | — | corrected in Framework #36 |
| E13 | Completed | — | — |
| E14 | Completed | — | — |
| E15 | Completed | — | — |
| E17 | Completed | — | — |
| E18 | Deferred research | E12 | — |
| E20 | Completed | — | — |
| Q01 | Completed | — | — |
| Q02 | Completed | — | — |
| Q03 | Completed | — | — |
| Q04 | Completed | — | — |
| Q05 | Completed | — | — |
| Q06 | Completed | — | — |
| Q07 | Completed | — | — |
| Q08 | Completed | — | — |
| Q09 | Completed | — | — |
| Q10 | Completed | — | — |
| Q11 | Completed | — | — |
| Q12 | Completed | — | — |
| Q13 | Completed | — | — |
| Q14 | Awaiting acceptance | — | re-export deviation approved; acceptance not stated |
| Q15 | Deferred research | Q14 | — |
| Q16 | Deferred research | A07, Q15 | — |
| Q17 | Completed | — | — |
| Q18 | Completed | — | — |
| Q19 | Completed | — | — |
| Q20 | Completed | — | — |
| Q21 | Completed | — | — |
| Q22 | Completed | — | — |
| Q23 | Completed | — | — |
| Q24 | Awaiting acceptance | — | Framework reports criteria met; conditional acceptance relayed, not confirmed to Master |
| Q25 | Deferred research | A07 | — |
| X01 | Completed | — | — |
| X02 | Completed | — | — |
| X03 | Completed | — | — |
| X04 | Completed | — | — |
| X05 | Completed | — | — |
| X06 | Awaiting acceptance | — | re-export deviation approved; acceptance not stated |
| X07 | Completed | — | — |
| X08 | Completed | — | — |
| X09 | Completed | — | — |
| X10 | Completed | — | — |
| X11 | Completed | — | — |
| X12 | Completed | — | — |
| X13 | Completed | — | — |
| X14 | Completed | — | — |
| X15 | Completed | — | — |
| X16 | Completed | — | — |
| X17 | Completed | — | — |
| X18 | Completed | — | — |
| X19 | Completed | — | — |
| X20 | Completed | — | — |
| X21 | Completed | — | — |
| X22 | Completed | — | — |
| X23 | Deferred research | A07 | — |
| X24 | Deferred research | X23 | — |
| X25 | Completed | — | — |
| X26 | Completed | — | — |
| X27 | Completed | — | — |
| S01 | Completed | — | — |
| S02 | Completed | — | — |
| S03 | Blocked (reviewed) | — | no customer-defined economic model |
| S04 | Completed | — | — |
| S05 | Completed | — | — |
| S06 | Partial | — | approvals above 1 unsupported |
| S08 | Completed | — | — |
| S12 | Deferred research | A07, X23 | — |
| S13 | Blocked by another task | A07, E12 | tokenscope-framework:A07 |
| S14 | Completed | — | — |
| F01 | Completed | — | — |
| F02 | Completed | — | — |
| V02 | Completed | — | — |
| V06 | Completed | — | — |
| V07 | Completed | — | — |
| V10 | Completed | — | — |
| V12 | Completed | — | — |
| V13 | Completed | — | — |
| V14 | Completed | — | — |
| V15 | Awaiting acceptance | E12 | corrected in Framework #36 |
| V20 | Awaiting acceptance | Q24 | Framework reports criteria met; conditional acceptance relayed, not confirmed to Master |
| V22 | Completed | — | — |
| D03 | Completed | — | — |
| D05 | Completed | — | — |
| D10 | Completed | — | — |
| D11 | Completed | — | — |

## tokenscope-scan

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| E16 | Completed | — | — |
| X28 | Completed | — | evidence confirmed after SC02 |
| S10 | Partial | — | no publisher attestation or source-to-binary rebuild |
| S11 | Partial | — | no collector, delivery or persistence |
| SC01 | Completed | — | — |
| SC02 | Completed | — | accepted by the owner; adopted in M04-8 |
| SC03 | Completed | — | evidence confirmed after SC02 |
| SC04 | Completed | — | evidence confirmed after SC02 |
| SC05 | Completed | — | — |

## tokenscope-web

| ID | Disposition | Unmet prerequisites | Note |
| --- | --- | --- | --- |
| A06 | Blocked by owner decision | tokenscope:O23 | tokenscope:O23 |
| WEB01 | Completed | — | — |
| WEB02 | Blocked by owner decision | tokenscope:O07, tokenscope:R07 | tokenscope:O07 |
| WEB03 | Completed | — | — |
| WEB04 | Completed | — | — |
| WEB05 | Completed | — | — |
| WEB06 | Completed | — | — |
| WEB07 | Completed | — | — |
| WEB08 | Completed | — | — |
| WEB09 | Completed | — | — |
| WEB10 | Completed | — | — |
| WEB11 | Completed | — | — |
| WEB12 | Completed | — | — |
| WEB13 | Completed | — | — |
| WEB14 | Completed | — | — |
| WEB15 | Completed | — | — |
| WEB16 | Blocked by another task | A06, O08, O09, W02 | tokenscope-web:A06, tokenscope-web:O08, tokenscope-web:O09, tokenscope-web:W02 (ultimately owner: tokenscope:O23) |
| WEB17 | Blocked by another task | WEB16, tokenscope-scan:S11, tokenscope:O18 | tokenscope-web:WEB16 (ultimately owner: tokenscope:O23) |
| WEB18 | Blocked by another task | WEB16 | tokenscope-web:WEB16 (ultimately owner: tokenscope:O23) |
| WEB19 | Blocked by another task | A06, O08, O09, W02 | tokenscope-web:A06, tokenscope-web:O08, tokenscope-web:O09, tokenscope-web:W02 (ultimately owner: tokenscope:O23) |
| WEB20 | Blocked by another task | O17, W02, tokenscope:O18 | tokenscope-web:O17, tokenscope-web:W02 (ultimately owner: tokenscope:O23) |
| WEB21 | Completed | — | — |
| WEB22 | Completed | — | — |
| WEB23 | Completed | — | — |
| W01 | Completed | — | — |
| W02 | Blocked by another task | O08, O09, O15, O16, O17 | tokenscope-web:O08, tokenscope-web:O09, tokenscope-web:O15, tokenscope-web:O16, tokenscope-web:O17 (ultimately owner: tokenscope:O23) |
| O08 | Blocked by another task | A06 | tokenscope-web:A06 (ultimately owner: tokenscope:O23) |
| O09 | Blocked by another task | O08, A06 | tokenscope-web:O08, tokenscope-web:A06 (ultimately owner: tokenscope:O23) |
| O15 | Blocked by another task | O09 | tokenscope-web:O09 (ultimately owner: tokenscope:O23) |
| O16 | Blocked by another task | O15, tokenscope:O23 | tokenscope-web:O15 (ultimately owner: tokenscope:O23) |
| O17 | Blocked by another task | O09, O16 | tokenscope-web:O09, tokenscope-web:O16 (ultimately owner: tokenscope:O23) |
| O19 | Blocked by another task | O16 | tokenscope-web:O16 (ultimately owner: tokenscope:O23) |
| V16 | Completed | — | — |
| D07 | Completed | — | — |
