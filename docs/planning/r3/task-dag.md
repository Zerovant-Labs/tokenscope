# Hard prerequisites by destination

## F-M01

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| F02["F02"]
    F01["F01"] -->|FREEZE| F03["F03"]
```

## F-M02

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| F04["F04"]
    F01["F01"] -->|FREEZE| F05["F05"]
    F04["F04"] -->|PRODUCE| F06["F06"]
    F02["F02"] -->|PRODUCE| F07["F07"]
    F05["F05"] -->|PRODUCE| F07["F07"]
    F06["F06"] -->|PRODUCE| F07["F07"]
```

## F-M03

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| F08["F08"]
    F08["F08"] -->|FREEZE| F09["F09"]
    F08["F08"] -->|FREEZE| F10["F10"]
    F08["F08"] -->|FREEZE| F11["F11"]
    F08["F08"] -->|FREEZE| F12["F12"]
    F06["F06"] -->|PRODUCE| F12["F12"]
    F08["F08"] -->|FREEZE| F13["F13"]
    S03["S03"] -->|PRODUCE| F13["F13"]
```

## F-M04

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| F14["F14"]
    F02["F02"] -->|PRODUCE| F15["F15"]
    F14["F14"] -->|FREEZE| F15["F15"]
    F14["F14"] -->|FREEZE| F16["F16"]
    F14["F14"] -->|FREEZE| F17["F17"]
    F08["F08"] -->|FREEZE| F17["F17"]
    F15["F15"] -->|PRODUCE| F18["F18"]
    F16["F16"] -->|PRODUCE| F18["F18"]
    F17["F17"] -->|PRODUCE| F18["F18"]
    F07["F07"] -->|PRODUCE| F18["F18"]
    F03["F03"] -->|PRODUCE| F18["F18"]
```

## F-M05

```mermaid
flowchart LR
    F02["F02"] -->|PRODUCE| F19["F19"]
    F19["F19"] -->|FREEZE| F20["F20"]
    F19["F19"] -->|FREEZE| F21["F21"]
    F04["F04"] -->|PRODUCE| F22["F22"]
    F19["F19"] -->|FREEZE| F22["F22"]
    F20["F20"] -->|PRODUCE| F23["F23"]
    F21["F21"] -->|PRODUCE| F23["F23"]
    F22["F22"] -->|PRODUCE| F23["F23"]
    F07["F07"] -->|PRODUCE| F23["F23"]
```

## F-M06

