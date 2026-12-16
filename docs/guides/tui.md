# Terminal UI guide

`tokenscope tui` has two modes. **Live** mode runs a campaign and shows results as they arrive.
**Saved** mode displays a campaign file read-only and runs nothing. This guide describes what the
code does today. [FORMAT.md](../../FORMAT.md) defines the files, and the
[component policy](../component-updates.md) pins the Framework contracts used here.

## Live mode

```sh
tokenscope tui --target demo-escrow-vulnerable
```

It starts a campaign on a worker thread using the program directory (`TOKENSCOPE_PROGRAM_DIR`,
else `target/sbf-programs`). It makes no network request and opens no listener.
`--snapshot <screen>` runs the same campaign headlessly and prints one screen.

Side effects happen only on a key:

| Key | Effect |
| --- | --- |
| `c` | Cancel the running campaign. |
| `r` | Re-run the campaign. |
| `t` | Switch between the vulnerable and corrected demo target, then re-run. |
| `x` | Switch between 6 and 13 invariants, then re-run. |
| `e` | Write artifacts to the output directory. Refused until the campaign finishes. |
| `p` or Enter on Corpus | Replay the selected corpus case. |

`c` cancels cooperatively: the scenario in progress finishes and no further one starts. A
cancelled campaign is incomplete, cannot be exported and is never labelled finished. `q` or Ctrl-C
quits, and SIGTERM and SIGHUP also exit and restore the terminal. A new run stops the old one
before its next scenario. The TUI sets no wall-clock, memory or output limit. It accepts at most
10,000 generated scenarios and runs one target at a time.

## Saved mode

```sh
tokenscope tui --import path/to/campaign.json
tokenscope tui --import path/to/campaign.json --snapshot dashboard
```

In a saved view `c` is disabled with the other run keys.

`--import` conflicts with every run option (`--target`, `--seed`, `--count`, `--suite`,
`--no-suite`, `--extended`, `--out`, `--corpus`).

**Trust.** The file is treated as trusted local evidence. It is read, checked and displayed. It is
never executed.

**What is checked before display.** The file must be at most 32 MiB, a schema version 1 campaign,
and valid JSON. Anything else exits with code 2 and prints nothing but the error: a newer or
missing schema version, malformed or empty JSON, an oversized file, an unreadable path, or a
different artifact kind such as a report or redacted report.

**Nothing runs.** No worker starts, no corpus is read, and nothing is written. `r`, `t`, `x`, `e`
and `p` only set a read-only status, and queued commands are refused. Navigation, filtering and
quitting work normally.

### Reading the screens

Every screen is drawn from the Framework VIEW-1 projection of the file, the same data
`tokenscope view` prints. It is not re-derived by running anything.

| Screen | Shows |
| --- | --- |
| Dashboard | Source kind, schema, digest, target and seed. Recorded totals appear beside the run statuses from the shared interpretation. |
| Scenarios | One row per run: status, name, scenario ID, recorded outcome and whether verdicts applied. `/` filters. |
| Execution | The selected run's steps with status, action, compute units, errors, exact value flows, snapshots and logs. |
| Findings | Recorded findings with exact deltas. Severity is advisory. |
| Token | The saved scenario's mint configuration. |
| Invariants | Required properties the file declares and the positions it records, not the live invariant catalog. |
| Corpus | Not available. Replay executes scenarios. |
| Reports | Export is disabled. Names the file's digest and the commands that print reports. |
| Help | Mode, limits and keys. |

### Status words

| Word | Meaning in the file |
| --- | --- |
| held | An applicable check held. |
| untested | No applicable check was recorded, or a call is marked untested. |
| unsupported | The producer marked the operation unsupported. |
| rejected | Execution was rejected. |
| failed | A setup, execution or invariant failure was recorded. |
| succeeded | An instruction succeeded. This is not assurance that a property held. |
| unavailable | The record does not establish a status. |

A field the file cannot establish shows as `unknown`, `missing`, `redacted`, `absent` or
`unavailable`. These are never shown as zero, false or a pass. For example, an archived campaign
whose passing run lacks the applicability flag reads `unavailable`, while its recorded total still
says `passed: 1`.

### Evidence limits

- A held check supports a claim about that file's scope only. It is not a safety score, and a
  finding is not proof of exploitability.
- A file with no required-property declaration supports no coverage or completeness claim. The
  Invariants screen says so.
- Amounts are exact base-10 integers with their unit, including values above 2^53. Nothing is
  rounded.
- Redacted reports and batch results are not campaigns. View them with the command below.

## Other saved artifacts

```sh
tokenscope view <file> --kind campaign|trace|report|redacted-report|batch --format text|json
```

`view` applies the same size and schema checks, exits 0 or 2, and never turns findings into an exit
code. `tokenscope report <campaign-id>` prints a stored campaign's report formats.
