# TUI12 · Local generic target configuration in the terminal UI

**Status: design for owner review. Nothing here is implemented or enabled.** Approving this
document approves the design only. Enabling the operation needs a separate, explicit approval.

Planning revision TS-R2-7CB93BB6-P01. Product base `dcc1f5ad90a2cc8cfd9965a2a7626e449bd3fc60`,
Framework `df4d6e09471a72a64b0621bd55d1bf4a126cff58`.

## Problem

The CLI runs a developer's generic SBF spec (`run --spec`, `sbf-run --spec`, `inspect --spec`).
The terminal UI runs only the two built-in escrow targets. TUI12 asks for local configuration
parity, reusing the CLI and engine contracts, with imported artifacts staying read-only.

## Facts that shape the design

| Fact at the pinned revision | Consequence |
| --- | --- |
| A spec names `elf_path` and `extra_programs[].elf_path`, read with `std::fs::read`, with no size limit | Choosing a spec chooses which local files are read and which bytecode runs |
| Deploying runs the target's `setup_calls` | Deploying is execution. There is no "load without running" |
| Programs are read again at each deployment | A digest shown before a run does not bind what later runs |
| Execution is in-process, with a per-instruction compute budget and no wall-clock or memory limit | No isolation. A hostile program or spec can exhaust the host |
| Deployment limits: 256 accounts, 64 mints, 32 extra programs, 256 setup calls, 32 MiB account data | Reuse them. Do not invent a second set |
| The spec types accept unknown JSON fields | A misspelled field is silently ignored |
| `campaign.json` records ELF, scenario, adapter configuration and lock digests | Identity can be checked after a run without a format change |

## Decision proposed

One new, explicit, command-line entry point:

```sh
tokenscope tui --spec <spec.json>
```

A spec is accepted **only** from this argument. Never from an imported artifact, a saved
campaign, a corpus case's `target_spec`, a recorded path or command, an environment variable or a
key press inside a read-only view. `--spec` conflicts with `--import` and `--compare`.

### Flow

| State | What happens | Executes? |
| --- | --- | --- |
| Load | Read the spec (32 MiB limit), parse, apply the CLI's target-name rules and the deployment limits | No |
| Stage | Read each program once, copy it into a private temporary directory (mode 0700), hash the copy, point the in-memory spec at the copies | No |
| Preview | Show the spec digest, each program's source path, size and SHA-256, accounts, mints, setup calls, calls, checks, resource limits and the trust warning | No |
| Confirm | The developer types the target ID. Escape or `q` leaves without running | No |
| Run | The existing worker runs the spec's scenario, with TUI13 cancellation | **Yes** |
| Result | Compare the recorded ELF digests with the previewed ones. On a mismatch, discard the result and say so | No |

`--snapshot` is refused with `--spec`: a headless run would skip the confirmation. A developer who
wants a headless run already has `tokenscope run --spec`.

Re-run (`r`) repeats the staged bytes without reading the source files again. A changed spec or
program needs a new invocation and a new preview. The `t` and `x` keys follow what the CLI allows
for a generic target; `t` (demo target toggle) is disabled.

## Trust boundary

- **Trusted:** the developer, the local machine, the files named on the command line.
- **Untrusted:** every imported artifact, and every string from a spec, program log or error, which
  is drawn with the existing control-character escaping.
- **The spec is developer code, not data.** The preview says that it runs bytecode in this process
  with this user's memory and no sandbox, and that third-party programs belong in a disposable
  environment with no secrets, as the assessment methodology requires.
- No network request, listener, RPC read or live-cluster transaction is added. `serve` and the
  Web are unaffected.

## Validation

Reject before preview, with exit code 2 and nothing run:

1. Spec unreadable, over 32 MiB, not valid JSON, or a reserved or duplicate target ID.
2. Any deployment limit exceeded, or an invalid scenario.
3. A program path that is not a regular file, or is larger than a fixed cap
   (**proposed: 16 MiB**; owner to confirm).
4. Unknown fields, reported as a list in the preview. **Open:** refuse them instead?

Path resolution stays as the CLI does it today, relative to the working directory, and the preview
prints the resolved absolute path of every file. **Open:** resolve relative to the spec file
instead? That would differ from the CLI.

## Artifact identity

Before running: spec SHA-256, each program SHA-256, build lock digest, TokenScope version.
After running: the campaign's own provenance, which must match. Exports use the TUI's existing
rule and never overwrite. The export records digests, not source paths.

## Read-only import guarantees (unchanged, and to be re-proved)

1. Opening, comparing, navigating or filtering an imported artifact starts no run, deploys
   nothing, reads no spec or program and writes nothing.
2. No field of an imported artifact can populate `--spec` or start the flow.
3. `App::from_saved` and `App::from_comparison` have no path to the staging or run states.
4. `driver::execute` keeps refusing every command in a read-only view.

## Tests required before enabling

- Every rejection above exits 2 with nothing staged, run or written.
- No execution before confirmation: a spec whose setup call would fail produces no execution
  error at preview, and leaving the preview leaves no trace.
- Changing a source program after staging does not change what runs.
- A digest mismatch discards the result.
- Imported artifacts that carry spec paths and commands trigger nothing (owned fixtures).
- The staging directory is removed on quit, error, panic, SIGTERM and SIGHUP, checked with the
  terminal-restoration script.
- Owned share-ledger fixtures give the same campaign ID and outcomes as `tokenscope run --spec`.

## File claims this would need

The TUI12 card claims `app.rs`, `driver.rs`, `ui.rs` and `tests/tui.rs`. The design also needs:

- `crates/tokenscope-cli/src/{lib.rs,commands.rs}` for `--spec` and reuse of `read_specs`;
- `crates/tokenscope-tui/src/runner.rs`, so the worker builds an engine with the registered spec;
- `scripts/check-tui-terminal.py` for the staging cleanup case.

It needs no new dependency, format or component change. The private temporary directory uses the
standard library with exclusive creation, so `Cargo.lock` is unchanged.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Pick a spec from inside the TUI | Turns a key press into file reads and execution, and sits next to imported paths |
| Run on open, as the built-in targets do | Built-in programs are ours. A spec's are not |
| Hash the source file and let the engine read it | The file can change between preview and each later deployment |
| Sandbox inside the TUI | Not available. Claiming it would mislead |

## Decisions for the owner

1. Approve adding local execution of developer specs to the TUI at all. The CLI already covers it.
2. Path resolution: working directory (CLI parity, proposed) or spec directory.
3. Program size cap (16 MiB proposed).
4. Unknown spec fields: warn (proposed) or refuse.
5. Confirmation by typing the target ID (proposed) or a single key.
6. Extend the file claims as listed above.
