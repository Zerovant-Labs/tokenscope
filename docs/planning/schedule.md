# Conditional dispatch schedule

Planning revision **TS-R2-7CB93BB6-P01**. Each row gives a feasible combination with one master writer and at most two component writers. The schedule assumes all prerequisites of that row, including human approvals, have been accepted. The operator may move any eligible card into an available slot, subject to its qualified task prerequisites and exclusive file claim. The first available component slot after the opening wave goes to W01. Early return of a producer receipt permits early consumer review.

| Wave | Master lead | Component worker 1 | Component worker 2 |
| ---: | --- | --- | --- |
| 1 | master-01 | framework-01 | scan-01 |
| 2 | master-02 | web-01 | framework-02 |
| 3 | master-03 | scan-02 | framework-03 |
| 4 | master-04 | scan-03 | framework-04 |
| 5 | master-05 | web-03 | framework-05 |
| 6 | master-07 | web-04 | framework-16 |
| 7 | master-08 | web-05 | scan-04 |
| 8 | master-11 | web-09 | scan-05 |
| 9 | master-12 | web-02 | framework-06 |
| 10 | master-13 | framework-08 | scan-06 |
| 11 | master-14 | web-10 | framework-07 |
| 12 | master-15 | web-07 | framework-09 |
| 13 | master-10 | framework-10 | web-11 |
| 14 | master-17 | web-12 | framework-13 |
| 15 | master-19 | web-13 | framework-15 |
| 16 | master-21 | web-14 | framework-17 |
| 17 | master-25 | scan-07 | framework-18 |
| 18 | master-30 | web-06 | framework-19 |
| 19 | master-31 | framework-20 | Available |
| 20 | master-06 | framework-22 | Available |
| 21 | master-18 | framework-23 | Available |
| 22 | master-23 | framework-24 | Available |
| 23 | master-09 | framework-25 | Available |
| 24 | master-16 | framework-11 | Available |
| 25 | master-20 | web-08 | framework-12 |
| 26 | master-22 | web-15 | framework-14 |
| 27 | master-24 | framework-21 | Available |
| 28 | master-26 | Available | Available |
| 29 | master-27 | Available | Available |
| 30 | master-28 | Available | Available |
| 31 | master-29 | Available | Available |
| 32 | master-32 | Available | Available |
| 33 | master-33 | Available | Available |
| 34 | master-34 | Available | Available |

## Packet prerequisites

“Producer packets” lists directly preceding packets outside the current packet. The owner column includes inherited owner decisions; it is a conservative gate for finishing the whole packet. A task-level handoff can occur earlier. R2 task prerequisites, including historical receipts, remain in [the original-edge graph](dependencies.tsv).

