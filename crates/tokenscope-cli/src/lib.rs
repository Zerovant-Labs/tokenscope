//! Command-line interface. All behavior lives here (not in `main`) so it is testable and the CLI
//! works independently of the TUI.
//!
//! Exit codes: `0` success / no invariant violations; `1` invariant violations found;
//! `2` invalid usage or input; `3` setup or environment error; `4` a failure or corpus case did
//! not reproduce as expected. `view` only reads saved evidence: it exits `0`, or `2` for an
//! unreadable, oversized, malformed or unsupported file, and never reflects findings in the code.

mod analysis;
mod api_views;
pub mod assess;
pub mod capabilities;
mod commands;
mod evidence_view;
mod isolate;
pub mod monitor;
mod ops;
pub mod r3;
mod serve;
mod workers;

use std::{ffi::OsString, io::Write, path::PathBuf};

use clap::{Parser, Subcommand, ValueEnum};

/// Exit code: success.
pub const EXIT_OK: i32 = 0;
/// Exit code: invariant violations found.
pub const EXIT_VIOLATIONS: i32 = 1;
/// Exit code: invalid usage or input.
pub const EXIT_USAGE: i32 = 2;
/// Exit code: setup or environment error.
pub const EXIT_SETUP: i32 = 3;
/// Exit code: expected behavior did not reproduce.
pub const EXIT_NOT_REPRODUCED: i32 = 4;

/// Top-level arguments.
#[derive(Debug, Parser)]
#[command(
    name = "tokenscope",
    version,
    about = "Adversarial Token-2022 security scanner for Solana"
)]
pub struct Cli {
    /// Subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Report output format.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum Format {
    /// Versioned JSON report.
    Json,
    /// Human-readable text.
    Text,
    /// Markdown security audit report.
    Markdown,
    /// SARIF 2.1.0 report for code scanning and CI integrations.
    Sarif,
    /// JUnit XML report for CI test result ingestion.
    Junit,
}

/// Kind of saved artifact to view. The kind is chosen explicitly and checked against the file.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum ViewKind {
    /// `campaign.json`.
    Campaign,
    /// A standalone execution trace.
    Trace,
    /// `report.json`.
    Report,
    /// A Framework redacted campaign report.
    RedactedReport,
    /// Saved generic SBF batch output.
    Batch,
    /// A saved analysis document chosen by its `schema` (graph, chains, session chain, worker run, runtime
    /// comparison, coverage, differential, economic checks), or a campaign (its observed coverage).
    Analysis,
}

/// Output format of a saved-evidence view.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum ViewFormat {
    /// Human-readable text.
    Text,
    /// The versioned VIEW-1 display JSON.
    Json,
}

/// How JUnit treats a passing run whose required-property evidence is not established.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
pub enum JunitPolicyArg {
    /// Historical behavior: the run passes and the detail notes applicability.
    Legacy,
    /// The run fails unless its required properties are complete and held.
    RequireCompleteEvidence,
}

/// Subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Verify the environment (programs, bundled Token-2022, real execution).
    Doctor,
    /// Show target configuration, accounts, instructions and invariants.
    Inspect {
        /// Target (`demo-escrow-vulnerable`, `demo-escrow-corrected`, or a `--spec` target); default: all.
        #[arg(long)]
        target: Option<String>,
        /// Also list the extended DeFi and Token-2022 policy invariants (13 total).
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec")]
        specs: Vec<PathBuf>,
    },
    /// Run a campaign (built-in suite plus seeded scenarios).
    Run {
        /// Target, or `demo-escrow` for both flavors.
        #[arg(long, conflicts_with = "config")]
        target: Option<String>,
        /// Seed for generated scenarios.
        #[arg(long, default_value_t = 0, conflicts_with = "config")]
        seed: u64,
        /// Number of generated scenarios.
        #[arg(long, default_value_t = 20, conflicts_with = "config")]
        count: usize,
        /// Maximum local workers per campaign (1-16).
        #[arg(long, default_value_t = 1, conflicts_with = "config")]
        jobs: usize,
        /// How scenarios are generated: `random` (fee scenarios), `extended` (extension and
        /// adversarial templates), `guided` (dimension-guided selection seeded by the built-in
        /// suites and the regression corpus; not code-coverage-guided), or `stateful` (model-based
        /// sequence generation using TokenReferenceModel).
        #[arg(long, default_value = "random", conflicts_with = "config")]
        strategy: String,
        /// Corpus directory whose scenarios seed `--strategy guided` (default: `fixtures/corpus`).
        #[arg(long, conflicts_with = "config")]
        corpus: Option<PathBuf>,
        /// Built-in scenarios: `core` (fee accounting), `extensions`, `profiles`, `all`, `full`, or `none`.
        #[arg(long, default_value = "core", conflicts_with = "config")]
        suite: String,
        /// Shorthand for `--suite none`.
        #[arg(long, conflicts_with = "config")]
        no_suite: bool,
        /// Enable the 13-invariant extended set (core 6 + ZERO/DILUT/SYMM + PAUSE/FREEZE/CPI/HOOK).
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec", conflicts_with = "config")]
        specs: Vec<PathBuf>,
        /// JSON run configuration (see FORMAT.md).
        #[arg(long)]
        config: Option<PathBuf>,
        /// Reviewed PROFILE-1 declaration to record required-property evidence for. Needs the
        /// one built-in escrow target it names. A known program or build-lock mismatch is
        /// refused before anything runs.
        #[arg(long, value_name = "PROFILE_JSON", conflicts_with_all = ["config", "specs"])]
        declaration: Option<PathBuf>,
        /// Run each scenario in its own local worker process, up to this many at once (1-16). A scenario that
        /// crashes, exceeds `--scenario-timeout` or is cancelled is reported, and the evidence of the others is
        /// kept. Needs the built-in targets (no `--spec` or `--declaration`).
        #[arg(long, value_name = "N", conflicts_with_all = ["config", "specs", "coverage_limit"])]
        workers: Option<usize>,
        /// With `--workers`: wall-clock deadline for one scenario in one attempt, in seconds.
        #[arg(
            long,
            value_name = "SECONDS",
            default_value_t = 60,
            requires = "workers"
        )]
        scenario_timeout: u64,
        /// With `--workers`: attempts per scenario after a recoverable failure (1-3).
        #[arg(long, value_name = "N", default_value_t = 2, requires = "workers")]
        attempts: u8,
        /// With `--workers`: address-space limit per worker, in MiB (`ulimit -v`). Reported as enforced, unsupported
        /// or failed for this platform in the worker record; never assumed.
        #[arg(long, value_name = "MIB", requires = "workers")]
        worker_memory_mb: Option<u64>,
        /// With `--workers`: CPU-time limit per worker, in seconds (`ulimit -t`).
        #[arg(long, value_name = "SECONDS", requires = "workers")]
        worker_cpu_seconds: Option<u64>,
        /// With `--workers`: process-count limit per worker (`ulimit -u`). It counts all of the user's processes, so a
        /// low value can block unrelated ones.
        #[arg(long, value_name = "N", requires = "workers")]
        worker_max_procs: Option<u64>,
        /// With `--workers`: which of the worker limits are mandatory (`memory`, `cpu`, `processes`; comma separated).
        /// A mandatory limit that the platform cannot enforce, or that has no value, refuses the run before any worker
        /// starts. A limit that is not mandatory is only reported.
        #[arg(
            long,
            value_name = "LIMITS",
            value_delimiter = ',',
            requires = "workers"
        )]
        worker_require: Vec<String>,
        /// With `--workers`: let these mandatory limits be met approximately (`memory`: the watchdog that polls the
        /// worker's resident size). Without it a mandatory limit that only an approximation can satisfy refuses the
        /// run before any worker starts.
        #[arg(
            long,
            value_name = "LIMITS",
            value_delimiter = ',',
            requires = "workers"
        )]
        worker_allow_approximate: Vec<String>,
        /// With `--workers`: keep each finished scenario here, and reuse what is already here, so an interrupted run
        /// resumes. Use one directory per campaign configuration.
        #[arg(long, value_name = "DIR", requires = "workers")]
        journal: Option<PathBuf>,
        /// Record observed program locations (up to this many per run) so `capabilities coverage` shows them.
        /// Built-in escrow targets only; runs in this process.
        #[arg(long, value_name = "LOCATIONS", conflicts_with_all = ["config", "specs", "declaration"])]
        coverage_limit: Option<usize>,
        /// Output directory for artifacts (default: `tokenscope-out` or `$TOKENSCOPE_OUT`).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Re-run one scenario file.
    Replay {
        /// Scenario JSON file.
        scenario_file: PathBuf,
        /// Compare provenance, outcome and invariant IDs with a saved campaign.json.
        #[arg(long)]
        against: Option<PathBuf>,
        /// Evaluate the 13-invariant extended set instead of only the core 6.
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec")]
        specs: Vec<PathBuf>,
    },
    /// Minimize a finding's scenario while its invariant stays violated.
    Minimize {
        /// Finding JSON file.
        finding_file: PathBuf,
        /// Where to write the minimized finding (default: `<finding-file>.min.json`).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Maximum number of executions spent shrinking.
        #[arg(long, default_value_t = 300)]
        max_attempts: usize,
        /// Evaluate the 13-invariant extended set while shrinking (needed for INV-ZERO/DILUT/SYMM/PAUSE/FREEZE/CPI/HOOK findings).
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec")]
        specs: Vec<PathBuf>,
    },
    /// Print a stored campaign's report.
    Report {
        /// Campaign identifier (`cp_...`).
        campaign_id: String,
        /// Output format.
        #[arg(long, value_enum, default_value = "json")]
        format: Format,
        /// Artifact directory the campaign was written to.
        #[arg(long)]
        out: Option<PathBuf>,
        /// JUnit evidence policy. `require-complete-evidence` needs `--format junit` and exits
        /// `1` when any run does not establish its required evidence, `3` on a setup error.
        #[arg(long, value_enum, default_value = "legacy")]
        junit_policy: JunitPolicyArg,
        /// Reviewed PROFILE-1 declaration to judge the saved evidence against. Needs the strict
        /// policy. Read-only. Reports declared-scope satisfaction and campaign disposition
        /// separately and exits `0` only when the campaign is accepted.
        #[arg(long, value_name = "PROFILE_JSON")]
        declaration: Option<PathBuf>,
        /// Unix seconds at which the declaration's validity is judged (default: now).
        #[arg(long, value_name = "SECONDS", requires = "declaration")]
        assessed_at: Option<u64>,
        /// Append the read-only analysis: observed coverage, worker records found in the output directory, and what
        /// `--against`, `--attach` and `--history` name. Text, markdown and JSON (`{report, analysis}`) only.
        #[arg(long)]
        analysis: bool,
        /// With `--analysis`: a second stored campaign to compare against (differential comparison).
        #[arg(long, value_name = "CAMPAIGN_ID", requires = "analysis")]
        against: Option<String>,
        /// With `--analysis`: a saved analysis document to show with the report (graph, chain, session chain, worker
        /// run, runtime comparison, economic checks). Repeatable.
        #[arg(long, value_name = "FILE", requires = "analysis")]
        attach: Vec<PathBuf>,
        /// With `--analysis`: a program upgrade history to show with the report.
        #[arg(long, value_name = "FILE", requires = "analysis")]
        history: Option<PathBuf>,
    },
    /// List the predefined local control scenarios with their identities and recorded
    /// expectations. Read-only: nothing is generated, run or loaded.
    Scenarios {
        /// `demo-escrow-vulnerable`, `demo-escrow-corrected` or `demo-escrow` for both.
        #[arg(long, default_value = "demo-escrow")]
        target: String,
        /// `core`, `extensions`, `profiles`, `all`, `full` or `corpus` (default: every one).
        #[arg(long)]
        suite: Option<String>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: ViewFormat,
    },
    /// Validate a PROFILE-1 required-property declaration and print what it requires.
    Declaration {
        /// Declaration file (`kind: "compatibility_profile"`, campaign scope, at most 32 MiB).
        path: PathBuf,
    },
    /// Show a saved artifact through the shared evidence projection. Read-only: nothing is run,
    /// replayed or written, and unresolved fields stay visible as such.
    View {
        /// Saved artifact file (at most 32 MiB).
        path: PathBuf,
        /// Kind of artifact in the file.
        #[arg(long, value_enum, default_value = "campaign")]
        kind: ViewKind,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: ViewFormat,
    },
    /// Open the interactive terminal UI over a live campaign.
    Tui {
        /// Target to run (`demo-escrow-vulnerable` or `demo-escrow-corrected`).
        #[arg(long, default_value = "demo-escrow-vulnerable")]
        target: String,
        /// Seed for generated scenarios.
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Number of generated scenarios.
        #[arg(long, default_value_t = 0)]
        count: usize,
        /// Built-in scenarios: `core` (fee accounting), `extensions`, `profiles`, `all`, `full`, or `none`.
        #[arg(long, default_value = "core")]
        suite: String,
        /// Shorthand for `--suite none`.
        #[arg(long)]
        no_suite: bool,
        /// Enable the 13-invariant extended set (core 6 + ZERO/DILUT/SYMM + PAUSE/FREEZE/CPI/HOOK).
        #[arg(long)]
        extended: bool,
        /// Artifact directory used by the export key (default: `tokenscope-out`).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Corpus directory (default: `fixtures/corpus`).
        #[arg(long)]
        corpus: Option<PathBuf>,
        /// Run the campaign headlessly and print one screen as text (dashboard, scenarios,
        /// execution, findings, token, invariants, corpus, reports, help) instead of opening the UI.
        #[arg(long)]
        snapshot: Option<String>,
        /// Display a saved `campaign.json` read-only instead of running one. Nothing is run,
        /// exported or replayed, and the file is only read (at most 32 MiB, schema checked).
        #[arg(
            long,
            value_name = "CAMPAIGN_JSON",
            conflicts_with_all = ["target", "seed", "count", "suite", "no_suite", "extended", "out", "corpus"]
        )]
        import: Option<PathBuf>,
        /// Compare the `--import` campaign with a second saved one, read-only. Evidence that
        /// cannot be compared is flagged before anything else. Exits `0` either way.
        #[arg(long, value_name = "CAMPAIGN_JSON", requires = "import")]
        compare: Option<PathBuf>,
        /// Preview a local generic target spec read-only. Its programs are read and hashed,
        /// never deployed or executed, and running it here is disabled. Paths resolve from the
        /// working directory. `--snapshot preview` prints it.
        #[arg(
            long,
            value_name = "SPEC_JSON",
            conflicts_with_all = ["target", "seed", "count", "suite", "no_suite", "extended", "out", "corpus", "import", "compare"]
        )]
        spec: Option<PathBuf>,
        /// Show assessment results read-only from a directory of saved synthetic files, one page per result
        /// (see `tokenscope assess`). `--snapshot` takes a page number. Nothing runs and nothing is written.
        #[arg(
            long,
            value_name = "DIR",
            conflicts_with_all = ["target", "seed", "count", "suite", "no_suite", "extended", "out", "corpus", "import", "compare", "spec"]
        )]
        assess: Option<PathBuf>,
        /// Run each scenario in its own local worker process, up to this many at once (1-16); the live Analysis screen
        /// shows active and queued workers, failures and limit status. Built-in targets only.
        #[arg(long, value_name = "N", conflicts_with_all = ["import", "compare", "assess", "spec"])]
        workers: Option<usize>,
        /// With `--workers`: deadline for one scenario in one attempt, in seconds.
        #[arg(
            long,
            value_name = "SECONDS",
            default_value_t = 60,
            requires = "workers"
        )]
        scenario_timeout: u64,
        /// With `--workers`: attempts per scenario after a recoverable failure (1-3).
        #[arg(long, value_name = "N", default_value_t = 2, requires = "workers")]
        attempts: u8,
        /// With `--workers`: address-space limit per worker, in MiB.
        #[arg(long, value_name = "MIB", requires = "workers")]
        worker_memory_mb: Option<u64>,
        /// With `--workers`: CPU-time limit per worker, in seconds.
        #[arg(long, value_name = "SECONDS", requires = "workers")]
        worker_cpu_seconds: Option<u64>,
        /// With `--workers`: which limits are mandatory (`memory`, `cpu`, `processes`; comma separated).
        #[arg(
            long,
            value_name = "LIMITS",
            value_delimiter = ',',
            requires = "workers"
        )]
        worker_require: Vec<String>,
        /// With `--workers`: let these mandatory limits be met approximately (`memory`: the watchdog that polls the
        /// worker's resident size). Without it a mandatory limit that only an approximation can satisfy refuses the
        /// run before any worker starts.
        #[arg(
            long,
            value_name = "LIMITS",
            value_delimiter = ',',
            requires = "workers"
        )]
        worker_allow_approximate: Vec<String>,
    },
    /// Manage the regression corpus.
    Corpus {
        /// Corpus operation.
        #[command(subcommand)]
        command: CorpusCommand,
    },
    /// Run a target-agnostic SBF batch spec JSON via `GenericSbfAdapter`.
    SbfRun {
        /// Generic SBF batch spec JSON file.
        #[arg(long)]
        spec: PathBuf,
        /// Output format: `json` (full observations and findings) or `text` (summary).
        #[arg(long, default_value = "json")]
        format: String,
        /// Also write the spec's check findings as a SARIF 2.1.0 file.
        #[arg(long)]
        sarif: Option<PathBuf>,
    },
    /// Run a persistent newline-delimited JSON-RPC `GenericSbfSession` worker over stdio.
    SbfSession,
    /// Scan a deployed program by its ID or explorer link: find it on mainnet, devnet or testnet,
    /// fetch the bytecode, profile it, read its Anchor IDL and run it in the SVM.
    Scan {
        /// Program ID, or a Solana Explorer / Solscan / SolanaFM link to it.
        input: String,
        /// Search only this cluster: `mainnet`, `devnet` or `testnet` (default: hint from the link, then all).
        #[arg(long)]
        cluster: Option<String>,
        /// Output format: `text` or `json`.
        #[arg(long, default_value = "text")]
        format: String,
        /// Only profile the program (no SVM load, no automatic checks).
        #[arg(long)]
        profile_only: bool,
        /// Anchor IDL JSON to use when the program publishes none on-chain.
        #[arg(long)]
        idl: Option<PathBuf>,
    },
    /// Internal: run one provider workload read from standard input.
    #[command(hide = true, name = "serve-worker")]
    ServeWorker,
    /// Internal: run one scenario read from standard input for `run --workers`.
    #[command(hide = true, name = "scenario-worker")]
    ScenarioWorker,
    /// Internal: run one campaign job read from standard input for the local job coordinator.
    #[command(hide = true, name = "campaign-worker")]
    CampaignWorker,
    /// Run the HTTP API and live web scanner UI for Program ID checks.
    Serve {
        /// Address and port to listen on (`127.0.0.1:8080`, or `0.0.0.0:8080` on a server).
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: String,
    },
    /// Run an ordered chain of scenarios over one or more targets, each link starting from the depositor balance the
    /// previous one ended with. Executes locally. Exit 1 if the chain stopped before its last link.
    Chain {
        /// A link as TARGET:SCENARIO, in order (repeat the flag). Scenario names are the built-in suite's.
        #[arg(long = "step", value_name = "TARGET:SCENARIO", required = true)]
        steps: Vec<String>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: capabilities::CapabilityFormat,
        /// Also write the chain document to this new file.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Invocation graph, economic checks and runtime comparison from saved files or synthetic models.
    Capabilities {
        /// The view to show.
        #[command(subcommand)]
        command: capabilities::CapabilitiesCommand,
    },
    /// Scan's local monitoring operations and synthetic report signing: send, subscribe, poll, subscriptions, status
    /// and signing. Nothing reaches a network unless given a URL; keys are synthetic development keys only.
    Monitor {
        /// Operation.
        #[command(subcommand)]
        command: monitor::MonitorCommand,
    },
    /// Pilot, lifecycle, authenticity, compatibility and monitoring results from saved synthetic files.
    Assess {
        /// The assessment to run.
        #[command(subcommand)]
        command: assess::AssessCommand,
    },
    /// Run local jobs: the loopback job server, and starting, following and controlling jobs.
    Jobs {
        /// What to do.
        #[command(subcommand)]
        command: r3::dashboard::JobsCommand,
    },
    /// Show and compare saved EXEC-1 execution records: runtime flags, validation stage, fee, nonce
    /// and balance deltas. Read-only.
    Runtime {
        /// What to show.
        #[command(subcommand)]
        command: r3::runtime::RuntimeCommand,
    },
    /// Generate shell autocompletion script.
    Completion {
        /// Shell to generate completions for (`bash`, `zsh`, `fish`, `powershell`, `elvish`).
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

/// Corpus subcommands.
#[derive(Debug, Subcommand)]
pub enum CorpusCommand {
    /// List saved cases.
    List {
        /// Corpus directory (default: `fixtures/corpus`).
        #[arg(long)]
        corpus: Option<PathBuf>,
    },
    /// Replay one case (or all) and compare with its expectation.
    Replay {
        /// Case identifier; omit with `--all`.
        case_id: Option<String>,
        /// Replay every case.
        #[arg(long, conflicts_with = "case_id")]
        all: bool,
        /// Corpus directory (default: `fixtures/corpus`).
        #[arg(long)]
        corpus: Option<PathBuf>,
        /// Evaluate the 13-invariant extended set instead of only the core 6.
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec")]
        specs: Vec<PathBuf>,
    },
    /// Run a scenario now and save it with the observed outcome as its expectation.
    Add {
        /// Scenario JSON file.
        scenario_file: PathBuf,
        /// Why this case exists.
        #[arg(long)]
        description: String,
        /// Corpus directory (default: `fixtures/corpus`).
        #[arg(long)]
        corpus: Option<PathBuf>,
        /// Evaluate the 13-invariant extended set and persist `extended: true` on the case.
        #[arg(long)]
        extended: bool,
        /// Generic SBF batch spec JSON file(s) to register as target(s).
        #[arg(long = "spec")]
        specs: Vec<PathBuf>,
    },
}

/// Run the CLI with `args`, writing to `out`/`err`, and return the process exit code.
pub fn run<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    if let Err(error) =
        tokenscope_adapter::set_runtime_dependency_lock_sha256(env!("TOKENSCOPE_BUILD_LOCK_SHA256"))
    {
        let _ = writeln!(err, "error: {error}");
        return EXIT_SETUP;
    }
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            let code = if e.use_stderr() { EXIT_USAGE } else { EXIT_OK };
            let _ = if e.use_stderr() {
                write!(err, "{e}")
            } else {
                write!(out, "{e}")
            };
            return code;
        }
    };
    match commands::dispatch(cli.command, out) {
        Ok(code) => code,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            e.exit_code()
        }
    }
}

