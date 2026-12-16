# TUI12 · Local generic target configuration in the terminal UI

**Status: the read-only preview is implemented. Generic execution in the terminal UI is not
implemented and stays disabled.** The
[unresolved prerequisite](#unresolved-prerequisite-hard-resource-isolation) still blocks enabling
it.

Planning revision TS-R2-7CB93BB6-P01. The sections below were written against product `dcc1f5a`
and Framework `df4d6e0`. [Read-only preview as implemented](#read-only-preview-as-implemented)
records what was built and governs where they differ.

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

## Unresolved prerequisite: hard resource isolation

Generic execution **must not be enabled** until a developer spec runs under limits that the
process cannot exceed: a memory ceiling, a wall-clock deadline that interrupts a scenario in
progress, and a filesystem and network boundary. None exists. The compute budget bounds one
instruction, cancellation works only between scenarios, and the budgets below bound what is
loaded, not what execution consumes. A confirmation prompt is not containment.

## Proposed future execution design

Not approved for implementation. One new, explicit, command-line entry point:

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

In the execution design `--snapshot` cannot reach Confirm: a headless run would skip it. A
developer who wants a headless run already has `tokenscope run --spec`.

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
2. **Any unknown field, at any depth.** A field is never silently ignored.
3. Any deployment limit exceeded, or an invalid scenario.
4. A program path that is not a regular file, or a program over **16 MiB**.
5. The aggregate budget exceeded.

### Resource budget

Both program limits are owner decisions. All limits are checked before anything is staged.

| Resource | Limit | Source |
| --- | --- | --- |
| Spec file | 32 MiB | Product document limit |
| One program | 16 MiB | Owner decision |
| All programs together, target and companions | **64 MiB** | Owner decision |
| Account data together | 32 MiB | Framework deployment limit |
| Accounts, mints, extra programs, setup calls | 256, 64, 32, 256 | Framework deployment limits |
| Peak memory and wall-clock time of execution | **none enforced** | Prerequisite above |

### Unknown fields

The pinned spec types accept unknown fields. **Decision: a strict reader owned by the Framework**
rejects them, at any depth. Master does **not** implement duplicate schema validation: no key
list, no shadow types and no re-serialization comparison.

This is a dependency. The Framework needs to publish the strict reader, and Master needs to adopt
that revision through the component update procedure (M04), neither of which is authorized here.
Until then the preview cannot claim this check, and it is not to be built without it.

Paths resolve **relative to the working directory**, as the CLI does (owner decision). The preview
prints the resolved absolute path of every file.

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

## File claims

The owner approved only the claims narrowly required for this design and for a **read-only
preview**, which loads, validates, stages and shows a spec and never deploys or runs it. Deploying
runs `setup_calls`, so a preview must not deploy.

| Stage | Files | State |
| --- | --- | --- |
| Design | `docs/decisions/local-generic-configuration.md` | Approved |
| Read-only preview | `crates/tokenscope-tui/src/{app.rs,driver.rs,ui.rs}`, `tests/tui.rs`, and `crates/tokenscope-cli/src/{lib.rs,commands.rs}` for the argument and reuse of `read_specs` | Approved for preview only. Not implemented. |
| Execution | `crates/tokenscope-tui/src/runner.rs`, `scripts/check-tui-terminal.py` | **Not approved** |

No new dependency, format or component change is planned for the preview.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Pick a spec from inside the TUI | Turns a key press into file reads and execution, and sits next to imported paths |
| Run on open, as the built-in targets do | Built-in programs are ours. A spec's are not |
| Hash the source file and let the engine read it | The file can change between preview and each later deployment |
| Sandbox inside the TUI | Not available. Claiming it would mislead |

## Owner review record

| Question | Direction |
| --- | --- |
| Enable generic execution in the TUI | **Not at this stage** |
| Path resolution | Working directory, as the CLI |
| Program size | 16 MiB each and 64 MiB for all programs together |
| Unknown configuration fields | Reject, with a Framework-owned strict reader. No duplicate validation in Master |
| Confirmation before a run | Type the target identity, retained for the future design |
| File claims | Only what design and read-only preview require |

## Open items

1. Hard resource isolation (blocks enabling execution).
2. The Framework strict spec reader, then its adoption (blocks the read-only preview's unknown-field
   check).
3. Whether and when to implement the read-only preview.

TUI12 is **not accepted**, and generic execution in the terminal UI stays **disabled**.

## Read-only preview as implemented

Product base `471a63e9605001d5fad9fb4508bb0ecb56f4e192`, Framework
`50425c1d1cfd5f2bbed8545c1249974d32f16942`.

```sh
tokenscope tui --spec <spec.json> [--snapshot preview]
```

`--spec` conflicts with every run, export, import and compare option. The preview is read-only in
the same sense as a saved view: no key requests a run, export or replay, and the driver refuses
those commands. It builds no engine, deploys and executes nothing, makes no network request and
writes nothing.

| Step | Behavior |
| --- | --- |
| Read | The spec must be a regular file. At most 32 MiB is read, once |
| Validate | Framework's `parse_strict_config`: unknown and duplicate fields, shape, values, scenario and value count. The CLI's reserved target names are refused |
| Programs | Each must be a regular file, resolved from the working directory. Framework's `ProgramByteBudget` applies 16 MiB each and 64 MiB together. The bytes are hashed |
| Show | Spec and program digests, resolved paths, build lock, version, mints, accounts, calls, checks, limits and the trust warning. At most 64 entries of each kind |
| Refuse | Exit `2`, one message starting `unavailable`, `invalid`, `unsupported` or `too large` |

Differences from the design:

- **No staged copies.** Nothing runs, so a private copy would protect nothing. Digests describe the
  bytes read for the preview, and nothing later is bound to them.
- **Deployment limits are not checked**, and the preview says so. The limits on accounts, mints,
  extra programs, setup calls and account data live in a private Framework function that runs at
  deployment. Copying them would be a second validation engine. Checking them needs Framework to
  publish it.
- **Program files are not checked to be loadable programs.** That needs an SVM.
- **File claims.** Besides the TUI sources and tests: the TUI crate's dependency on
  `tokenscope-adapter` at the pinned revision, the one new edge in `Cargo.lock` and its digest in
  `integration/components.toml`, and the CLI argument with its tests. No component pin changed.

Open: hard resource isolation blocks execution. `docs/guides/tui.md` does not yet describe
`--spec`.
