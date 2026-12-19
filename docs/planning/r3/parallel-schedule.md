# Parallel execution

Hard critical path · F01 → F04 → F06 → F07 → F18 → F27 → A8 → D8 → M07 → I02 → M08 (25 weighted units).

All slots are conditional on handoffs and authorization. Columns assign workers left to right. Each wave starts after its predecessors pass. Dash means idle. The graph contains the full ready queue before each batch. Earlier completion permits independent ready work if no locks or shared edits overlap. Each packet supplies the relevant base, owner, branch, checks, outputs and exact handoff.

Prioritize slice 1, then adoption and consumers in 2/3/6, S06, F25, F17 and pack integrations, then other eligible tasks. Within a priority choose longest weighted successor path then task ID. Weights 1/2/3 represent 2–4, 5–9 and 10–18 worker-days respectively. These are relative planning estimates. Runtime compatibility, proof availability, model precision and platform capacity dominate uncertainty.

Scan and Master pin writers are exclusive within their own repository. One terminal, one fixed browser port 41900, one validator ledger slot, one isolated LiteSVM build slot and one private verification slot. Each worker owns a separate checkout, target directory, fixture copy and scratch volume. Obtain loopback ports from the OS, verify process ownership on cleanup and reduce concurrency when CPU, RAM or disk is insufficient. Shared register, schema, manifest, README, release and module registration edits occur in serial integration slots, followed by exact-tree checks.

## 2 workers