```mermaid
flowchart LR
    F08["F08"] -->|FREEZE| F24["F24"]
    F24["F24"] -->|FREEZE| F25["F25"]
    F03["F03"] -->|PRODUCE| F25["F25"]
    F24["F24"] -->|FREEZE| P01["P01"]
    P01["P01"] -->|PRODUCE| T01["T01"]
    F17["F17"] -->|PRODUCE| T01["T01"]
    F02["F02"] -->|PRODUCE| T01["T01"]
    F24["F24"] -->|FREEZE| P02["P02"]
    P02["P02"] -->|PRODUCE| T02["T02"]
    F17["F17"] -->|PRODUCE| T02["T02"]
    F02["F02"] -->|PRODUCE| T02["T02"]
    F24["F24"] -->|FREEZE| P03["P03"]
    P03["P03"] -->|PRODUCE| T03["T03"]
    F17["F17"] -->|PRODUCE| T03["T03"]
    F02["F02"] -->|PRODUCE| T03["T03"]
    F24["F24"] -->|FREEZE| P04["P04"]
    P04["P04"] -->|PRODUCE| T04["T04"]
    F17["F17"] -->|PRODUCE| T04["T04"]
    F02["F02"] -->|PRODUCE| T04["T04"]
    F24["F24"] -->|FREEZE| P05["P05"]
    P05["P05"] -->|PRODUCE| T05["T05"]
    F17["F17"] -->|PRODUCE| T05["T05"]
    F02["F02"] -->|PRODUCE| T05["T05"]
    F24["F24"] -->|FREEZE| P06["P06"]
    P06["P06"] -->|PRODUCE| T06["T06"]
    F17["F17"] -->|PRODUCE| T06["T06"]
    F02["F02"] -->|PRODUCE| T06["T06"]
    F24["F24"] -->|FREEZE| P07["P07"]
    P07["P07"] -->|PRODUCE| T07["T07"]
    F17["F17"] -->|PRODUCE| T07["T07"]
    F02["F02"] -->|PRODUCE| T07["T07"]
    F24["F24"] -->|FREEZE| P08["P08"]
    P08["P08"] -->|PRODUCE| T08["T08"]
    F17["F17"] -->|PRODUCE| T08["T08"]
    F02["F02"] -->|PRODUCE| T08["T08"]
    F24["F24"] -->|FREEZE| P09["P09"]
    P09["P09"] -->|PRODUCE| T09["T09"]
    F17["F17"] -->|PRODUCE| T09["T09"]
    F02["F02"] -->|PRODUCE| T09["T09"]
    F24["F24"] -->|FREEZE| P10["P10"]
    P10["P10"] -->|PRODUCE| T10["T10"]
    F17["F17"] -->|PRODUCE| T10["T10"]
    F02["F02"] -->|PRODUCE| T10["T10"]
    F24["F24"] -->|FREEZE| P11["P11"]
    P11["P11"] -->|PRODUCE| T11["T11"]
    F17["F17"] -->|PRODUCE| T11["T11"]
    F02["F02"] -->|PRODUCE| T11["T11"]
    F24["F24"] -->|FREEZE| P12["P12"]
    P12["P12"] -->|PRODUCE| T12["T12"]
    F17["F17"] -->|PRODUCE| T12["T12"]
    F02["F02"] -->|PRODUCE| T12["T12"]
```

## F-M07

```mermaid
flowchart LR
    F03["F03"] -->|PRODUCE| F26["F26"]
    F08["F08"] -->|FREEZE| F26["F26"]
```

## F-M08

```mermaid
flowchart LR
    F07["F07"] -->|PRODUCE| F27["F27"]
    F17["F17"] -->|PRODUCE| F27["F27"]
    F18["F18"] -->|PRODUCE| F27["F27"]
```

## I-M09

```mermaid
flowchart LR
    I01["I01"] -->|FREEZE| I02["I02"]
    M07["M07"] -->|VERIFY| I02["I02"]
```

## M-M01

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| M02["M02"]
    M01["M01"] -->|FREEZE| M02["M02"]
    M01["M01"] -->|FREEZE| M03["M03"]
    F01["F01"] -->|FREEZE| M03["M03"]
    A1["A1"] -->|ADOPT| D1["D1"]
    I01["I01"] -->|FREEZE| D1["D1"]
    M02["M02"] -->|ADOPT| D1["D1"]
    M03["M03"] -->|ADOPT| D1["D1"]
    W01["W01"] -->|ADOPT| D1["D1"]
```

## M-M02

```mermaid
flowchart LR
    M03["M03"] -->|PRODUCE| B2["B2"]
    F01["F01"] -->|FREEZE| B2["B2"]
    A2["A2"] -->|ADOPT| D2["D2"]
    D1["D1"] -->|ADOPT| D2["D2"]
    B2["B2"] -->|ADOPT| D2["D2"]
    C2["C2"] -->|ADOPT| D2["D2"]
```

## M-M03

```mermaid
flowchart LR
    M03["M03"] -->|PRODUCE| B3["B3"]
    F08["F08"] -->|FREEZE| B3["B3"]
    S01["S01"] -->|FREEZE| B3["B3"]
    A3["A3"] -->|ADOPT| D3["D3"]
    D2["D2"] -->|ADOPT| D3["D3"]
    B3["B3"] -->|ADOPT| D3["D3"]
    C3["C3"] -->|ADOPT| D3["D3"]