| Packet and assigned writer | Ordered IDs | Producer packets | Owner decisions upstream |
| --- | --- | --- | --- |
| framework-01 · framework-contracts | A02 | — | — |
| framework-02 · framework-contracts | Q04 → Q22 | framework-01 | — |
| framework-03 · framework-contracts | A04 → Q21 → F01 | framework-02 | — |
| framework-04 · framework-contracts | A03 → Q23 → D03 → D05 | framework-01, framework-02 | — |
| framework-05 · framework-reporting | Q05 → Q06 | framework-01, framework-02 | — |
| framework-06 · framework-provenance | E14 → Q12 | framework-01 | — |
| framework-07 · framework-contracts | E15 → F02 | framework-02, framework-03, framework-06 | — |
| framework-08 · framework-runtime | E17 → S14 | framework-06 | — |
| framework-09 · framework-dependencies | R10 → R12 → R13 | — | — |
| framework-10 · framework-runtime | E11 → V14 → E12 → E13 | — | — |
| framework-11 · framework-observations | Q14 | framework-06 | — |
| framework-12 · framework-benchmarks | E20 → V22 → D11 | framework-08 | — |
| framework-13 · framework-tooling | Q18 → V12 → V13 | framework-09 | — |
| framework-14 · framework-properties | Q10 → Q19 | framework-01 | — |
| framework-15 · framework-properties | Q24 → V20 | framework-04, framework-05 | — |
| framework-16 · framework-compatibility | X25 → X26 → D10 | — | — |
| framework-17 · framework-compatibility | X27 | framework-04 | — |
| framework-18 · framework-compatibility | X03 → X04 → X05 | — | — |
| framework-19 · framework-compatibility | X06 | — | — |
| framework-20 · framework-compatibility | X15 → X16 → X17 → X18 | — | — |
| framework-21 · framework-compatibility | X19 → X20 → X21 → X22 | — | — |
| framework-22 · framework-compatibility | V15 | framework-10, framework-16 | — |
| framework-23 · framework-properties | S01 → S06 | framework-02, framework-16, framework-17 | — |
| framework-24 · framework-properties | S02 → S04 → S03 → S05 | framework-02 | — |
| framework-25 · framework-runtime | S08 | framework-02 | — |
| master-01 · master-coordination | A01 | — | — |
| master-02 · master-provider | A05 | — | — |
| master-03 · master-operations | O01 → O03 → D08 | — | — |
| master-04 · master-release | R07 → D02 | — | — |
| master-05 · master-release | R14 → R04 → R19 → V11 | — | — |
| master-06 · master-release | R16 | — | — |
| master-07 · master-release | C04 | — | C02 |
| master-08 · master-release | C06 → R20 | master-07 | C02, C05 |
| master-09 · master-release | C09 | — | C02 |
| master-10 · master-release | R15 → O21 | framework-06, framework-09, scan-04 | — |
| master-11 · master-operations | O02 → O25 | master-03 | O07, O23, R06 |
| master-12 · master-operations | O04 → O06 → O05 | framework-02, framework-04, master-03 | O23 |
| master-13 · master-provider | O10 → O12 → O13 → O14 | master-02 | — |
| master-14 · master-provider | M03 → D04 → V17 | master-02, master-13, scan-03 | — |
| master-15 · master-operations | O11 → V18 | framework-08, master-02, master-13 | — |
| master-16 · master-operations | O18 | master-02 | — |
| master-17 · master-operations | O20 → D09 | master-02, master-13 | O07, R06 |
| master-18 · master-coordination | M02 → D12 → D13 | framework-01, framework-03, framework-04, master-01, master-02, master-06 | — |
| master-19 · master-local-views | M01 → TUI10 → TUI11 → D06 | framework-03, master-01 | — |
| master-20 · master-local-views | E10 → TUI09 → TUI13 | master-01 | — |
| master-21 · master-local-views | TUI01 → TUI03 → TUI16 | master-19 | — |
| master-22 · master-local-views | TUI02 → TUI07 | master-19 | — |
| master-23 · master-local-views | TUI04 → TUI06 → V08 | framework-03, framework-04, framework-05, master-18, master-19, web-06 | — |
| master-24 · master-local-views | TUI05 | framework-16, master-19 | — |
| master-25 · master-local-views | TUI08 → TUI18 → V09 | master-19, web-09 | — |
| master-26 · master-local-views | TUI12 | master-01, master-19 | — |
| master-27 · master-local-views | TUI14 → TUI15 | framework-07, framework-11, master-19 | — |
| master-28 · master-operations | S07 → O24 | framework-16, master-03, scan-07 | — |
| master-29 · master-operations | S09 → S15 | framework-05, master-03, master-18 | O23 |
| master-30 · master-operations | S16 | master-03, master-12 | O23 |
| master-31 · master-verification | V19 → O22 → V24 | framework-02, master-13, master-15, web-12, web-13 | O23 |
| master-32 · master-operations | S17 → V23 | master-17, web-13 | O07, O23, R06 |
| master-33 · master-operations | V21 → O26 → O27 | master-03, master-11, master-12, master-28, master-30 | O07, O23, R06 |
| master-34 · master-documentation | D14 | — | — |
| scan-01 · scan-contract | SC01 | — | — |
| scan-02 · scan-contract | SC02 | — | — |
| scan-03 · scan-contract | SC03 → SC04 | scan-01, scan-02 | — |
| scan-04 · scan-dependencies | SC05 | — | — |
| scan-05 · scan-identity | E16 → S10 | scan-01, scan-03 | — |
| scan-06 · scan-identity | S11 | scan-01, scan-03 | — |
| scan-07 · scan-compatibility | X28 | framework-04, framework-17, scan-01, scan-02 | — |
| web-01 · web-contract | W01 | — | — |
| web-02 · web-public-ui | WEB01 → WEB22 | — | — |
| web-03 · web-public-ui | WEB03 → WEB04 | scan-01, scan-02, scan-03, web-01 | — |
| web-04 · web-public-ui | WEB05 → WEB06 | framework-03, web-01 | — |
| web-05 · web-public-ui | WEB07 → WEB08 → WEB09 | framework-03, web-04 | — |
| web-06 · web-public-ui | WEB10 → WEB11 | framework-04, framework-16, scan-07, web-01 | — |
| web-07 · web-public-ui | WEB12 → D07 | framework-02, framework-07, web-04 | — |
| web-08 · web-public-ui | WEB13 → WEB14 → WEB15 | framework-03, framework-07, framework-11, web-04, web-05 | — |
| web-09 · web-verification | WEB21 → V16 | web-03, web-04 | — |
| web-10 · web-public-ui | WEB02 → WEB23 | master-02, master-03, master-04, master-13 | O07, R06 |
| web-11 · web-metadata-service | A06 | master-02, master-03 | O23 |
| web-12 · web-metadata-service | O08 → O09 | web-11 | O23 |
| web-13 · web-metadata-service | O15 → O16 → O17 → O19 → W02 | framework-02, web-12 | O23 |
| web-14 · web-customer-ui | WEB16 → WEB19 | web-11, web-12, web-13 | O23 |
| web-15 · web-customer-ui | WEB17 → WEB18 → WEB20 | master-12, master-16, scan-06, web-13, web-14 | O23 |

If an approval is absent, leave the affected card waiting and select an independent ready card from the table. The operator must also check consent, the approved workspace and the individual acceptance conditions for pilot, private access, service activation and research work. The schedule never issues those approvals.