| Wave | W1 | W2 | Locks | Newly unblocked next |
| --- | --- | --- | --- | --- |
| 1 | [F01](worker-packets/F-M01/F01.md) | [M01](worker-packets/M-M01/M01.md) | — | F02, F03, F04, F05, F08, F14, M02, M03, S01, W01 |
| 2 | [F02](worker-packets/F-M01/F02.md) | [F03](worker-packets/F-M01/F03.md) | — | F19 |
| 3 | [M02](worker-packets/M-M01/M02.md) | [S01](worker-packets/S-M01/S01.md) | — | A1, M04, M05, M06, S02, S03, S07, S09, S10 |
| 4 | [M03](worker-packets/M-M01/M03.md) | [W01](worker-packets/W-M01/W01.md) | browser, tty | B2, C2, W02 |
| 5 | [A1](worker-packets/S-M01/A1.md) | [I01](worker-packets/I-M01/I01.md) | private, scan | D1 |
| 6 | [D1](worker-packets/M-M01/D1.md) | [B2](worker-packets/M-M02/B2.md) | browser, master, tty, validator | — |
| 7 | [C2](worker-packets/W-M02/C2.md) | [F04](worker-packets/F-M02/F04.md) | browser, lite | F06 |
| 8 | [F05](worker-packets/F-M02/F05.md) | [F06](worker-packets/F-M02/F06.md) | validator | F07 |
| 9 | [F14](worker-packets/F-M04/F14.md) | [F08](worker-packets/F-M03/F08.md) | — | B3, B4, C3, C4, F09, F10, F11, F12, F15, F16, F17, F24, F26 |
| 10 | [F17](worker-packets/F-M04/F17.md) | [B3](worker-packets/M-M03/B3.md) | tty | — |
| 11 | [C3](worker-packets/W-M03/C3.md) | [F07](worker-packets/F-M02/F07.md) | browser, validator | — |
| 12 | [F15](worker-packets/F-M04/F15.md) | [F16](worker-packets/F-M04/F16.md) | — | F18 |
| 13 | [F19](worker-packets/F-M05/F19.md) | [S02](worker-packets/S-M02/S02.md) | — | A2, B5, C5, F20, F21, F22, S08, S11 |
| 14 | [A2](worker-packets/S-M02/A2.md) | [S03](worker-packets/S-M03/S03.md) | scan | D2, F13, S04 |
| 15 | [D2](worker-packets/M-M02/D2.md) | [F24](worker-packets/F-M06/F24.md) | browser, master, validator | B6, C6, F25, P01, P02, P03, P04, P05, P06, P07, P08, P09, P10, P11, P12 |
| 16 | [F25](worker-packets/F-M06/F25.md) | [B6](worker-packets/M-M06/B6.md) | tty | — |
| 17 | [C6](worker-packets/W-M06/C6.md) | [F09](worker-packets/F-M03/F09.md) | browser | — |
| 18 | [F10](worker-packets/F-M03/F10.md) | [F11](worker-packets/F-M03/F11.md) | — | — |
| 19 | [F12](worker-packets/F-M03/F12.md) | [F13](worker-packets/F-M03/F13.md) | — | — |
| 20 | [F18](worker-packets/F-M04/F18.md) | [F22](worker-packets/F-M05/F22.md) | lite, validator | A4, F27 |
| 21 | [S04](worker-packets/S-M03/S04.md) | [F20](worker-packets/F-M05/F20.md) | — | A3, S05, S06 |
| 22 | [A3](worker-packets/S-M03/A3.md) | [S06](worker-packets/S-M06/S06.md) | scan | A6, D3 |
| 23 | [D3](worker-packets/M-M03/D3.md) | [A6](worker-packets/S-M06/A6.md) | browser, master, scan, validator | D6 |
| 24 | [D6](worker-packets/M-M06/D6.md) | [F21](worker-packets/F-M05/F21.md) | browser, master, validator | F23 |
| 25 | [F26](worker-packets/F-M07/F26.md) | [M04](worker-packets/M-M07/M04.md) | — | — |
| 26 | [P01](worker-packets/F-M06/P01.md) | [P02](worker-packets/F-M06/P02.md) | — | T01, T02 |
| 27 | [T01](worker-packets/F-M06/T01.md) | [T02](worker-packets/F-M06/T02.md) | — | A6.01, A6.02 |
| 28 | [A6.01](worker-packets/S-M06/A6.01.md) | [P03](worker-packets/F-M06/P03.md) | scan | D6.01, T03 |
| 29 | [T03](worker-packets/F-M06/T03.md) | [A6.02](worker-packets/S-M06/A6.02.md) | scan | A6.03, D6.02 |
| 30 | [A6.03](worker-packets/S-M06/A6.03.md) | [D6.01](worker-packets/M-M06/D6.01.md) | browser, master, scan | D6.03 |
| 31 | [D6.02](worker-packets/M-M06/D6.02.md) | [P04](worker-packets/F-M06/P04.md) | browser, master | T04 |
| 32 | [T04](worker-packets/F-M06/T04.md) | [D6.03](worker-packets/M-M06/D6.03.md) | browser, master | A6.04 |
| 33 | [A6.04](worker-packets/S-M06/A6.04.md) | [P05](worker-packets/F-M06/P05.md) | scan | D6.04, T05 |
| 34 | [T05](worker-packets/F-M06/T05.md) | [D6.04](worker-packets/M-M06/D6.04.md) | browser, master | A6.05 |
| 35 | [A6.05](worker-packets/S-M06/A6.05.md) | [P06](worker-packets/F-M06/P06.md) | scan | D6.05, T06 |
| 36 | [T06](worker-packets/F-M06/T06.md) | [D6.05](worker-packets/M-M06/D6.05.md) | browser, master | A6.06 |
| 37 | [A6.06](worker-packets/S-M06/A6.06.md) | [P07](worker-packets/F-M06/P07.md) | scan | D6.06, T07 |
| 38 | [T07](worker-packets/F-M06/T07.md) | [D6.06](worker-packets/M-M06/D6.06.md) | browser, master | A6.07 |
| 39 | [A6.07](worker-packets/S-M06/A6.07.md) | [P08](worker-packets/F-M06/P08.md) | scan | D6.07, T08 |
| 40 | [T08](worker-packets/F-M06/T08.md) | [D6.07](worker-packets/M-M06/D6.07.md) | browser, master | A6.08 |
| 41 | [A6.08](worker-packets/S-M06/A6.08.md) | [P09](worker-packets/F-M06/P09.md) | scan | D6.08, T09 |
| 42 | [T09](worker-packets/F-M06/T09.md) | [D6.08](worker-packets/M-M06/D6.08.md) | browser, master | A6.09 |
| 43 | [A6.09](worker-packets/S-M06/A6.09.md) | [P10](worker-packets/F-M06/P10.md) | scan | D6.09, T10 |
| 44 | [T10](worker-packets/F-M06/T10.md) | [D6.09](worker-packets/M-M06/D6.09.md) | browser, master | A6.10 |
| 45 | [A6.10](worker-packets/S-M06/A6.10.md) | [P11](worker-packets/F-M06/P11.md) | scan | D6.10, T11 |
| 46 | [T11](worker-packets/F-M06/T11.md) | [D6.10](worker-packets/M-M06/D6.10.md) | browser, master | A6.11 |
| 47 | [A6.11](worker-packets/S-M06/A6.11.md) | [P12](worker-packets/F-M06/P12.md) | scan | D6.11, T12 |
| 48 | [T12](worker-packets/F-M06/T12.md) | [D6.11](worker-packets/M-M06/D6.11.md) | browser, master | A6.12 |
| 49 | [A6.12](worker-packets/S-M06/A6.12.md) | [S07](worker-packets/S-M07/S07.md) | scan | D6.12 |
| 50 | [D6.12](worker-packets/M-M06/D6.12.md) | [S08](worker-packets/S-M07/S08.md) | browser, master | — |
| 51 | [S09](worker-packets/S-M07/S09.md) | [S10](worker-packets/S-M07/S10.md) | — | A7, B7, C7 |
| 52 | [S11](worker-packets/S-M08/S11.md) | [A4](worker-packets/S-M04/A4.md) | scan | B8, C8, S12 |
| 53 | [A7](worker-packets/S-M07/A7.md) | [B4](worker-packets/M-M04/B4.md) | scan, tty | — |
| 54 | [B7](worker-packets/M-M07/B7.md) | [C4](worker-packets/W-M04/C4.md) | browser, tty | D4 |
| 55 | [C7](worker-packets/W-M07/C7.md) | [F23](worker-packets/F-M05/F23.md) | browser, validator | D7 |
| 56 | [F27](worker-packets/F-M08/F27.md) | [M05](worker-packets/M-M08/M05.md) | validator | — |
| 57 | [S05](worker-packets/S-M05/S05.md) | [S12](worker-packets/S-M08/S12.md) | — | A5, A8 |
| 58 | [D4](worker-packets/M-M04/D4.md) | [M06](worker-packets/M-M08/M06.md) | browser, master, validator | — |
| 59 | [D7](worker-packets/M-M07/D7.md) | [A5](worker-packets/S-M05/A5.md) | browser, master, scan, validator | — |
| 60 | [W02](worker-packets/W-M08/W02.md) | [A8](worker-packets/S-M08/A8.md) | browser, scan | — |
| 61 | [B5](worker-packets/M-M05/B5.md) | [C5](worker-packets/W-M05/C5.md) | browser, tty | D5 |
| 62 | [B8](worker-packets/M-M08/B8.md) | [C8](worker-packets/W-M08/C8.md) | browser, tty | D8 |
| 63 | [D5](worker-packets/M-M05/D5.md) | — | browser, master, validator | — |
| 64 | [D8](worker-packets/M-M08/D8.md) | — | browser, master, validator | M07 |
| 65 | [M07](worker-packets/M-M09/M07.md) | — | browser, master, validator | I02 |
| 66 | [I02](worker-packets/I-M09/I02.md) | — | browser, private, validator | M08 |
| 67 | [M08](worker-packets/M-M09/M08.md) | — | — | — |