```

## M-M04

```mermaid
flowchart LR
    M03["M03"] -->|PRODUCE| B4["B4"]
    F14["F14"] -->|FREEZE| B4["B4"]
    A4["A4"] -->|ADOPT| D4["D4"]
    D2["D2"] -->|ADOPT| D4["D4"]
    B4["B4"] -->|ADOPT| D4["D4"]
    C4["C4"] -->|ADOPT| D4["D4"]
```

## M-M05

```mermaid
flowchart LR
    M03["M03"] -->|PRODUCE| B5["B5"]
    F19["F19"] -->|FREEZE| B5["B5"]
    A5["A5"] -->|ADOPT| D5["D5"]
    D2["D2"] -->|ADOPT| D5["D5"]
    B5["B5"] -->|ADOPT| D5["D5"]
    C5["C5"] -->|ADOPT| D5["D5"]
    D3["D3"] -->|ADOPT| D5["D5"]
```

## M-M06

```mermaid
flowchart LR
    M03["M03"] -->|PRODUCE| B6["B6"]
    F24["F24"] -->|FREEZE| B6["B6"]
    A6["A6"] -->|ADOPT| D6["D6"]
    D3["D3"] -->|ADOPT| D6["D6"]
    B6["B6"] -->|ADOPT| D6["D6"]
    C6["C6"] -->|ADOPT| D6["D6"]
    A6_01["A6.01"] -->|ADOPT| D6_01["D6.01"]
    D6["D6"] -->|ADOPT| D6_01["D6.01"]
    A6_02["A6.02"] -->|ADOPT| D6_02["D6.02"]
    D6["D6"] -->|ADOPT| D6_02["D6.02"]
    A6_03["A6.03"] -->|ADOPT| D6_03["D6.03"]
    D6["D6"] -->|ADOPT| D6_03["D6.03"]
    A6_04["A6.04"] -->|ADOPT| D6_04["D6.04"]
    D6["D6"] -->|ADOPT| D6_04["D6.04"]
    A6_05["A6.05"] -->|ADOPT| D6_05["D6.05"]
    D6["D6"] -->|ADOPT| D6_05["D6.05"]
    A6_06["A6.06"] -->|ADOPT| D6_06["D6.06"]
    D6["D6"] -->|ADOPT| D6_06["D6.06"]
    A6_07["A6.07"] -->|ADOPT| D6_07["D6.07"]
    D6["D6"] -->|ADOPT| D6_07["D6.07"]
    A6_08["A6.08"] -->|ADOPT| D6_08["D6.08"]
    D6["D6"] -->|ADOPT| D6_08["D6.08"]
    A6_09["A6.09"] -->|ADOPT| D6_09["D6.09"]
    D6["D6"] -->|ADOPT| D6_09["D6.09"]
    A6_10["A6.10"] -->|ADOPT| D6_10["D6.10"]
    D6["D6"] -->|ADOPT| D6_10["D6.10"]
    A6_11["A6.11"] -->|ADOPT| D6_11["D6.11"]
    D6["D6"] -->|ADOPT| D6_11["D6.11"]
    A6_12["A6.12"] -->|ADOPT| D6_12["D6.12"]
    D6["D6"] -->|ADOPT| D6_12["D6.12"]
```

## M-M07

```mermaid
flowchart LR
    M02["M02"] -->|PRODUCE| M04["M04"]
    M03["M03"] -->|PRODUCE| B7["B7"]
    S09["S09"] -->|FREEZE| B7["B7"]
    A7["A7"] -->|ADOPT| D7["D7"]
    D1["D1"] -->|ADOPT| D7["D7"]
    B7["B7"] -->|ADOPT| D7["D7"]
    C7["C7"] -->|ADOPT| D7["D7"]
    M04["M04"] -->|ADOPT| D7["D7"]