#[cfg(test)]
mod tests {
    //! `tokenscope tui --import`: the saved-campaign view is read-only and input-checked.

    use std::{fs, path::Path};

    use tokenscope_model::trace::evidence_sha256;

    use std::io::Write as _;

    use clap::Parser as _;

    use super::{Cli, EXIT_USAGE, commands};

    /// SHA-256 of the Framework VIEW-1 sample manifest recorded in COMPOSE-1.
    const MANIFEST_SHA256: &str =
        "37f9a8d5a5adf3492dd6b53cb6a7089c9821e0043d0b5c69fcc33a9c0bc22733";

    /// A reviewed sample from the pinned Framework checkout, digest-checked.
    fn sample(name: &str) -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let components = fs::read_to_string(root.join("integration/components.toml")).unwrap();
        let revision = components
            .split("[framework]")
            .nth(1)
            .and_then(|section| section.lines().find_map(|l| l.strip_prefix("rev = \"")))
            .and_then(|line| line.strip_suffix('"'))
            .expect("framework revision in the integration manifest");
        let dir = root
            .join("target/components/framework")
            .join(revision)
            .join("fixtures/saved-evidence");
        let manifest = fs::read(dir.join("manifest.json")).expect("bootstrap the pinned samples");
        assert_eq!(evidence_sha256(&manifest), MANIFEST_SHA256);
        let manifest: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
        let expected = manifest["samples"]
            .as_array()
            .unwrap()
            .iter()
            .find(|sample| sample["path"] == name)
            .unwrap()["sha256"]
            .as_str()
            .unwrap()
            .to_string();
        let bytes = fs::read(dir.join(name)).unwrap();
        assert_eq!(evidence_sha256(&bytes), expected);
        String::from_utf8(bytes).unwrap()
    }

    /// Parse and dispatch without `run`, which sets the process-wide build-lock digest and would
    /// leak into other unit tests that expect it unset.
    fn tokenscope(args: &[&str]) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut full = vec!["tokenscope"];
        full.extend_from_slice(args);
        let code = match Cli::try_parse_from(full) {
            Err(error) => {
                err.extend_from_slice(error.to_string().as_bytes());
                EXIT_USAGE
            }
            Ok(cli) => match commands::dispatch(cli.command, &mut out) {
                Ok(code) => code,
                Err(error) => {
                    let _ = writeln!(err, "error: {error}");
                    error.exit_code()
                }
            },
        };
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn tui_compare_shows_two_saved_campaigns_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, body: String| {
            let path = dir.path().join(name);
            fs::write(&path, body).unwrap();
            path.to_str().unwrap().to_string()
        };
        let left = write("left.json", sample("legacy.json"));
        let right = write("right.json", sample("campaign-v1.json"));
        let compare = |a: &str, b: &str| {
            tokenscope(&[
                "tui",
                "--import",
                a,
                "--compare",
                b,
                "--snapshot",
                "dashboard",
            ])
        };
        let (code, out, err) = compare(&left, &right);
        assert_eq!(code, 0, "{err}");
        for expected in [
            "NOT COMPARABLE: incompatible",
            "left source:",
            "right source:",
            "differences: not computed",
        ] {
            assert!(out.contains(expected), "{expected}\n{out}");
        }
        // Each side is named by the digest of the bytes read, and the page is not padded out.
        for name in ["legacy.json", "campaign-v1.json"] {
            assert!(
                out.contains(&evidence_sha256(sample(name).as_bytes())),
                "{out}"
            );
        }
        assert!(out.lines().count() < 80, "{out}");
        assert_eq!(fs::read_to_string(&left).unwrap(), sample("legacy.json"));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);

        // A second file needs a first one, and both are input-checked.
        let (code, out, _) = tokenscope(&["tui", "--compare", &right]);
        assert_eq!((code, out.as_str()), (2, ""));
        let report = write("report.json", sample("report-v1.json"));
        for (a, b) in [(&left, &report), (&report, &left)] {
            let (code, out, err) = compare(a, b);
            assert_eq!(code, 2, "{err}");
            assert!(out.is_empty() && err.contains("error:"), "{err}");
        }
        assert_eq!(compare(&left, "absent.json").0, 2);
    }

    #[test]
    fn tui_import_shows_a_saved_campaign_without_running_or_writing() {
        let dir = tempfile::tempdir().unwrap();
        let json = sample("legacy.json");
        let path = dir.path().join("campaign.json");
        fs::write(&path, &json).unwrap();
        let path = path.to_str().unwrap();
        for screen in ["dashboard", "scenarios", "findings", "help"] {
            let (code, out, err) = tokenscope(&["tui", "--import", path, "--snapshot", screen]);
            assert_eq!(code, 0, "{screen}: {err}");
            assert!(
                out.contains("cp_4f9c4e631b104655") || screen != "dashboard",
                "{out}"
            );
            assert!(err.is_empty(), "{err}");
        }
        // Reading leaves the file and its directory untouched.
        assert_eq!(fs::read_to_string(path).unwrap(), json);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn tui_import_rejects_run_options_and_bad_files_with_exit_2() {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, body: &[u8]| {
            let path = dir.path().join(name);
            fs::write(&path, body).unwrap();
            path.to_str().unwrap().to_string()
        };
        let good = write("good.json", sample("campaign-v1.json").as_bytes());
        for option in [
            ["--target", "demo-escrow-corrected"],
            ["--seed", "1"],
            ["--count", "1"],
            ["--suite", "core"],
            ["--corpus", "fixtures/corpus"],
            ["--out", "somewhere"],
        ] {
            let (code, out, _) = tokenscope(&["tui", "--import", &good, option[0], option[1]]);
            assert_eq!(code, 2, "{option:?}");
            assert!(out.is_empty());
        }
        for flag in ["--extended", "--no-suite"] {
            assert_eq!(tokenscope(&["tui", "--import", &good, flag]).0, 2, "{flag}");
        }
        let mut newer: serde_json::Value =
            serde_json::from_str(&sample("campaign-v1.json")).unwrap();
        newer["schema_version"] = 2.into();
        let cases = [
            write("newer.json", newer.to_string().as_bytes()),
            write("malformed.json", b"{\"schema_version\":"),
            write("report.json", sample("report-v1.json").as_bytes()),
            write("oversized.json", &vec![b' '; 32 * 1024 * 1024 + 1]),
            dir.path().join("absent.json").to_str().unwrap().to_string(),
        ];
        for path in &cases {
            let (code, out, err) =
                tokenscope(&["tui", "--import", path, "--snapshot", "dashboard"]);
            assert_eq!(code, 2, "{path}: {err}");
            assert!(out.is_empty(), "{path}");
            assert!(err.contains("error:"), "{path}: {err}");
        }
        assert_eq!(
            tokenscope(&["tui", "--import", &good, "--snapshot", "nope"]).0,
            2
        );
        // The inputs are untouched and nothing new appeared.
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 5);
    }
}