## 3 workers

| Wave | W1 | W2 | W3 | Locks | Newly unblocked next |
| --- | --- | --- | --- | --- | --- |
| 1 | [F01](worker-packets/F-M01/F01.md) | [M01](worker-packets/M-M01/M01.md) | [I01](worker-packets/I-M01/I01.md) | private | F02, F03, F04, F05, F08, F14, M02, M03, S01, W01 |
| 2 | [F02](worker-packets/F-M01/F02.md) | [F03](worker-packets/F-M01/F03.md) | [M02](worker-packets/M-M01/M02.md) | — | F19, M04, M05, M06 |
| 3 | [S01](worker-packets/S-M01/S01.md) | [M03](worker-packets/M-M01/M03.md) | [W01](worker-packets/W-M01/W01.md) | browser, tty | A1, B2, C2, S02, S03, S07, S09, S10, W02 |
| 4 | [A1](worker-packets/S-M01/A1.md) | [B2](worker-packets/M-M02/B2.md) | [C2](worker-packets/W-M02/C2.md) | browser, scan, tty | D1 |
| 5 | [D1](worker-packets/M-M01/D1.md) | [F04](worker-packets/F-M02/F04.md) | [F14](worker-packets/F-M04/F14.md) | browser, lite, master, validator | B4, C4, F06, F15, F16 |
| 6 | [F05](worker-packets/F-M02/F05.md) | [F06](worker-packets/F-M02/F06.md) | [F08](worker-packets/F-M03/F08.md) | validator | B3, C3, F07, F09, F10, F11, F12, F17, F24, F26 |
| 7 | [F17](worker-packets/F-M04/F17.md) | [B3](worker-packets/M-M03/B3.md) | [C3](worker-packets/W-M03/C3.md) | browser, tty | — |
| 8 | [F07](worker-packets/F-M02/F07.md) | [F15](worker-packets/F-M04/F15.md) | [F16](worker-packets/F-M04/F16.md) | validator | F18 |
| 9 | [F19](worker-packets/F-M05/F19.md) | [S02](worker-packets/S-M02/S02.md) | [S03](worker-packets/S-M03/S03.md) | — | A2, B5, C5, F13, F20, F21, F22, S04, S08, S11 |
| 10 | [A2](worker-packets/S-M02/A2.md) | [F24](worker-packets/F-M06/F24.md) | [F09](worker-packets/F-M03/F09.md) | scan | B6, C6, D2, F25, P01, P02, P03, P04, P05, P06, P07, P08, P09, P10, P11, P12 |
| 11 | [D2](worker-packets/M-M02/D2.md) | [F25](worker-packets/F-M06/F25.md) | [B6](worker-packets/M-M06/B6.md) | browser, master, tty, validator | — |
| 12 | [C6](worker-packets/W-M06/C6.md) | [F10](worker-packets/F-M03/F10.md) | [F11](worker-packets/F-M03/F11.md) | browser | — |
| 13 | [F12](worker-packets/F-M03/F12.md) | [F13](worker-packets/F-M03/F13.md) | [F18](worker-packets/F-M04/F18.md) | validator | A4, F27 |
| 14 | [F22](worker-packets/F-M05/F22.md) | [S04](worker-packets/S-M03/S04.md) | [F20](worker-packets/F-M05/F20.md) | lite | A3, S05, S06 |
| 15 | [A3](worker-packets/S-M03/A3.md) | [S06](worker-packets/S-M06/S06.md) | [F21](worker-packets/F-M05/F21.md) | scan | A6, D3, F23 |
| 16 | [D3](worker-packets/M-M03/D3.md) | [A6](worker-packets/S-M06/A6.md) | [F26](worker-packets/F-M07/F26.md) | browser, master, scan, validator | D6 |
| 17 | [D6](worker-packets/M-M06/D6.md) | [M04](worker-packets/M-M07/M04.md) | [P01](worker-packets/F-M06/P01.md) | browser, master, validator | T01 |
| 18 | [T01](worker-packets/F-M06/T01.md) | [P02](worker-packets/F-M06/P02.md) | [P03](worker-packets/F-M06/P03.md) | — | A6.01, T02, T03 |
| 19 | [T02](worker-packets/F-M06/T02.md) | [T03](worker-packets/F-M06/T03.md) | [A6.01](worker-packets/S-M06/A6.01.md) | scan | A6.02, A6.03, D6.01 |
| 20 | [A6.02](worker-packets/S-M06/A6.02.md) | [D6.01](worker-packets/M-M06/D6.01.md) | [P04](worker-packets/F-M06/P04.md) | browser, master, scan | D6.02, T04 |
| 21 | [T04](worker-packets/F-M06/T04.md) | [A6.03](worker-packets/S-M06/A6.03.md) | [D6.02](worker-packets/M-M06/D6.02.md) | browser, master, scan | A6.04, D6.03 |
| 22 | [A6.04](worker-packets/S-M06/A6.04.md) | [D6.03](worker-packets/M-M06/D6.03.md) | [P05](worker-packets/F-M06/P05.md) | browser, master, scan | D6.04, T05 |
| 23 | [T05](worker-packets/F-M06/T05.md) | [D6.04](worker-packets/M-M06/D6.04.md) | [P06](worker-packets/F-M06/P06.md) | browser, master | A6.05, T06 |
| 24 | [T06](worker-packets/F-M06/T06.md) | [A6.05](worker-packets/S-M06/A6.05.md) | [P07](worker-packets/F-M06/P07.md) | scan | A6.06, D6.05, T07 |
| 25 | [T07](worker-packets/F-M06/T07.md) | [A6.06](worker-packets/S-M06/A6.06.md) | [D6.05](worker-packets/M-M06/D6.05.md) | browser, master, scan | A6.07, D6.06 |
| 26 | [A6.07](worker-packets/S-M06/A6.07.md) | [D6.06](worker-packets/M-M06/D6.06.md) | [P08](worker-packets/F-M06/P08.md) | browser, master, scan | D6.07, T08 |
| 27 | [T08](worker-packets/F-M06/T08.md) | [D6.07](worker-packets/M-M06/D6.07.md) | [P09](worker-packets/F-M06/P09.md) | browser, master | A6.08, T09 |
| 28 | [T09](worker-packets/F-M06/T09.md) | [A6.08](worker-packets/S-M06/A6.08.md) | [P10](worker-packets/F-M06/P10.md) | scan | A6.09, D6.08, T10 |
| 29 | [T10](worker-packets/F-M06/T10.md) | [A6.09](worker-packets/S-M06/A6.09.md) | [D6.08](worker-packets/M-M06/D6.08.md) | browser, master, scan | A6.10, D6.09 |
| 30 | [A6.10](worker-packets/S-M06/A6.10.md) | [D6.09](worker-packets/M-M06/D6.09.md) | [P11](worker-packets/F-M06/P11.md) | browser, master, scan | D6.10, T11 |
| 31 | [T11](worker-packets/F-M06/T11.md) | [D6.10](worker-packets/M-M06/D6.10.md) | [P12](worker-packets/F-M06/P12.md) | browser, master | A6.11, T12 |
| 32 | [T12](worker-packets/F-M06/T12.md) | [A6.11](worker-packets/S-M06/A6.11.md) | [S07](worker-packets/S-M07/S07.md) | scan | A6.12, D6.11 |
| 33 | [A6.12](worker-packets/S-M06/A6.12.md) | [D6.11](worker-packets/M-M06/D6.11.md) | [S08](worker-packets/S-M07/S08.md) | browser, master, scan | D6.12 |
| 34 | [D6.12](worker-packets/M-M06/D6.12.md) | [S09](worker-packets/S-M07/S09.md) | [S10](worker-packets/S-M07/S10.md) | browser, master | A7, B7, C7 |
| 35 | [S11](worker-packets/S-M08/S11.md) | [A4](worker-packets/S-M04/A4.md) | [B4](worker-packets/M-M04/B4.md) | scan, tty | B8, C8, S12 |
| 36 | [A7](worker-packets/S-M07/A7.md) | [B7](worker-packets/M-M07/B7.md) | [C4](worker-packets/W-M04/C4.md) | browser, scan, tty | D4 |
| 37 | [C7](worker-packets/W-M07/C7.md) | [F23](worker-packets/F-M05/F23.md) | [M05](worker-packets/M-M08/M05.md) | browser, validator | D7 |
| 38 | [F27](worker-packets/F-M08/F27.md) | [S05](worker-packets/S-M05/S05.md) | [S12](worker-packets/S-M08/S12.md) | validator | A5, A8 |
| 39 | [D4](worker-packets/M-M04/D4.md) | [M06](worker-packets/M-M08/M06.md) | [A5](worker-packets/S-M05/A5.md) | browser, master, scan, validator | — |
| 40 | [D7](worker-packets/M-M07/D7.md) | [A8](worker-packets/S-M08/A8.md) | [B5](worker-packets/M-M05/B5.md) | browser, master, scan, tty, validator | — |
| 41 | [W02](worker-packets/W-M08/W02.md) | [B8](worker-packets/M-M08/B8.md) | — | browser, tty | — |
| 42 | [C5](worker-packets/W-M05/C5.md) | — | — | browser | D5 |
| 43 | [C8](worker-packets/W-M08/C8.md) | — | — | browser | D8 |
| 44 | [D5](worker-packets/M-M05/D5.md) | — | — | browser, master, validator | — |
| 45 | [D8](worker-packets/M-M08/D8.md) | — | — | browser, master, validator | M07 |
| 46 | [M07](worker-packets/M-M09/M07.md) | — | — | browser, master, validator | I02 |
| 47 | [I02](worker-packets/I-M09/I02.md) | — | — | browser, private, validator | M08 |
| 48 | [M08](worker-packets/M-M09/M08.md) | — | — | — | — |