```

## M-M08

```mermaid
flowchart LR
    M02["M02"] -->|PRODUCE| M05["M05"]
    M02["M02"] -->|PRODUCE| M06["M06"]
    M03["M03"] -->|PRODUCE| B8["B8"]
    S11["S11"] -->|FREEZE| B8["B8"]
    A8["A8"] -->|ADOPT| D8["D8"]
    D3["D3"] -->|ADOPT| D8["D8"]
    B8["B8"] -->|ADOPT| D8["D8"]
    C8["C8"] -->|ADOPT| D8["D8"]
    M05["M05"] -->|ADOPT| D8["D8"]
    M06["M06"] -->|ADOPT| D8["D8"]
    W02["W02"] -->|ADOPT| D8["D8"]
    D4["D4"] -->|ADOPT| D8["D8"]
    D7["D7"] -->|ADOPT| D8["D8"]
```

## M-M09

```mermaid
flowchart LR
    D4["D4"] -->|VERIFY| M07["M07"]
    D5["D5"] -->|VERIFY| M07["M07"]
    D6["D6"] -->|VERIFY| M07["M07"]
    D7["D7"] -->|VERIFY| M07["M07"]
    D8["D8"] -->|VERIFY| M07["M07"]
    D6_01["D6.01"] -->|VERIFY| M07["M07"]
    D6_02["D6.02"] -->|VERIFY| M07["M07"]
    D6_03["D6.03"] -->|VERIFY| M07["M07"]
    D6_04["D6.04"] -->|VERIFY| M07["M07"]
    D6_05["D6.05"] -->|VERIFY| M07["M07"]
    D6_06["D6.06"] -->|VERIFY| M07["M07"]
    D6_07["D6.07"] -->|VERIFY| M07["M07"]
    D6_08["D6.08"] -->|VERIFY| M07["M07"]
    D6_09["D6.09"] -->|VERIFY| M07["M07"]
    D6_10["D6.10"] -->|VERIFY| M07["M07"]
    D6_11["D6.11"] -->|VERIFY| M07["M07"]
    D6_12["D6.12"] -->|VERIFY| M07["M07"]
    I02["I02"] -->|VERIFY| M08["M08"]
    M07["M07"] -->|VERIFY| M08["M08"]
```

## S-M01

```mermaid
flowchart LR
    F01["F01"] -->|FREEZE| S01["S01"]
    F02["F02"] -->|ADOPT| A1["A1"]
    F03["F03"] -->|ADOPT| A1["A1"]
    S01["S01"] -->|FREEZE| A1["A1"]
```

## S-M02

```mermaid
flowchart LR
    S01["S01"] -->|FREEZE| S02["S02"]
    F07["F07"] -->|ADOPT| A2["A2"]
    S02["S02"] -->|ADOPT| A2["A2"]
    A1["A1"] -->|ADOPT| A2["A2"]
```

## S-M03

```mermaid
flowchart LR
    S01["S01"] -->|FREEZE| S03["S03"]
    S02["S02"] -->|PRODUCE| S04["S04"]
    S03["S03"] -->|PRODUCE| S04["S04"]
    F08["F08"] -->|FREEZE| S04["S04"]
    F09["F09"] -->|ADOPT| A3["A3"]
    F10["F10"] -->|ADOPT| A3["A3"]
    F11["F11"] -->|ADOPT| A3["A3"]
    F12["F12"] -->|ADOPT| A3["A3"]
    F13["F13"] -->|ADOPT| A3["A3"]
    S03["S03"] -->|ADOPT| A3["A3"]
    S04["S04"] -->|ADOPT| A3["A3"]
    A1["A1"] -->|ADOPT| A3["A3"]
```

## S-M04

```mermaid
flowchart LR
    F18["F18"] -->|ADOPT| A4["A4"]
    A1["A1"] -->|ADOPT| A4["A4"]
```

## S-M05

```mermaid
flowchart LR
    S04["S04"] -->|PRODUCE| S05["S05"]
    F23["F23"] -->|ADOPT| A5["A5"]
    S05["S05"] -->|ADOPT| A5["A5"]
    A1["A1"] -->|ADOPT| A5["A5"]