## 8 workers

| Wave | W1 | W2 | W3 | W4 | W5 | W6 | W7 | W8 | Locks | Newly unblocked next |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | [F01](worker-packets/F-M01/F01.md) | [M01](worker-packets/M-M01/M01.md) | [I01](worker-packets/I-M01/I01.md) | — | — | — | — | — | private | F02, F03, F04, F05, F08, F14, M02, M03, S01, W01 |
| 2 | [F02](worker-packets/F-M01/F02.md) | [F03](worker-packets/F-M01/F03.md) | [M02](worker-packets/M-M01/M02.md) | [S01](worker-packets/S-M01/S01.md) | [M03](worker-packets/M-M01/M03.md) | [W01](worker-packets/W-M01/W01.md) | [F04](worker-packets/F-M02/F04.md) | [F05](worker-packets/F-M02/F05.md) | browser, lite, tty, validator | A1, B2, C2, F06, F19, M04, M05, M06, S02, S03, S07, S09, S10, W02 |
| 3 | [A1](worker-packets/S-M01/A1.md) | [B2](worker-packets/M-M02/B2.md) | [C2](worker-packets/W-M02/C2.md) | [F06](worker-packets/F-M02/F06.md) | [F14](worker-packets/F-M04/F14.md) | [F08](worker-packets/F-M03/F08.md) | [F19](worker-packets/F-M05/F19.md) | [S02](worker-packets/S-M02/S02.md) | browser, scan, tty | B3, B4, B5, C3, C4, C5, D1, F07, F09, F10, F11, F12, F15, F16, F17, F20, F21, F22, F24, F26, S08, S11 |
| 4 | [D1](worker-packets/M-M01/D1.md) | [F17](worker-packets/F-M04/F17.md) | [B3](worker-packets/M-M03/B3.md) | [F15](worker-packets/F-M04/F15.md) | [F16](worker-packets/F-M04/F16.md) | [S03](worker-packets/S-M03/S03.md) | [F24](worker-packets/F-M06/F24.md) | [F09](worker-packets/F-M03/F09.md) | browser, master, tty, validator | B6, C6, F13, F25, P01, P02, P03, P04, P05, P06, P07, P08, P09, P10, P11, P12, S04 |
| 5 | [C3](worker-packets/W-M03/C3.md) | [F25](worker-packets/F-M06/F25.md) | [B6](worker-packets/M-M06/B6.md) | [F07](worker-packets/F-M02/F07.md) | [F10](worker-packets/F-M03/F10.md) | [F11](worker-packets/F-M03/F11.md) | [F12](worker-packets/F-M03/F12.md) | [F13](worker-packets/F-M03/F13.md) | browser, tty, validator | A2, F18 |
| 6 | [A2](worker-packets/S-M02/A2.md) | [C6](worker-packets/W-M06/C6.md) | [F18](worker-packets/F-M04/F18.md) | [F22](worker-packets/F-M05/F22.md) | [S04](worker-packets/S-M03/S04.md) | [F20](worker-packets/F-M05/F20.md) | [F21](worker-packets/F-M05/F21.md) | [F26](worker-packets/F-M07/F26.md) | browser, lite, scan, validator | A3, A4, D2, F23, F27, S05, S06 |
| 7 | [D2](worker-packets/M-M02/D2.md) | [A3](worker-packets/S-M03/A3.md) | [S06](worker-packets/S-M06/S06.md) | [M04](worker-packets/M-M07/M04.md) | [P01](worker-packets/F-M06/P01.md) | [P02](worker-packets/F-M06/P02.md) | [P03](worker-packets/F-M06/P03.md) | [P04](worker-packets/F-M06/P04.md) | browser, master, scan, validator | A6, D3, T01, T02, T03, T04 |
| 8 | [D3](worker-packets/M-M03/D3.md) | [T01](worker-packets/F-M06/T01.md) | [T02](worker-packets/F-M06/T02.md) | [T03](worker-packets/F-M06/T03.md) | [T04](worker-packets/F-M06/T04.md) | [A6](worker-packets/S-M06/A6.md) | [P05](worker-packets/F-M06/P05.md) | [P06](worker-packets/F-M06/P06.md) | browser, master, scan, validator | A6.01, A6.02, A6.03, A6.04, D6, T05, T06 |
| 9 | [T05](worker-packets/F-M06/T05.md) | [T06](worker-packets/F-M06/T06.md) | [D6](worker-packets/M-M06/D6.md) | [A6.01](worker-packets/S-M06/A6.01.md) | [P07](worker-packets/F-M06/P07.md) | [P08](worker-packets/F-M06/P08.md) | [P09](worker-packets/F-M06/P09.md) | [P10](worker-packets/F-M06/P10.md) | browser, master, scan, validator | A6.05, A6.06, D6.01, T07, T08, T09, T10 |
| 10 | [T07](worker-packets/F-M06/T07.md) | [T08](worker-packets/F-M06/T08.md) | [T09](worker-packets/F-M06/T09.md) | [T10](worker-packets/F-M06/T10.md) | [A6.02](worker-packets/S-M06/A6.02.md) | [D6.01](worker-packets/M-M06/D6.01.md) | [P11](worker-packets/F-M06/P11.md) | [P12](worker-packets/F-M06/P12.md) | browser, master, scan | A6.07, A6.08, A6.09, A6.10, D6.02, T11, T12 |
| 11 | [T11](worker-packets/F-M06/T11.md) | [T12](worker-packets/F-M06/T12.md) | [A6.03](worker-packets/S-M06/A6.03.md) | [D6.02](worker-packets/M-M06/D6.02.md) | [S07](worker-packets/S-M07/S07.md) | [S08](worker-packets/S-M07/S08.md) | [S09](worker-packets/S-M07/S09.md) | [S10](worker-packets/S-M07/S10.md) | browser, master, scan | A6.11, A6.12, A7, B7, C7, D6.03 |
| 12 | [A6.04](worker-packets/S-M06/A6.04.md) | [D6.03](worker-packets/M-M06/D6.03.md) | [S11](worker-packets/S-M08/S11.md) | [B4](worker-packets/M-M04/B4.md) | [F23](worker-packets/F-M05/F23.md) | [M05](worker-packets/M-M08/M05.md) | [S05](worker-packets/S-M05/S05.md) | [M06](worker-packets/M-M08/M06.md) | browser, master, scan, tty, validator | A5, B8, C8, D6.04, S12 |
| 13 | [A6.05](worker-packets/S-M06/A6.05.md) | [D6.04](worker-packets/M-M06/D6.04.md) | [B7](worker-packets/M-M07/B7.md) | [F27](worker-packets/F-M08/F27.md) | [S12](worker-packets/S-M08/S12.md) | — | — | — | browser, master, scan, tty, validator | A8, D6.05 |
| 14 | [A6.06](worker-packets/S-M06/A6.06.md) | [D6.05](worker-packets/M-M06/D6.05.md) | [B5](worker-packets/M-M05/B5.md) | — | — | — | — | — | browser, master, scan, tty | D6.06 |
| 15 | [A6.07](worker-packets/S-M06/A6.07.md) | [D6.06](worker-packets/M-M06/D6.06.md) | [B8](worker-packets/M-M08/B8.md) | — | — | — | — | — | browser, master, scan, tty | D6.07 |
| 16 | [A6.08](worker-packets/S-M06/A6.08.md) | [D6.07](worker-packets/M-M06/D6.07.md) | — | — | — | — | — | — | browser, master, scan | D6.08 |
| 17 | [A6.09](worker-packets/S-M06/A6.09.md) | [D6.08](worker-packets/M-M06/D6.08.md) | — | — | — | — | — | — | browser, master, scan | D6.09 |
| 18 | [A6.10](worker-packets/S-M06/A6.10.md) | [D6.09](worker-packets/M-M06/D6.09.md) | — | — | — | — | — | — | browser, master, scan | D6.10 |
| 19 | [A6.11](worker-packets/S-M06/A6.11.md) | [D6.10](worker-packets/M-M06/D6.10.md) | — | — | — | — | — | — | browser, master, scan | D6.11 |
| 20 | [A6.12](worker-packets/S-M06/A6.12.md) | [D6.11](worker-packets/M-M06/D6.11.md) | — | — | — | — | — | — | browser, master, scan | D6.12 |
| 21 | [D6.12](worker-packets/M-M06/D6.12.md) | [A4](worker-packets/S-M04/A4.md) | — | — | — | — | — | — | browser, master, scan | — |
| 22 | [A7](worker-packets/S-M07/A7.md) | [C4](worker-packets/W-M04/C4.md) | — | — | — | — | — | — | browser, scan | D4 |
| 23 | [C7](worker-packets/W-M07/C7.md) | [A5](worker-packets/S-M05/A5.md) | — | — | — | — | — | — | browser, scan | D7 |
| 24 | [D4](worker-packets/M-M04/D4.md) | [A8](worker-packets/S-M08/A8.md) | — | — | — | — | — | — | browser, master, scan, validator | — |
| 25 | [D7](worker-packets/M-M07/D7.md) | — | — | — | — | — | — | — | browser, master, validator | — |
| 26 | [W02](worker-packets/W-M08/W02.md) | — | — | — | — | — | — | — | browser | — |
| 27 | [C5](worker-packets/W-M05/C5.md) | — | — | — | — | — | — | — | browser | D5 |
| 28 | [C8](worker-packets/W-M08/C8.md) | — | — | — | — | — | — | — | browser | D8 |
| 29 | [D5](worker-packets/M-M05/D5.md) | — | — | — | — | — | — | — | browser, master, validator | — |
| 30 | [D8](worker-packets/M-M08/D8.md) | — | — | — | — | — | — | — | browser, master, validator | M07 |
| 31 | [M07](worker-packets/M-M09/M07.md) | — | — | — | — | — | — | — | browser, master, validator | I02 |
| 32 | [I02](worker-packets/I-M09/I02.md) | — | — | — | — | — | — | — | browser, private, validator | M08 |
| 33 | [M08](worker-packets/M-M09/M08.md) | — | — | — | — | — | — | — | — | — |