```

## S-M06

```mermaid
flowchart LR
    F24["F24"] -->|FREEZE| S06["S06"]
    S04["S04"] -->|PRODUCE| S06["S06"]
    F25["F25"] -->|ADOPT| A6["A6"]
    S06["S06"] -->|ADOPT| A6["A6"]
    A1["A1"] -->|ADOPT| A6["A6"]
    A6["A6"] -->|ADOPT| A6_01["A6.01"]
    T01["T01"] -->|ADOPT| A6_01["A6.01"]
    A6["A6"] -->|ADOPT| A6_02["A6.02"]
    T02["T02"] -->|ADOPT| A6_02["A6.02"]
    A6["A6"] -->|ADOPT| A6_03["A6.03"]
    T03["T03"] -->|ADOPT| A6_03["A6.03"]
    A6["A6"] -->|ADOPT| A6_04["A6.04"]
    T04["T04"] -->|ADOPT| A6_04["A6.04"]
    A6["A6"] -->|ADOPT| A6_05["A6.05"]
    T05["T05"] -->|ADOPT| A6_05["A6.05"]
    A6["A6"] -->|ADOPT| A6_06["A6.06"]
    T06["T06"] -->|ADOPT| A6_06["A6.06"]
    A6["A6"] -->|ADOPT| A6_07["A6.07"]
    T07["T07"] -->|ADOPT| A6_07["A6.07"]
    A6["A6"] -->|ADOPT| A6_08["A6.08"]
    T08["T08"] -->|ADOPT| A6_08["A6.08"]
    A6["A6"] -->|ADOPT| A6_09["A6.09"]
    T09["T09"] -->|ADOPT| A6_09["A6.09"]
    A6["A6"] -->|ADOPT| A6_10["A6.10"]
    T10["T10"] -->|ADOPT| A6_10["A6.10"]
    A6["A6"] -->|ADOPT| A6_11["A6.11"]
    T11["T11"] -->|ADOPT| A6_11["A6.11"]
    A6["A6"] -->|ADOPT| A6_12["A6.12"]
    T12["T12"] -->|ADOPT| A6_12["A6.12"]
```

## S-M07

```mermaid
flowchart LR
    S01["S01"] -->|FREEZE| S07["S07"]
    S02["S02"] -->|PRODUCE| S08["S08"]
    S01["S01"] -->|FREEZE| S09["S09"]
    S01["S01"] -->|FREEZE| S10["S10"]
    F26["F26"] -->|ADOPT| A7["A7"]
    S07["S07"] -->|ADOPT| A7["A7"]
    S08["S08"] -->|ADOPT| A7["A7"]
    S09["S09"] -->|FREEZE| A7["A7"]
    S10["S10"] -->|ADOPT| A7["A7"]
    A1["A1"] -->|ADOPT| A7["A7"]
```

## S-M08

```mermaid
flowchart LR
    S02["S02"] -->|PRODUCE| S11["S11"]
    S11["S11"] -->|FREEZE| S12["S12"]
    F27["F27"] -->|ADOPT| A8["A8"]
    S12["S12"] -->|ADOPT| A8["A8"]
    A1["A1"] -->|ADOPT| A8["A8"]
```

## W-M01

```mermaid
flowchart LR
    M01["M01"] -->|FREEZE| W01["W01"]
    F01["F01"] -->|FREEZE| W01["W01"]
```

## W-M02

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C2["C2"]
    F01["F01"] -->|FREEZE| C2["C2"]
```

## W-M03

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C3["C3"]
    F08["F08"] -->|FREEZE| C3["C3"]
    S01["S01"] -->|FREEZE| C3["C3"]
```

## W-M04

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C4["C4"]
    F14["F14"] -->|FREEZE| C4["C4"]
```

## W-M05

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C5["C5"]
    F19["F19"] -->|FREEZE| C5["C5"]
```

## W-M06

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C6["C6"]
    F24["F24"] -->|FREEZE| C6["C6"]
```

## W-M07

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| C7["C7"]
    S09["S09"] -->|FREEZE| C7["C7"]
```

## W-M08

```mermaid
flowchart LR
    W01["W01"] -->|PRODUCE| W02["W02"]
    W01["W01"] -->|PRODUCE| C8["C8"]
    S11["S11"] -->|FREEZE| C8["C8"]
```
