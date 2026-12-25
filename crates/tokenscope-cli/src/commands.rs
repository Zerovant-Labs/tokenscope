//! Command implementations.

#[cfg(test)]
mod share_ledger_acceptance;

use std::{
    collections::BTreeSet,
    fs,
    io::{self, BufRead, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokenscope_adapter::{
    EscrowFlavor, GenericBatchSpec, GenericSbfAdapter, SbfRpcHandler, SbfRpcRequest,
    default_program_dir, findings_to_sarif,
};
use tokenscope_core::{
    CheckedCampaignError, Engine, MAX_CAMPAIGN_JOBS, TARGETS,
    corpus::{Corpus, CorpusError, replay_case},
};
use tokenscope_executor::{sha256_hex, token_2022_elf_sha256};
use tokenscope_invariants::{PropertyRequirements, catalog, extended_catalog};
use tokenscope_model::{
    Action, Campaign, CorpusCase, Expectation, Finding, ModelError, OutcomeClass, Scenario,
    compatibility_profile::{CompatibilityProfile, ObservedProfileContext, ProfileScope},
    evidence_view::Evidence,
    trace::evidence_sha256,
};
use tokenscope_report::{
    JunitPolicy, render_json, render_junit, render_junit_with_policy, render_markdown,
    render_sarif, render_text, render_view_json, write_artifacts,
};
use tokenscope_scenarios::{
    SplitMix64, SuiteSelection, builtin_suite, extension_suite, generate, generate_extended,
    generate_guided, generate_stateful, mint_profile_suite,
};
use tokenscope_shrinker::{ShrinkConfig, ShrinkError};

use crate::evidence_view::{field, safe};
use crate::{
    Command, CorpusCommand, EXIT_NOT_REPRODUCED, EXIT_OK, EXIT_SETUP, EXIT_USAGE, EXIT_VIOLATIONS,
    Format, JunitPolicyArg, ViewFormat,
};

const DEFAULT_CORPUS: &str = "fixtures/corpus";
const MAX_GENERATED: usize = 10_000;
const MAX_SHRINK_ATTEMPTS: usize = 100_000;

/// CLI failures, each mapped to an exit code.
#[derive(Debug, Error)]
pub enum CliError {
    /// Invalid usage or input.
    #[error("{0}")]
    Usage(String),
    /// Setup or environment problem.
    #[error("{0}")]
    Setup(String),
    /// Expected behavior did not reproduce.
    #[error("{0}")]
    NotReproduced(String),
    /// Failure writing output.
    #[error("output error: {0}")]
    Io(#[from] std::io::Error),
}

impl CliError {
    /// Exit code for this error.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Usage(_) => EXIT_USAGE,
            Self::Setup(_) | Self::Io(_) => EXIT_SETUP,
            Self::NotReproduced(_) => EXIT_NOT_REPRODUCED,
        }
    }
}

type Result<T> = std::result::Result<T, CliError>;

/// Usage messages quote file content, so they are made safe to print here.
fn usage(e: impl ToString) -> CliError {
    CliError::Usage(safe(&e.to_string()))
}

fn read_file(path: &Path) -> Result<String> {
    tokenscope_core::read_document(path)
        .map_err(|e| usage(format!("cannot read {}: {e}", path.display())))
}

fn model_err(path: &Path, e: ModelError) -> CliError {
    usage(format!("{}: {e}", path.display()))
}

fn corpus_err(e: CorpusError) -> CliError {
    match e {
        CorpusError::NotFound(_) | CorpusError::Invalid { .. } => CliError::Usage(e.to_string()),
        CorpusError::Io { .. } => CliError::Setup(e.to_string()),
    }
}

fn out_dir(out: Option<PathBuf>) -> PathBuf {
    out.or_else(|| std::env::var_os("TOKENSCOPE_OUT").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("tokenscope-out"))
}

fn corpus_dir(c: Option<PathBuf>) -> PathBuf {
    c.unwrap_or_else(|| PathBuf::from(DEFAULT_CORPUS))
}

fn parse_suite(name: &str) -> Result<SuiteSelection> {
    SuiteSelection::parse(name).ok_or_else(|| {
        usage(format!(
            "unknown suite `{name}`; expected none, core, extensions, profiles, all or full"
        ))
    })
}

fn suite_arg(suite: &str, no_suite: bool) -> Result<SuiteSelection> {
    if no_suite {
        Ok(SuiteSelection::None)
    } else {
        parse_suite(suite)
    }
}

fn resolve_targets(target: &str, engine: &Engine) -> Result<Vec<String>> {
    if target == "demo-escrow" {
        return Ok(TARGETS.iter().map(|t| (*t).to_string()).collect());
    }
    let known = engine.known_targets();
    if known.iter().any(|id| id == target) {
        return Ok(vec![target.to_string()]);
    }
    Err(usage(format!(
        "unknown target `{target}`; known targets: demo-escrow, {}",
        known.join(", ")
    )))
}

fn read_specs(paths: &[PathBuf]) -> Result<Vec<(PathBuf, GenericBatchSpec)>> {
    let mut specs: Vec<(PathBuf, GenericBatchSpec)> = Vec::new();
    for path in paths {
        let text = read_file(path)?;
        let spec: GenericBatchSpec =
            serde_json::from_str(&text).map_err(|e| usage(format!("{}: {e}", path.display())))?;
        let target = spec.config.target_id.as_str();
        if target == "demo-escrow"
            || TARGETS.contains(&target)
            || specs.iter().any(|(_, s)| s.config.target_id == target)
        {
            return Err(usage(format!("duplicate or reserved target `{target}`")));
        }
        specs.push((path.clone(), spec));
    }
    Ok(specs)
}

fn engine_with_specs(specs: &[(PathBuf, GenericBatchSpec)], extended: bool) -> Engine {
    let mut engine = if extended {
        Engine::with_extended_invariants()
    } else {
        Engine::new()
    };
    for (_, spec) in specs {
        engine.register_sbf_target(spec.clone());
    }
    engine
}

/// JSON run configuration (`tokenscope run --config`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RunConfig {
    schema_version: u32,
    target: String,
    #[serde(default)]
    seed: u64,
    #[serde(default)]
    generated: usize,
    #[serde(default = "yes")]
    builtin_suite: bool,
    #[serde(default)]
    jobs: Option<usize>,
    /// `none | core | extensions | profiles | all | full`; when present it overrides `builtin_suite`.
    #[serde(default)]
    suite: Option<String>,
    /// `random | extended | guided` (default `random`).
    #[serde(default)]
    strategy: Option<String>,
    /// Enable the 13-invariant extended set.
    #[serde(default)]
    extended: bool,
}

fn yes() -> bool {
    true
}

pub(crate) fn dispatch(cmd: Command, out: &mut dyn Write) -> Result<i32> {
    match cmd {
        Command::Doctor => doctor(out),
        Command::Inspect {
            target,
            extended,
            specs,
        } => inspect(target, extended, &specs, out),
        Command::Run {
            target,
            seed,
            count,
            jobs,
            strategy,
            corpus,
            suite,
            no_suite,
            extended,
            specs,
            config,
            declaration,
            workers,
            scenario_timeout,
            attempts,
            journal,
            coverage_limit,
            worker_memory_mb,
            worker_cpu_seconds,
            worker_max_procs,
            worker_require,
            worker_allow_approximate,
            out: out_path,
        } => {
            let (target, seed, count, jobs, suite, strategy, extended) = match config {
                Some(path) => {
                    let text = read_file(&path)?;
                    let c: RunConfig = serde_json::from_str(&text)
                        .map_err(|e| usage(format!("{}: {e}", path.display())))?;
                    if c.schema_version != tokenscope_model::SCHEMA_VERSION {
                        return Err(usage(format!(
                            "{}: unsupported schema_version {}",
                            path.display(),
                            c.schema_version
                        )));
                    }
                    let sel = match &c.suite {
                        Some(name) => parse_suite(name)?,
                        None if c.builtin_suite => SuiteSelection::Core,
                        None => SuiteSelection::None,
                    };
                    let strategy = parse_strategy(c.strategy.as_deref().unwrap_or("random"))?;
                    (
                        c.target,
                        c.seed,
                        c.generated,
                        c.jobs.unwrap_or(1),
                        sel,
                        strategy,
                        c.extended || extended,
                    )
                }
                None => {
                    let t = target.ok_or_else(|| usage("`run` needs --target or --config"))?;
                    (
                        t,
                        seed,
                        count,
                        jobs,
                        suite_arg(&suite, no_suite)?,
                        parse_strategy(&strategy)?,
                        extended,
                    )
                }
            };
            let spec = RunSpec {
                target,
                seed,
                count,
                jobs,
                suite,
                strategy,
                corpus: corpus_dir(corpus),
                extended,
                specs,
                declaration: declaration.as_deref().map(read_declaration).transpose()?,
                workers: crate::workers::allow_approximate(
                    crate::workers::options(
                        workers,
                        scenario_timeout,
                        attempts,
                        journal,
                        (worker_memory_mb, worker_cpu_seconds, worker_max_procs),
                        &worker_require,
                    )?,
                    &worker_allow_approximate,
                )?,
                coverage_limit: crate::workers::coverage_limit(coverage_limit)?,
            };
            // Ctrl-C asks for cooperative cancellation: workers stop before their next
            // scenario, a running one finishes, and the stopped target writes no artifact.
            let interrupted = tokenscope_tui::driver::interrupt_flag();
            run_campaigns(&spec, out_dir(out_path), out, &interrupted)
        }
        Command::Replay {
            scenario_file,
            against,
            extended,
            specs,
        } => replay(&scenario_file, against.as_deref(), extended, &specs, out),
        Command::Minimize {
            finding_file,
            out: out_path,
            max_attempts,
            extended,
            specs,
        } => minimize(&finding_file, out_path, max_attempts, extended, &specs, out),
        Command::Report {
            campaign_id,
            format,
            out: out_path,
            junit_policy,
            declaration,
            assessed_at,
            analysis,
            against,
            attach,
            history,
        } => {
            if analysis {
                if !matches!(format, Format::Json | Format::Text | Format::Markdown) {
                    return Err(usage("--analysis needs --format text, markdown or json"));
                }
                if junit_policy != JunitPolicyArg::Legacy || declaration.is_some() {
                    return Err(usage(
                        "--analysis does not combine with the JUnit policy or a declaration",
                    ));
                }
                return report_with_analysis(
                    &campaign_id,
                    format,
                    out_dir(out_path),
                    against.as_deref(),
                    &attach,
                    history.as_deref(),
                    out,
                );
            }
            let strict = junit_policy == JunitPolicyArg::RequireCompleteEvidence;
            if strict && format != Format::Junit {
                return Err(usage("--junit-policy applies to --format junit only"));
            }
            if declaration.is_some() && !strict {
                return Err(usage(
                    "--declaration needs --junit-policy require-complete-evidence",
                ));
            }
            if !strict {
                return report(&campaign_id, format, out_dir(out_path), out);
            }
            let campaign = stored_campaign(&campaign_id, &out_dir(out_path))?;
            let declaration = declaration.as_deref().map(read_declaration).transpose()?;
            let assessed_at = match assessed_at {
                Some(seconds) => seconds,
                None => now_seconds()?,
            };
            let (xml, code) = match &declaration {
                Some(declaration) => declared_junit(&campaign, declaration, assessed_at),
                None => strict_junit(&campaign),
            };
            write!(out, "{xml}")?;
            Ok(code)
        }
        Command::Declaration { path } => show_declaration(&path, out),
        Command::Scenarios {
            target,
            suite,
            format,
        } => list_scenarios(&target, suite.as_deref(), format, out),
        Command::View { path, kind, format } => {
            if matches!(kind, crate::ViewKind::Analysis) {
                let text = tokenscope_core::read_document(&path)
                    .map_err(|e| usage(format!("{}: {e}", path.display())))?;
                let (json, rendered) =
                    crate::analysis::document(&text, &path.display().to_string())?;
                match format {
                    ViewFormat::Json => writeln!(out, "{}", json.trim_end())?,
                    ViewFormat::Text => write!(out, "{rendered}")?,
                }
                return Ok(EXIT_OK);
            }
            let imported = crate::evidence_view::load(&path, kind).map_err(usage)?;
            match format {
                ViewFormat::Json => write!(out, "{}", render_view_json(&imported.view))?,
                ViewFormat::Text => {
                    write!(out, "{}", crate::evidence_view::render_text(&imported.view))?
                }
            }
            Ok(EXIT_OK)
        }
        Command::Tui {
            target,
            seed,
            count,
            suite,
            no_suite,
            extended,
            out: out_path,
            corpus,
            snapshot,
            import,
            compare,
            spec,
            assess,
            workers,
            scenario_timeout,
            attempts,
            worker_memory_mb,
            worker_cpu_seconds,
            worker_require,
            worker_allow_approximate,
        } => {
            if let Some(dir) = assess {
                return tui_assess(&dir, snapshot, out);
            }
            if let Some(path) = spec {
                return tui_preview(&path, snapshot, out);
            }
            if let Some(path) = import {
                return match compare {
                    Some(other) => tui_compare(&path, &other, snapshot, out),
                    None => tui_saved(&path, snapshot, out),
                };
            }
            let opts = tokenscope_tui::Options {
                target,
                seed,
                count,
                suite: suite_arg(&suite, no_suite)?,
                extended,
                out_dir: out_dir(out_path),
                corpus_dir: corpus_dir(corpus),
                program_dir: None,
                workers: crate::workers::allow_approximate(
                    crate::workers::options(
                        workers,
                        scenario_timeout,
                        attempts,
                        None,
                        (worker_memory_mb, worker_cpu_seconds, None),
                        &worker_require,
                    )?,
                    &worker_allow_approximate,
                )?
                .map(crate::workers::tui_plan)
                .transpose()?,
            };
            tui(opts, snapshot, out)
        }
        Command::Corpus { command } => corpus(command, out),
        Command::SbfRun {
            spec,
            format,
            sarif,
        } => sbf_run(&spec, &format, sarif.as_deref(), out),
        Command::SbfSession => sbf_session(out),
        Command::Scan {
            input,
            cluster,
            format,
            profile_only,
            idl,
        } => scan(
            &input,
            cluster.as_deref(),
            &format,
            profile_only,
            idl.as_deref(),
            out,
        ),
        Command::Serve { bind } => crate::serve::run(&bind, out),
        Command::ServeWorker => {
            crate::isolate::serve_worker(out).map_err(|e| CliError::Setup(e.to_string()))?;
            Ok(EXIT_OK)
        }
        Command::Chain {
            steps,
            format,
            out: file,
        } => crate::capabilities::run_chain_command(&steps, format, file.as_deref(), out),
        Command::Capabilities { command } => crate::capabilities::run(command, out),
        Command::ScenarioWorker => crate::workers::scenario_worker(),
        Command::CampaignWorker => crate::workers::campaign_worker(),
        Command::Assess { command } => crate::assess::run(command, out),
        Command::Jobs { command } => crate::r3::dashboard::run(command, out),
        Command::Runtime { command } => crate::r3::runtime::run(command, out),
        Command::Monitor { command } => crate::monitor::run(command, out),
        Command::Completion { shell } => {
            use clap::CommandFactory;
            clap_complete::generate(shell, &mut crate::Cli::command(), "tokenscope", out);
            Ok(EXIT_OK)
        }
    }
}

/// A built program file as seen by `doctor`.
struct ProgramFile {
    name: &'static str,
    path: PathBuf,
    /// `Ok((size, sha256))` or the read error.
    status: std::result::Result<(usize, String), String>,
}

fn programs_status() -> Vec<ProgramFile> {
    let dir = default_program_dir();
    [
        "demo_escrow_vulnerable.so",
        "demo_escrow_corrected.so",
        "demo_hook.so",
        "demo_forwarder.so",
    ]
    .into_iter()
    .map(|name| {
        let path = dir.join(name);
        let status = fs::read(&path)
            .map_err(|e| format!("{}: {e}", path.display()))
            .and_then(|bytes| {
                let hash = sha256_hex(&bytes);
                let checksum = format!("{hash}  {name}");
                if include_str!("../../../integration/fixtures/SHA256SUMS")
                    .lines()
                    .any(|line| line == checksum)
                {
                    Ok((bytes.len(), hash))
                } else {
                    Err(format!(
                        "{} differs from the pinned fixture",
                        path.display()
                    ))
                }
            });
        ProgramFile { name, path, status }
    })
    .collect()
}

fn on_path(binary: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|d| d.join(binary).is_file()))
}

fn doctor(out: &mut dyn Write) -> Result<i32> {
    let mut failed = false;
    writeln!(
        out,
        "TokenScope doctor (version {})",
        env!("CARGO_PKG_VERSION")
    )?;
    for p in programs_status() {
        match p.status {
            Ok((size, hash)) => writeln!(
                out,
                "[ok]   program {}: {size} bytes, sha256 {hash} ({})",
                p.name,
                p.path.display()
            )?,
            Err(e) => {
                failed = true;
                writeln!(
                    out,
                    "[FAIL] program {}: {e}\n       build with scripts/build-programs.sh",
                    p.name
                )?;
            }
        }
    }
    writeln!(
        out,
        "[ok]   bundled Token-2022 ELF sha256 {}",
        token_2022_elf_sha256()
    )?;
    match tokenscope_executor::self_check() {
        Ok(m) => writeln!(out, "[ok]   real Token-2022 execution: {m}")?,
        Err(e) => {
            failed = true;
            writeln!(out, "[FAIL] real Token-2022 execution: {e}")?;
        }
    }
    for tool in ["cargo-build-sbf", "rtk"] {
        writeln!(
            out,
            "[info] {tool}: {}",
            if on_path(tool) {
                "found on PATH"
            } else {
                "not found on PATH (only needed for development)"
            }
        )?;
    }
    writeln!(
        out,
        "{}",
        if failed {
            "doctor: problems found"
        } else {
            "doctor: environment OK"
        }
    )?;
    Ok(if failed { EXIT_SETUP } else { EXIT_OK })
}

fn inspect(
    target: Option<String>,
    extended: bool,
    specs: &[PathBuf],
    out: &mut dyn Write,
) -> Result<i32> {
    let engine = engine_with_specs(&read_specs(specs)?, extended);
    let targets = match target {
        Some(t) => resolve_targets(&t, &engine)?,
        None => engine.known_targets(),
    };
    for t in &targets {
        let Some(flavor) = EscrowFlavor::from_target_id(t) else {
            writeln!(out, "target: {} (registered generic SBF target)", field(t))?;
            continue;
        };
        writeln!(out, "target: {}", field(t))?;
        writeln!(
            out,
            "  behavior: {}",
            match flavor {
                EscrowFlavor::Vulnerable =>
                    "Deposit credits the nominal amount (assumes amount received == amount sent)",
                EscrowFlavor::Corrected =>
                    "Deposit credits the vault balance delta measured around the transfer",
            }
        )?;
        writeln!(out, "  program dir: {}", default_program_dir().display())?;
        writeln!(
            out,
            "  accounts: escrow_state (program-owned, 105 bytes), escrow_authority (PDA seeds [\"escrow\", state]), vault (Token-2022 account owned by the PDA), depositor_source, withdraw_destination, mint"
        )?;
        writeln!(
            out,
            "  instructions: init [0]; deposit [1, amount:u64 LE]; withdraw [2]"
        )?;
        writeln!(
            out,
            "  core suite: {}",
            builtin_suite(t)
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        )?;
        writeln!(
            out,
            "  extensions suite: {}",
            extension_suite(t)
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        )?;
        writeln!(
            out,
            "  profiles suite: {}",
            mint_profile_suite(t)
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
                .join(", ")
        )?;
    }
    writeln!(out, "\ninvariants:")?;
    let defs: Vec<_> = if extended {
        extended_catalog().to_vec()
    } else {
        catalog().to_vec()
    };
    for d in defs {
        writeln!(
            out,
            "  {} {}\n    expected: {}\n    preconditions: {}\n    exceptions: {}",
            d.id,
            d.name,
            d.expected,
            d.preconditions.join("; "),
            d.exceptions.join("; ")
        )?;
    }
    writeln!(
        out,
        "\nToken-2022 program: bundled mainnet-dump ELF, sha256 {}",
        token_2022_elf_sha256()
    )?;
    Ok(EXIT_OK)
}

fn exit_for(c: &Campaign) -> i32 {
    let t = c.totals();
    if t.setup_errors > 0 {
        EXIT_SETUP
    } else if t.invariant_violations > 0 {
        EXIT_VIOLATIONS
    } else {
        EXIT_OK
    }
}

/// How generated scenarios are produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Strategy {
    Random,
    Extended,
    Guided,
    Stateful,
}

fn parse_strategy(name: &str) -> Result<Strategy> {
    match name {
        "random" => Ok(Strategy::Random),
        "extended" => Ok(Strategy::Extended),
        "guided" => Ok(Strategy::Guided),
        "stateful" => Ok(Strategy::Stateful),
        other => Err(usage(format!(
            "unknown strategy `{other}`; expected random, extended, guided or stateful"
        ))),
    }
}

/// Status of a `run` that was cancelled. `run` has one job per target, in order: earlier jobs
/// are complete and keep their artifacts, the stopped job has none, later jobs never started.
fn cancelled_run(targets: &[String], stopped: usize, completed: &[PathBuf]) -> CliError {
    let total = targets.len();
    let mut message = String::from("campaign cancelled: results are incomplete");
    for (index, target) in targets.iter().enumerate() {
        let job = format!("\n  job {}/{total} {}: ", index + 1, field(target));
        message.push_str(&job);
        match completed.get(index) {
            Some(dir) => message.push_str(&format!("completed, artifacts {}", dir.display())),
            None if index == stopped => {
                message.push_str("cancelled before completion, no artifact written");
            }
            None => message.push_str("not started"),
        }
    }
    CliError::Setup(message)
}

/// Everything that defines a `run` campaign.
struct RunSpec {
    target: String,
    seed: u64,
    count: usize,
    jobs: usize,
    suite: SuiteSelection,
    strategy: Strategy,
    corpus: PathBuf,
    extended: bool,
    specs: Vec<PathBuf>,
    declaration: Option<Declaration>,
    workers: Option<crate::workers::WorkerOptions>,
    coverage_limit: Option<NonZeroUsize>,
}

/// Refuse a declared run for anything but the one built-in escrow the declaration names.
fn check_declared_target(target: &str, declaration: &Declaration) -> Result<()> {
    if EscrowFlavor::from_target_id(target).is_none() {
        return Err(usage(format!(
            "--declaration supports one built-in escrow target ({}), not `{}`",
            TARGETS.join(" or "),
            target
        )));
    }
    let declared = &declaration.profile.target.target_id;
    if declared != target {
        return Err(usage(format!(
            "declaration target_id is `{declared}`, but --target is `{target}`"
        )));
    }
    Ok(())
}

/// A refused checked campaign. Nothing ran and no artifact is written.
fn checked_err(error: CheckedCampaignError) -> CliError {
    match error {
        CheckedCampaignError::Preparation(_) => CliError::Setup(error.to_string()),
        CheckedCampaignError::UnsupportedTarget(_)
        // The mismatch quotes the declaration's own strings.
        | CheckedCampaignError::IdentityMismatch { .. } => usage(safe(&error.to_string())),
    }
}

fn generic_guided_scenarios(
    scenario: Scenario,
    cases: &[CorpusCase],
    slots: usize,
    seed: u64,
    count: usize,
) -> Vec<Scenario> {
    let compatible_corpus = |candidate: &Scenario| {
        candidate.target == scenario.target
            && candidate.mint == scenario.mint
            && candidate.extensions == scenario.extensions
            && candidate.initial_balance == scenario.initial_balance
            && candidate
                .actions
                .iter()
                .all(|action| scenario.actions.contains(action))
    };
    let mut rng = SplitMix64::new(seed);
    let mut seen = BTreeSet::from([scenario.id()]);
    let mut generated = Vec::new();
    let seeds = cases
        .iter()
        .map(|case| &case.scenario)
        .filter(|case| compatible_corpus(case))
        .chain(std::iter::once(&scenario));
    for base in seeds.filter(|base| {
        base.actions.iter().all(
            |action| matches!(action, Action::Generic { slot, .. } if usize::from(*slot) < slots),
        )
    }) {
        let lengths = base.actions.len();
        let start = rng.below(lengths as u64) as usize;
        for step in 0..lengths {
            let len = (start + step) % lengths + 1;
            let mut prefix = base.clone();
            prefix.actions.truncate(len);
            if seen.insert(prefix.id()) {
                generated.push(prefix);
                if generated.len() == count {
                    break;
                }
            }
        }
        if generated.len() == count {
            break;
        }
    }
    let mut scenarios = vec![scenario];
    scenarios.extend(generated);
    scenarios
}

/// Reserve the campaign's directory. Campaign IDs derive from the inputs, not the build or the
/// caller, so two different results can name the same directory: the earlier one is kept.
fn claim_campaign_directory(out_path: &Path, campaign: &Campaign) -> Result<()> {
    let directory = out_path.join(&campaign.id);
    let setup = |e: std::io::Error| CliError::Setup(format!("{}: {e}", directory.display()));
    fs::create_dir_all(out_path).map_err(setup)?;
    match fs::create_dir(&directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let parse = |text: &str| serde_json::from_str::<serde_json::Value>(text).ok();
            let saved = fs::read_to_string(directory.join("campaign.json")).ok();
            if saved.as_deref().and_then(parse) == parse(&campaign.to_json()) {
                Ok(())
            } else {
                Err(CliError::Setup(format!(
                    "{} already holds a different or unreadable campaign; it was not changed. \
                     Use another --out directory, or remove it first",
                    directory.display()
                )))
            }
        }
        Err(error) => Err(setup(error)),
    }
}

fn run_campaigns(
    spec: &RunSpec,
    out_path: PathBuf,
    out: &mut dyn Write,
    cancelled: &AtomicBool,
) -> Result<i32> {
    let jobs = NonZeroUsize::new(spec.jobs)
        .filter(|jobs| jobs.get() <= MAX_CAMPAIGN_JOBS)
        .ok_or_else(|| usage(format!("jobs must be between 1 and {MAX_CAMPAIGN_JOBS}")))?;

    let specs = read_specs(&spec.specs)?;
    let mut engine = engine_with_specs(&specs, spec.extended);
    if let Some(declaration) = &spec.declaration {
        check_declared_target(&spec.target, declaration)?;
        let requirements = PropertyRequirements::from_profile(&declaration.profile)
            .map_err(|e| usage(e.to_string()))?;
        engine = engine.with_property_requirements(requirements);
    }
    let targets = resolve_targets(&spec.target, &engine)?;
    let generic = specs
        .iter()
        .find(|(_, batch)| batch.config.target_id == spec.target);
    let guided = spec.strategy == Strategy::Guided;
    if (generic.is_none() || guided) && spec.count > MAX_GENERATED {
        return Err(usage(format!(
            "generated scenario count {} exceeds the limit of {MAX_GENERATED}",
            spec.count
        )));
    }
    if generic.is_none() && spec.suite == SuiteSelection::None && spec.count == 0 {
        return Err(usage(
            "nothing to run: enable the built-in suite or request generated scenarios",
        ));
    }
    let corpus_cases = if guided && (generic.is_none() || spec.count > 0) {
        Corpus::open(spec.corpus.clone())
            .list()
            .map_err(corpus_err)?
    } else {
        vec![]
    };
    let escrow_seeds: Vec<_> = corpus_cases
        .iter()
        .map(|case| &case.scenario)
        .filter(|scenario| {
            EscrowFlavor::from_target_id(&scenario.target).is_some()
                && !scenario
                    .actions
                    .iter()
                    .any(|action| matches!(action, Action::Generic { .. }))
        })
        .collect();
    let mut code = EXIT_OK;
    let mut completed = Vec::new();
    for (index, t) in targets.iter().enumerate() {
        let t = t.clone();
        if cancelled.load(Ordering::Relaxed) {
            return Err(cancelled_run(&targets, index, &completed));
        }
        let scenarios = if let Some((_, batch)) = generic {
            let scenario = batch.scenario.clone().ok_or_else(|| {
                usage(format!(
                    "spec for `{t}` must include a scenario for campaign execution"
                ))
            })?;
            if scenario.target != t {
                return Err(usage(format!("spec scenario target must be `{t}`")));
            }
            scenario.validate().map_err(|e| usage(e.to_string()))?;
            if guided && spec.count > 0 {
                generic_guided_scenarios(
                    scenario,
                    &corpus_cases,
                    batch.calls.len(),
                    spec.seed,
                    spec.count,
                )
            } else {
                vec![scenario]
            }
        } else {
            let mut scenarios = spec.suite.scenarios(&t);
            match spec.strategy {
                Strategy::Random => scenarios.extend(generate(spec.seed, spec.count, &t)),
                Strategy::Extended => {
                    scenarios.extend(generate_extended(spec.seed, spec.count, &t))
                }
                Strategy::Stateful => {
                    scenarios.extend(generate_stateful(spec.seed, spec.count, &t))
                }
                Strategy::Guided => {
                    // Seeds: both built-in suites and the corpus, so the batch complements them.
                    let mut seeds = SuiteSelection::All.scenarios(&t);
                    seeds.extend(escrow_seeds.iter().map(|&scenario| scenario.clone()));
                    let batch = generate_guided(spec.seed, spec.count, &t, &seeds);
                    writeln!(
                        out,
                        "guided generation: selected {} of {} candidates ({} redundant skipped); input-space coverage {}/{} cells (not code coverage)",
                        batch.scenarios.len(),
                        batch.candidates,
                        batch.redundant,
                        batch.coverage.universe_hit(),
                        tokenscope_scenarios::universe().len()
                    )?;
                    scenarios.extend(batch.scenarios);
                }
            }
            scenarios
        };
        let campaign = if let Some(opts) = &spec.workers {
            let declared = match &spec.declaration {
                Some(d) => Some((
                    &engine,
                    PropertyRequirements::from_profile(&d.profile)
                        .map_err(|e| usage(e.to_string()))?,
                )),
                None => None,
            };
            match crate::workers::run(
                opts,
                declared,
                &t,
                spec.seed,
                spec.extended,
                &scenarios,
                cancelled,
                &out_path,
                out,
            )? {
                crate::workers::Outcome::Complete(campaign) => Some(campaign),
                crate::workers::Outcome::Incomplete => return Ok(EXIT_SETUP),
            }
        } else if let Some(limit) = spec.coverage_limit {
            let observed = crate::workers::observing(&t, limit)?;
            observed.run_campaign_parallel(&t, spec.seed, &scenarios, jobs, cancelled)
        } else if spec.declaration.is_some() {
            engine
                .run_campaign_checked(&t, spec.seed, &scenarios, jobs, cancelled)
                .map_err(checked_err)?
        } else {
            engine.run_campaign_parallel(&t, spec.seed, &scenarios, jobs, cancelled)
        };
        let Some(campaign) = campaign else {
            return Err(cancelled_run(&targets, index, &completed));
        };
        claim_campaign_directory(&out_path, &campaign)?;
        let artifacts =
            write_artifacts(&campaign, &out_path).map_err(|e| CliError::Setup(e.to_string()))?;
        completed.push(artifacts.dir.clone());
        write!(out, "{}", render_text(&campaign))?;
        writeln!(out, "artifacts: {}\n", artifacts.dir.display())?;
        code = code.max(exit_for(&campaign).max(0));
    }
    // 3 (setup) outranks 1 (violations) outranks 0; max() on these codes preserves that order.
    Ok(code)
}

fn replay(
    path: &Path,
    against: Option<&Path>,
    extended: bool,
    specs: &[PathBuf],
    out: &mut dyn Write,
) -> Result<i32> {
    let scenario = Scenario::from_json(&read_file(path)?).map_err(|e| model_err(path, e))?;
    let baseline = against
        .map(|path| {
            let campaign =
                Campaign::from_json(&read_file(path)?).map_err(|e| model_err(path, e))?;
            campaign
                .runs
                .into_iter()
                .find(|run| run.scenario == scenario)
                .ok_or_else(|| {
                    usage(format!(
                        "{} does not contain scenario {}",
                        path.display(),
                        scenario.id()
                    ))
                })
        })
        .transpose()?;
    let engine = engine_with_specs(&read_specs(specs)?, extended);
    let run = engine.run_scenario(&scenario);
    let campaign = Campaign::new(scenario.target.clone(), scenario.seed, vec![run]);
    write!(out, "{}", render_text(&campaign))?;
    let code = exit_for(&campaign);
    if let Some(expected) = baseline
        && code != EXIT_SETUP
    {
        let actual = &campaign.runs[0];
        let expected_provenance = expected
            .trace
            .as_ref()
            .and_then(|trace| trace.provenance.as_ref());
        let actual_provenance = actual
            .trace
            .as_ref()
            .and_then(|trace| trace.provenance.as_ref());
        let (Some(expected_provenance), Some(actual_provenance)) =
            (expected_provenance, actual_provenance)
        else {
            return Err(CliError::NotReproduced(
                "execution provenance is unavailable for replay comparison".into(),
            ));
        };
        if [expected_provenance, actual_provenance]
            .iter()
            .any(|provenance| provenance.runtime_dependency_lock_sha256 == "unavailable")
        {
            return Err(CliError::NotReproduced(
                "execution provenance is unavailable for replay comparison".into(),
            ));
        }
        if expected_provenance != actual_provenance {
            return Err(CliError::NotReproduced(
                "execution provenance differs from the saved campaign".into(),
            ));
        }
        let expected_ids: BTreeSet<_> = expected.findings.iter().map(|f| &f.invariant_id).collect();
        let actual_ids: BTreeSet<_> = actual.findings.iter().map(|f| &f.invariant_id).collect();
        if expected.outcome != actual.outcome || expected_ids != actual_ids {
            return Err(CliError::NotReproduced(
                "replay outcome or invariant IDs differ from the saved campaign".into(),
            ));
        }
        writeln!(out, "replay evidence matches")?;
    }
    Ok(code)
}

fn minimize(
    path: &Path,
    out_path: Option<PathBuf>,
    max_attempts: usize,
    extended: bool,
    specs: &[PathBuf],
    out: &mut dyn Write,
) -> Result<i32> {
    if max_attempts > MAX_SHRINK_ATTEMPTS {
        return Err(usage(format!(
            "--max-attempts {max_attempts} exceeds the limit of {MAX_SHRINK_ATTEMPTS}"
        )));
    }
    let finding = Finding::from_json(&read_file(path)?).map_err(|e| model_err(path, e))?;
    let engine = engine_with_specs(&read_specs(specs)?, extended);
    let (minimized, report) = engine
        .minimize(&finding, ShrinkConfig { max_attempts })
        .map_err(|e| match e {
            ShrinkError::InvalidInput(m) => usage(m),
            other => CliError::NotReproduced(other.to_string()),
        })?;
    let dest = out_path.unwrap_or_else(|| PathBuf::from(format!("{}.min.json", path.display())));
    fs::write(&dest, minimized.to_json() + "\n")
        .map_err(|e| CliError::Setup(format!("cannot write {}: {e}", dest.display())))?;
    let m = report.minimized;
    writeln!(
        out,
        "minimized finding {} ({})",
        minimized.id, minimized.invariant_id
    )?;
    writeln!(
        out,
        "  original: {} action(s)  ->  minimized: {} action(s)",
        finding.reproduction.scenario.actions.len(),
        m.actions.len()
    )?;
    writeln!(
        out,
        "  executions: {} ({} accepted){}",
        report.attempts,
        report.accepted,
        if report.budget_exhausted {
            "  [budget exhausted: result may not be minimal]"
        } else {
            ""
        }
    )?;
    writeln!(out, "  minimized scenario {}:\n{}", m.id(), m.to_json())?;
    writeln!(out, "written: {}", dest.display())?;
    Ok(EXIT_OK)
}

fn valid_campaign_id(id: &str) -> bool {
    id.strip_prefix("cp_")
        .is_some_and(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn stored_campaign(id: &str, dir: &Path) -> Result<Campaign> {
    if !valid_campaign_id(id) {
        return Err(usage(format!(
            "`{id}` is not a campaign id (expected cp_ followed by 16 hex digits)"
        )));
    }
    let path = dir.join(id).join("campaign.json");
    let text = tokenscope_core::read_document(&path).map_err(|e| {
        usage(format!(
            "campaign {id} not found at {}: {e}",
            path.display()
        ))
    })?;
    Campaign::from_json(&text).map_err(|e| model_err(&path, e))
}

fn report(id: &str, format: Format, dir: PathBuf, out: &mut dyn Write) -> Result<i32> {
    let campaign = stored_campaign(id, &dir)?;
    match format {
        Format::Json => write!(out, "{}", render_json(&campaign))?,
        Format::Text => write!(out, "{}", render_text(&campaign))?,
        Format::Markdown => write!(out, "{}", render_markdown(&campaign))?,
        Format::Sarif => write!(out, "{}", render_sarif(&campaign))?,
        Format::Junit => write!(out, "{}", render_junit(&campaign))?,
    }
    Ok(EXIT_OK)
}

/// `report --analysis`: the usual report, then the read-only analysis of the same campaign.
fn report_with_analysis(
    id: &str,
    format: Format,
    dir: PathBuf,
    against: Option<&str>,
    attach: &[PathBuf],
    history: Option<&Path>,
    out: &mut dyn Write,
) -> Result<i32> {
    let campaign = stored_campaign(id, &dir)?;
    let other = against.map(|a| stored_campaign(a, &dir)).transpose()?;
    let analysis = crate::analysis::build(&crate::analysis::Inputs {
        campaign: &campaign,
        against: other.as_ref(),
        out_dir: &dir,
        attach,
        history,
    })?;
    match format {
        Format::Json => {
            let report: serde_json::Value = serde_json::from_str(&render_json(&campaign))
                .map_err(|e| CliError::Setup(e.to_string()))?;
            let doc = serde_json::json!({ "report": report, "analysis": analysis.json });
            writeln!(
                out,
                "{}",
                serde_json::to_string_pretty(&doc).map_err(|e| CliError::Setup(e.to_string()))?
            )?;
        }
        Format::Markdown => {
            write!(
                out,
                "{}\n## Analysis\n\n```text{}```\n",
                render_markdown(&campaign),
                analysis.text
            )?;
        }
        _ => write!(out, "{}{}", render_text(&campaign), analysis.text)?,
    }
    Ok(EXIT_OK)
}

/// The corpus cases checked in with the product. Only these are read, so a case someone added
/// to the directory is not listed as a predefined control.
const PREDEFINED_CASES: [&str; 2] = ["rc_57eb493188fffb5c", "rc_887f80cfe420065b"];

/// A base suite: whether it is wanted, how it is built and every suite that includes it.
type BaseSuite = (bool, fn(&str) -> Vec<Scenario>, &'static [&'static str]);

/// One predefined scenario. Its identity is the content hash the engine records.
#[derive(Serialize)]
struct InventoryEntry {
    scenario_id: String,
    name: String,
    target: String,
    suites: Vec<&'static str>,
    actions: Vec<InventoryAction>,
    corpus_case: Option<InventoryCase>,
}

#[derive(Serialize)]
struct InventoryAction {
    action: Action,
    expects_rejection: bool,
}

/// The expectation a checked-in corpus case records for its scenario.
#[derive(Serialize)]
struct InventoryCase {
    case_id: String,
    expected_outcome: OutcomeClass,
    expected_violations: Vec<String>,
}

#[derive(Serialize)]
struct Inventory {
    schema_version: u32,
    kind: &'static str,
    scenarios: Vec<InventoryEntry>,
    corpus_cases_not_installed: Vec<&'static str>,
}

fn inventory_entry(scenario: &Scenario) -> InventoryEntry {
    InventoryEntry {
        scenario_id: scenario.id(),
        name: scenario.name.clone(),
        target: scenario.target.clone(),
        suites: Vec::new(),
        actions: scenario
            .actions
            .iter()
            .map(|&action| InventoryAction {
                action,
                expects_rejection: action.expects_rejection(),
            })
            .collect(),
        corpus_case: None,
    }
}

/// The entry for a scenario, added in first-seen order.
fn entry_for<'a>(
    entries: &'a mut Vec<InventoryEntry>,
    scenario: &Scenario,
) -> &'a mut InventoryEntry {
    let id = scenario.id();
    let index = entries
        .iter()
        .position(|entry| entry.scenario_id == id && entry.target == scenario.target)
        .unwrap_or_else(|| {
            entries.push(inventory_entry(scenario));
            entries.len() - 1
        });
    &mut entries[index]
}

/// Build the inventory from the fixed suites and the checked-in cases. It constructs no engine,
/// loads no program, generates nothing and writes nothing.
fn inventory(target: &str, suite: Option<&str>, corpus: &Path) -> Result<Inventory> {
    let targets: Vec<&str> = if target == "demo-escrow" {
        TARGETS.to_vec()
    } else {
        TARGETS
            .iter()
            .copied()
            .filter(|known| *known == target)
            .collect()
    };
    if targets.is_empty() {
        return Err(usage(format!(
            "the inventory covers the built-in controls only: demo-escrow, {}",
            TARGETS.join(", ")
        )));
    }
    // Which base suites to list, and whether to add the corpus cases.
    let (core, extensions, profiles, cases) = match suite {
        None => (true, true, true, true),
        Some("core") => (true, false, false, false),
        Some("extensions") => (false, true, false, false),
        Some("profiles") => (false, false, true, false),
        Some("all") => (true, true, false, false),
        Some("full") => (true, true, true, false),
        Some("corpus") => (false, false, false, true),
        Some(other) => {
            return Err(usage(format!(
                "unknown suite `{other}`; expected core, extensions, profiles, all, full or corpus"
            )));
        }
    };
    let mut entries = Vec::new();
    for &target in &targets {
        let base: [BaseSuite; 3] = [
            (core, builtin_suite, &["core", "all", "full"]),
            (extensions, extension_suite, &["extensions", "all", "full"]),
            (profiles, mint_profile_suite, &["profiles", "full"]),
        ];
        for (_, build, membership) in base.into_iter().filter(|(wanted, ..)| *wanted) {
            for scenario in build(target) {
                let entry = entry_for(&mut entries, &scenario);
                for name in membership {
                    if !entry.suites.contains(name) {
                        entry.suites.push(name);
                    }
                }
            }
        }
    }
    let mut not_installed = Vec::new();
    if cases {
        let corpus = Corpus::open(corpus.to_path_buf());
        for id in PREDEFINED_CASES {
            match corpus.get(id) {
                Ok(case) if targets.contains(&case.scenario.target.as_str()) => {
                    let entry = entry_for(&mut entries, &case.scenario);
                    entry.suites.push("corpus");
                    entry.corpus_case = Some(InventoryCase {
                        case_id: case.id,
                        expected_outcome: case.expect.outcome,
                        expected_violations: case.expect.violated,
                    });
                }
                Ok(_) => {}
                Err(CorpusError::NotFound(_)) => not_installed.push(id),
                Err(error) => return Err(corpus_err(error)),
            }
        }
    }
    Ok(Inventory {
        schema_version: 1,
        kind: "scenario_inventory",
        scenarios: entries,
        corpus_cases_not_installed: not_installed,
    })
}

fn list_scenarios(
    target: &str,
    suite: Option<&str>,
    format: ViewFormat,
    out: &mut dyn Write,
) -> Result<i32> {
    let inventory = inventory(target, suite, Path::new(DEFAULT_CORPUS))?;
    if format == ViewFormat::Json {
        let json =
            serde_json::to_string_pretty(&inventory).map_err(|e| CliError::Setup(e.to_string()))?;
        writeln!(out, "{json}")?;
        return Ok(EXIT_OK);
    }
    for entry in &inventory.scenarios {
        writeln!(
            out,
            "{}  {}  {}  [{}]",
            entry.scenario_id,
            entry.target,
            entry.name,
            entry.suites.join(",")
        )?;
        let actions: Vec<String> = entry
            .actions
            .iter()
            .map(|step| {
                let marker = if step.expects_rejection {
                    " (rejection expected)"
                } else {
                    ""
                };
                format!("{:?}{marker}", step.action)
            })
            .collect();
        writeln!(out, "  actions: {}", actions.join("; "))?;
        match &entry.corpus_case {
            Some(case) => writeln!(
                out,
                "  expectation: {:?}, violated {:?} (case {})",
                case.expected_outcome, case.expected_violations, case.case_id
            )?,
            None => writeln!(out, "  expectation: no outcome recorded")?,
        }
    }
    writeln!(
        out,
        "{} scenario(s); nothing was run",
        inventory.scenarios.len()
    )?;
    for id in &inventory.corpus_cases_not_installed {
        writeln!(out, "not installed: {id} (under {DEFAULT_CORPUS})")?;
    }
    Ok(EXIT_OK)
}

/// A validated PROFILE-1 declaration and the digest of the bytes it was read from.
struct Declaration {
    profile: CompatibilityProfile,
    sha256: String,
}

/// Read and validate a declaration. The Framework owns the rules. Only campaign scope has an
/// evaluator, so a batch declaration is refused here and not silently ignored.
fn read_declaration(path: &Path) -> Result<Declaration> {
    let text = read_file(path)?;
    let profile = CompatibilityProfile::from_json(&text).map_err(|e| model_err(path, e))?;
    PropertyRequirements::from_profile(&profile).map_err(|e| model_err(path, e))?;
    Ok(Declaration {
        profile,
        sha256: evidence_sha256(text.as_bytes()),
    })
}

fn now_seconds() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|e| CliError::Setup(format!("system clock is before 1970: {e}")))
}

fn show_declaration(path: &Path, out: &mut dyn Write) -> Result<i32> {
    let Declaration { profile, sha256 } = read_declaration(path)?;
    writeln!(out, "valid PROFILE-1 declaration")?;
    writeln!(
        out,
        "{}",
        safe(&format!(
            "declaration  {} {}",
            field(&profile.profile.id),
            field(&profile.profile.version)
        ))
    )?;
    writeln!(out, "{}", safe(&format!("sha256       {sha256}")))?;
    writeln!(
        out,
        "{}",
        safe(&format!(
            "target       {} program {} elf {}",
            field(&profile.target.target_id),
            field(&profile.target.program_id),
            field(&profile.target.elf_sha256)
        ))
    )?;
    writeln!(
        out,
        "{}",
        safe(&format!(
            "runtime      {} {} lock {}",
            field(&profile.runtime.name),
            field(&profile.runtime.version),
            field(&profile.runtime.dependency_lock_sha256)
        ))
    )?;
    if let ProfileScope::Campaign { scenario_ids, .. } = &profile.scope {
        writeln!(
            out,
            "{}",
            safe(&format!("scenarios    {}", scenario_ids.join(" ")))
        )?;
    }
    for required in &profile.required_properties {
        let positions: Vec<String> = required.positions.iter().map(u32::to_string).collect();
        writeln!(
            out,
            "{}",
            safe(&format!(
                "requires     {} {} at step(s) {}{}",
                field(&required.property.property_id),
                field(&required.property.definition_version),
                positions.join(", "),
                if required.allow_inapplicable {
                    " (evidenced exclusion allowed)"
                } else {
                    ""
                }
            ))
        )?;
    }
    for exclusion in &profile.exclusions {
        writeln!(
            out,
            "{}",
            safe(&format!(
                "excludes     {}: {}",
                exclusion.subject, exclusion.reason
            ))
        )?;
    }
    writeln!(
        out,
        "{}",
        safe(&format!(
            "valid        from {} until {} (unix seconds, end exclusive)",
            profile.validity.not_before, profile.validity.expires_at
        ))
    )?;
    writeln!(
        out,
        "A declaration states requirements. It is not evidence and verifies nothing."
    )?;
    Ok(EXIT_OK)
}

/// Text for an XML attribute or element.
fn xml_escape(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&apos;".to_string(),
            c if c.is_control() => " ".to_string(),
            c => c.to_string(),
        })
        .collect()
}

/// Whether each run's recorded evidence is complete, and separately whether it was satisfied,
/// as the Framework's property catalog counts them.
fn run_evidence_states(campaign: &Campaign) -> Vec<(&'static str, &'static str)> {
    let catalog = campaign.property_evidence_catalog().ok();
    campaign
        .runs
        .iter()
        .enumerate()
        .map(|(index, run)| {
            let declared = run
                .trace
                .as_ref()
                .is_some_and(|trace| trace.required_property_evidence.is_some());
            let entries = catalog
                .as_ref()
                .and_then(|catalog| catalog.runs.get(index))
                .and_then(|run| run.properties.value())
                .filter(|entries| !entries.is_empty());
            let Some(entries) = entries else {
                let completeness = if declared {
                    "unavailable"
                } else {
                    "undeclared"
                };
                return (completeness, "not established");
            };
            let complete = entries.iter().all(|entry| entry.counts.is_complete());
            let satisfaction = if entries.iter().any(|entry| entry.counts.violated != 0) {
                "violated"
            } else if complete && entries.iter().any(|entry| entry.counts.held != 0) {
                "held"
            } else {
                "not established"
            };
            (
                if complete { "complete" } else { "incomplete" },
                satisfaction,
            )
        })
        .collect()
}

/// The Framework's evidence result for one declaration. Runtime, issuer policy and target are
/// not observed here, so only the evidence result is used and no compatibility disposition is
/// claimed. The validity window is judged at `assessed_at`.
fn declared_scope(campaign: &Campaign, profile: &CompatibilityProfile, assessed_at: u64) -> String {
    if assessed_at < profile.validity.not_before || assessed_at >= profile.validity.expires_at {
        return "outside_validity_window".into();
    }
    let unobserved = ObservedProfileContext {
        target: Evidence::Unavailable,
        runtime: Evidence::Unavailable,
        issuer_policy: Evidence::Unavailable,
        scope: Evidence::Unavailable,
    };
    let evidence = campaign
        .assess_compatibility_profile(profile, &unobserved, assessed_at)
        .ok()
        .map(|scoped| scoped.assessment.evidence);
    match evidence {
        Some(Evidence::Observed { value }) => serde_json::to_value(value)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_else(|| "unavailable".into()),
        Some(Evidence::Missing) => "missing".into(),
        _ => "unavailable".into(),
    }
}

/// The gate over every run, declared or not. A passing declared subset hides nothing.
fn disposition_reasons(campaign: &Campaign, scope: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    if scope != "satisfied" {
        reasons.push(format!("declared scope is not satisfied: {scope}"));
    }
    if campaign.runs.is_empty() {
        reasons.push("the campaign has no runs".to_string());
    }
    let has = |class: OutcomeClass| campaign.runs.iter().any(|run| run.outcome == class);
    if has(OutcomeClass::SetupError) {
        reasons.push("a run had a setup error".into());
    }
    if has(OutcomeClass::ExecutionFailure) {
        reasons.push("a run was rejected unexpectedly".into());
    }
    if has(OutcomeClass::InvariantViolation)
        || campaign.runs.iter().any(|run| !run.findings.is_empty())
        || run_evidence_states(campaign)
            .iter()
            .any(|(_, satisfaction)| *satisfaction == "violated")
    {
        reasons.push("a run recorded a violation".into());
    }
    reasons
}

/// One gate suite appended to a JUnit report: its properties and one test case per gate.
fn gate_suite(
    xml: &mut String,
    properties: &[(String, String)],
    gates: &[(&str, &str, &[String])],
) {
    let failures = gates
        .iter()
        .filter(|(.., reasons)| !reasons.is_empty())
        .count();
    let mut suite = format!(
        "  <testsuite name=\"tokenscope.required-evidence\" tests=\"{}\" failures=\"{failures}\" errors=\"0\" skipped=\"0\">\n    <properties>\n",
        gates.len()
    );
    for (name, value) in properties {
        suite.push_str(&format!(
            "      <property name=\"{}\" value=\"{}\"/>\n",
            xml_escape(name),
            xml_escape(value)
        ));
    }
    suite.push_str("    </properties>\n");
    for (name, kind, reasons) in gates {
        suite.push_str(&format!(
            "    <testcase classname=\"tokenscope\" name=\"{name}\">\n"
        ));
        if !reasons.is_empty() {
            suite.push_str(&format!(
                "      <failure type=\"{kind}\">{}</failure>\n",
                xml_escape(&reasons.join("; "))
            ));
        }
        suite.push_str("    </testcase>\n");
    }
    suite.push_str("  </testsuite>\n");
    let end = xml.rfind("</testsuites>").unwrap_or(xml.len());
    xml.insert_str(end, &suite);
}

fn run_state_properties(campaign: &Campaign) -> Vec<(String, String)> {
    let mut properties = vec![(
        "tokenscope.junit_policy".to_string(),
        "require-complete-evidence".to_string(),
    )];
    for (index, (completeness, satisfaction)) in
        run_evidence_states(campaign).into_iter().enumerate()
    {
        properties.push((
            format!("tokenscope.run.{index}.completeness"),
            completeness.into(),
        ));
        properties.push((
            format!("tokenscope.run.{index}.satisfaction"),
            satisfaction.into(),
        ));
    }
    properties
}

/// Strict JUnit against a declaration: the historical test cases, then declared-scope
/// satisfaction and campaign disposition as two separate results. Returns the report and the
/// exit code.
fn declared_junit(
    campaign: &Campaign,
    declaration: &Declaration,
    assessed_at: u64,
) -> (String, i32) {
    let Declaration { profile, sha256 } = declaration;
    let mut xml = render_junit(campaign);
    let scope = declared_scope(campaign, profile, assessed_at);
    let scope_reasons: Vec<String> = (scope != "satisfied")
        .then(|| format!("declared scope is not satisfied: {scope}"))
        .into_iter()
        .collect();
    let reasons = disposition_reasons(campaign, &scope);
    let disposition = if reasons.is_empty() {
        "accepted"
    } else {
        "not_accepted"
    };
    let mut properties = run_state_properties(campaign);
    properties.extend(
        [
            (
                "tokenscope.declaration",
                format!("{} {}", profile.profile.id, profile.profile.version),
            ),
            ("tokenscope.declaration.sha256", sha256.clone()),
            (
                "tokenscope.declaration.assessed_at",
                assessed_at.to_string(),
            ),
            (
                "tokenscope.declaration.not_verified",
                "runtime name and version, issuer policy, exclusions".into(),
            ),
            ("tokenscope.declared_scope", scope),
            ("tokenscope.campaign_disposition", disposition.into()),
        ]
        .map(|(name, value)| (name.to_string(), value)),
    );
    gate_suite(
        &mut xml,
        &properties,
        &[
            ("declared scope", "declared-scope", &scope_reasons),
            ("campaign disposition", "campaign-disposition", &reasons),
        ],
    );
    let code = if campaign.totals().setup_errors > 0 {
        EXIT_SETUP
    } else if reasons.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATIONS
    };
    (xml, code)
}

/// The Framework's strict JUnit report, followed by one suite that records the selected policy
/// and gates the campaign as a whole. Returns the report and the exit code.
fn strict_junit(campaign: &Campaign) -> (String, i32) {
    let mut xml = render_junit_with_policy(campaign, JunitPolicy::RequireCompleteEvidence);
    let setup_error = xml.contains("<error ");
    let mut reasons = Vec::new();
    if campaign.runs.is_empty() {
        reasons.push("the campaign has no runs".to_string());
    }
    if setup_error {
        reasons.push("a run had a setup error".into());
    }
    if xml.contains("<failure ") {
        reasons.push("a run failed or did not establish its required evidence".into());
    }
    if xml.contains("<skipped ") {
        reasons.push("a run was rejected, so its evidence is not established".into());
    }
    let mut properties = run_state_properties(campaign);
    properties.push((
        "tokenscope.declaration".into(),
        "none: only the campaign's own recorded requirements were applied".into(),
    ));
    gate_suite(
        &mut xml,
        &properties,
        &[("required evidence gate", "required-evidence", &reasons)],
    );
    let code = if setup_error {
        EXIT_SETUP
    } else if reasons.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATIONS
    };
    (xml, code)
}

fn corpus(cmd: CorpusCommand, out: &mut dyn Write) -> Result<i32> {
    match cmd {
        CorpusCommand::List { corpus } => {
            let cases = Corpus::open(corpus_dir(corpus))
                .list()
                .map_err(corpus_err)?;
            if cases.is_empty() {
                writeln!(out, "corpus is empty")?;
            }
            for c in cases {
                writeln!(
                    out,
                    "{}  {}  {:?}  violated={:?}  {}",
                    field(&c.id),
                    field(&c.scenario.target),
                    c.expect.outcome,
                    c.expect.violated,
                    safe(&c.description)
                )?;
            }
            Ok(EXIT_OK)
        }
        CorpusCommand::Replay {
            case_id,
            all,
            corpus,
            extended,
            specs,
        } => {
            let corpus = Corpus::open(corpus_dir(corpus));
            let cases = match (case_id, all) {
                (Some(id), false) => vec![corpus.get(&id).map_err(corpus_err)?],
                (None, true) => corpus.list().map_err(corpus_err)?,
                _ => return Err(usage("give a case id or --all")),
            };
            if cases.is_empty() {
                return Err(usage("corpus is empty; nothing to replay"));
            }
            let specs = read_specs(&specs)?;
            let (mut mismatches, mut setup) = (0, 0);
            for case in &cases {
                let mut engine = engine_with_specs(&specs, extended || case.extended);
                if engine.resolve_adapter(&case.scenario.target).is_none()
                    && let Some(path) = &case.target_spec
                {
                    let stored = read_specs(&[PathBuf::from(path)])?;
                    let (_, spec) = stored.into_iter().next().expect("one requested spec");
                    if spec.config.target_id != case.scenario.target {
                        return Err(usage(format!(
                            "case {} target does not match its stored spec",
                            case.id
                        )));
                    }
                    engine.register_sbf_target(spec);
                }
                let r = replay_case(&engine, case);
                if r.actual.outcome == OutcomeClass::SetupError {
                    setup += 1;
                }
                if !r.ok {
                    mismatches += 1;
                }
                writeln!(
                    out,
                    "{} {}  expected {:?}/{:?}  actual {:?}/{:?}",
                    if r.ok { "PASS" } else { "FAIL" },
                    r.case_id,
                    case.expect.outcome,
                    case.expect.violated,
                    r.actual.outcome,
                    r.actual.violated
                )?;
            }
            writeln!(out, "{} case(s), {} mismatch(es)", cases.len(), mismatches)?;
            Ok(if setup > 0 {
                EXIT_SETUP
            } else if mismatches > 0 {
                EXIT_NOT_REPRODUCED
            } else {
                EXIT_OK
            })
        }
        CorpusCommand::Add {
            scenario_file,
            description,
            corpus,
            extended,
            specs,
        } => {
            let scenario = Scenario::from_json(&read_file(&scenario_file)?)
                .map_err(|e| model_err(&scenario_file, e))?;
            let specs = read_specs(&specs)?;
            let engine = engine_with_specs(&specs, extended);
            let run = engine.run_scenario(&scenario);
            if run.outcome == OutcomeClass::SetupError {
                return Err(CliError::Setup(format!(
                    "refusing to save a case whose setup failed: {}",
                    safe(&run.setup_error.unwrap_or_default())
                )));
            }
            let mut case = CorpusCase::new(description, scenario, Expectation::from_run(&run))
                .with_extended(extended);
            if let Some((path, _)) = specs
                .iter()
                .find(|(_, spec)| spec.config.target_id == run.scenario.target)
            {
                let path = fs::canonicalize(path)?;
                let path = path
                    .to_str()
                    .ok_or_else(|| usage("spec path must be UTF-8"))?;
                case = case.with_target_spec(path);
            }
            let path = Corpus::open(corpus_dir(corpus))
                .add(&case)
                .map_err(corpus_err)?;
            writeln!(
                out,
                "saved {} ({:?}, violated={:?}) -> {}",
                case.id,
                case.expect.outcome,
                case.expect.violated,
                path.display()
            )?;
            Ok(EXIT_OK)
        }
    }
}

/// Rows of a comparison snapshot: enough for the whole page before empty rows are dropped.
const COMPARISON_SNAPSHOT_ROWS: u16 = 2_000;

/// Compare two trusted saved campaigns. Both files are read and validated, never executed.
fn tui_compare(
    left: &Path,
    right: &Path,
    snapshot: Option<String>,
    out: &mut dyn Write,
) -> Result<i32> {
    use tokenscope_tui::Screen;
    let load =
        |path: &Path| crate::evidence_view::load(path, crate::ViewKind::Campaign).map_err(usage);
    let app = tokenscope_tui::App::from_comparison(load(left)?, load(right)?).map_err(usage)?;
    match snapshot {
        Some(name) => {
            let screen =
                Screen::parse(&name).ok_or_else(|| usage(format!("unknown screen `{name}`")))?;
            let page = tokenscope_tui::snapshot_saved(app, screen, 140, COMPARISON_SNAPSHOT_ROWS);
            write!(out, "{}", without_padding(&page))?;
        }
        None => {
            tokenscope_tui::run_interactive_saved(app)
                .map_err(|e| CliError::Setup(format!("terminal error: {e}")))?;
        }
    }
    Ok(EXIT_OK)
}

/// Keep one of each run of empty bordered rows, so a tall snapshot ends where its text does.
fn without_padding(page: &str) -> String {
    let mut kept = String::with_capacity(page.len());
    let mut previous_empty = false;
    for line in page.lines() {
        let empty = line.trim_matches(['│', ' ']).is_empty();
        if !(empty && previous_empty) {
            kept.push_str(line);
            kept.push('\n');
        }
        previous_empty = empty;
    }
    kept
}

/// Display a trusted saved campaign. The file is read and validated, never executed.
/// `tui --spec`: a read-only preview. Nothing is deployed or executed.
fn tui_assess(dir: &Path, snapshot: Option<String>, out: &mut dyn Write) -> Result<i32> {
    let pages = crate::assess::pages_from_dir(dir)?
        .into_iter()
        .map(|(name, text)| tokenscope_tui::DocumentPage { name, text })
        .collect::<Vec<_>>();
    let app = tokenscope_tui::App::from_documents(dir.display().to_string(), pages);
    match snapshot.as_deref() {
        Some(n) => {
            let mut app = app;
            let page: usize = n
                .parse()
                .map_err(|_| usage(format!("--assess takes a page number, not `{n}`")))?;
            let count = app.document.as_ref().map_or(0, |d| d.pages.len());
            if page == 0 || page > count {
                return Err(usage(format!(
                    "page {page} does not exist; there are {count}"
                )));
            }
            if let Some(d) = app.document.as_mut() {
                d.page = page - 1;
            }
            let page = tokenscope_tui::snapshot_saved(
                app,
                tokenscope_tui::Screen::Dashboard,
                140,
                COMPARISON_SNAPSHOT_ROWS,
            );
            write!(out, "{}", without_padding(&page))?;
        }
        None => {
            tokenscope_tui::run_interactive_saved(app)
                .map_err(|e| CliError::Setup(format!("terminal error: {e}")))?;
        }
    }
    Ok(EXIT_OK)
}

fn tui_preview(path: &Path, snapshot: Option<String>, out: &mut dyn Write) -> Result<i32> {
    let preview = tokenscope_tui::driver::load_preview(path, env!("TOKENSCOPE_BUILD_LOCK_SHA256"))
        .map_err(usage)?;
    let app = tokenscope_tui::App::from_preview(preview);
    match snapshot.as_deref() {
        Some("preview") => {
            let page = tokenscope_tui::snapshot_saved(
                app,
                tokenscope_tui::Screen::Dashboard,
                140,
                COMPARISON_SNAPSHOT_ROWS,
            );
            write!(out, "{}", without_padding(&page))?;
        }
        Some(other) => {
            return Err(usage(format!(
                "--spec has one screen, `preview`, not `{other}`"
            )));
        }
        None => {
            tokenscope_tui::run_interactive_saved(app)
                .map_err(|e| CliError::Setup(format!("terminal error: {e}")))?;
        }
    }
    Ok(EXIT_OK)
}

fn tui_saved(path: &Path, snapshot: Option<String>, out: &mut dyn Write) -> Result<i32> {
    use tokenscope_tui::Screen;
    let imported = crate::evidence_view::load(path, crate::ViewKind::Campaign).map_err(usage)?;
    let app = tokenscope_tui::App::from_saved(imported)
        .map_err(|error| usage(format!("{}: {error}", path.display())))?;
    match snapshot {
        Some(name) => {
            let screen =
                Screen::parse(&name).ok_or_else(|| usage(format!("unknown screen `{name}`")))?;
            write!(
                out,
                "{}",
                tokenscope_tui::snapshot_saved(app, screen, 140, 40)
            )?;
        }
        None => {
            tokenscope_tui::run_interactive_saved(app)
                .map_err(|e| CliError::Setup(format!("terminal error: {e}")))?;
        }
    }
    Ok(EXIT_OK)
}

fn tui(
    opts: tokenscope_tui::Options,
    snapshot: Option<String>,
    out: &mut dyn Write,
) -> Result<i32> {
    use tokenscope_tui::Screen;
    if opts.count > MAX_GENERATED {
        return Err(usage(format!(
            "generated scenario count {} exceeds the limit of {MAX_GENERATED}",
            opts.count
        )));
    }
    if opts.suite == SuiteSelection::None && opts.count == 0 {
        return Err(usage(
            "nothing to run: enable the built-in suite or request generated scenarios",
        ));
    }
    if resolve_targets(&opts.target, &Engine::new())?.len() != 1 {
        return Err(usage(
            "the TUI runs one target at a time; press `t` inside it to toggle",
        ));
    }
    match snapshot {
        Some(name) => {
            let screen =
                Screen::parse(&name).ok_or_else(|| usage(format!("unknown screen `{name}`")))?;
            write!(out, "{}", tokenscope_tui::snapshot(opts, screen, 140, 40))?;
            Ok(EXIT_OK)
        }
        None => {
            tokenscope_tui::run_interactive(opts)
                .map_err(|e| CliError::Setup(format!("terminal error: {e}")))?;
            Ok(EXIT_OK)
        }
    }
}

fn sbf_run(
    spec_path: &Path,
    format: &str,
    sarif: Option<&Path>,
    out: &mut dyn Write,
) -> Result<i32> {
    if !matches!(format, "json" | "text") {
        return Err(usage(format!(
            "unknown format `{format}`; expected json or text"
        )));
    }
    let text = read_file(spec_path)?;
    let batch: GenericBatchSpec = serde_json::from_str(&text).map_err(|e| {
        usage(format!(
            "{}: invalid generic SBF spec: {e}",
            spec_path.display()
        ))
    })?;
    let calls = batch.calls.clone();
    let check_count = batch.checks.len();
    let adapter = GenericSbfAdapter::new(batch);
    let output = adapter
        .execute_batch()
        .map_err(|e| CliError::Setup(e.to_string()))?;

    if let Some(path) = sarif {
        let spec_uri = spec_path.display().to_string().replace('\\', "/");
        let log = findings_to_sarif(&output.findings, &spec_uri);
        let body =
            serde_json::to_string_pretty(&log).map_err(|e| CliError::Setup(e.to_string()))?;
        fs::write(path, body)
            .map_err(|e| CliError::Setup(format!("cannot write {}: {e}", path.display())))?;
    }

    if format == "text" {
        writeln!(out, "target {}", field(&output.target_id))?;
        for (i, (call, step)) in calls.iter().zip(&output.steps).enumerate() {
            let name = call.fn_name.as_deref().unwrap_or("call");
            let name = field(name);
            let line = format!(
                "step {i} {name}: {} ({} CU){}",
                step.status,
                step.compute_units,
                if step.revert_reason.is_empty() {
                    String::new()
                } else {
                    format!(" {}", step.revert_reason)
                }
            );
            writeln!(out, "{}", safe(&line))?;
            for f in step.value_flows.iter().filter(|f| f.delta != 0) {
                writeln!(
                    out,
                    "  {:<24} {:<9} {:<7} {} -> {} ({:+})",
                    field(&f.account),
                    field(&f.kind),
                    field(&f.asset),
                    f.before,
                    f.after,
                    f.delta
                )?;
            }
        }
        writeln!(
            out,
            "configured checks {check_count} | findings {}",
            output.findings.len()
        )?;
        if check_count > 0 {
            writeln!(
                out,
                "per-check applicability is unavailable in the batch result"
            )?;
        }
        for f in &output.findings {
            let title = format!("{} [{}] {}", f.rule_id, f.severity, f.title);
            writeln!(out, "{}", safe(&title))?;
            writeln!(out, "  {}", safe(&f.message))?;
            if let Some(loc) = &f.location {
                writeln!(out, "  at {}:{}", safe(&loc.uri), loc.line)?;
            }
        }
    } else {
        writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&output).map_err(|e| CliError::Setup(e.to_string()))?
        )?;
    }
    out.flush()?;
    Ok(if output.findings.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATIONS
    })
}

fn sbf_session(out: &mut dyn Write) -> Result<i32> {
    let stdin = io::stdin();
    let mut handler = SbfRpcHandler::new();
    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: SbfRpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                writeln!(
                    out,
                    "__RPC__:{}",
                    serde_json::json!({ "id": 0, "ok": false, "error": format!("malformed request: {e}") })
                )?;
                out.flush()?;
                continue;
            }
        };
        let (resp, should_exit) = handler.handle(req);
        writeln!(out, "__RPC__:{resp}")?;
        out.flush()?;
        if should_exit {
            break;
        }
    }
    Ok(EXIT_OK)
}

fn scan(
    input: &str,
    cluster: Option<&str>,
    format: &str,
    profile_only: bool,
    idl: Option<&Path>,
    out: &mut dyn Write,
) -> Result<i32> {
    use tokenscope_scan::{ScanOptions, ScanStatus, id::Cluster, rpc::HttpRpc};
    let idl_override = match idl {
        None => None,
        Some(p) => Some(
            serde_json::from_str(&read_file(p)?)
                .map_err(|e| usage(format!("{}: invalid IDL JSON: {e}", p.display())))?,
        ),
    };
    if !matches!(format, "json" | "text") {
        return Err(usage(format!(
            "unknown format `{format}`; expected text or json"
        )));
    }
    let cluster = match cluster {
        None => None,
        Some(c) => Some(Cluster::from_hint(c).ok_or_else(|| {
            usage(format!(
                "unknown cluster `{c}`; expected mainnet, devnet or testnet"
            ))
        })?),
    };
    let report = tokenscope_scan::scan(
        input,
        &HttpRpc::from_env(),
        &ScanOptions {
            cluster,
            profile_only,
            idl_override,
        },
    );
    if format == "json" {
        writeln!(
            out,
            "{}",
            serde_json::to_string_pretty(&report).map_err(|e| CliError::Setup(e.to_string()))?
        )?;
    } else {
        write!(out, "{}", tokenscope_scan::render_text(&report))?;
    }
    out.flush()?;
    Ok(match report.status {
        ScanStatus::Program => {
            if report
                .autoscan
                .as_ref()
                .is_some_and(|a| a.has_actionable_findings())
            {
                EXIT_VIOLATIONS
            } else {
                EXIT_OK
            }
        }
        ScanStatus::RpcError => EXIT_SETUP,
        _ => EXIT_USAGE,
    })
}

#[cfg(test)]
mod cancellation_tests {
    //! A cancelled `run` is reported as incomplete and writes no artifact for the stopped job.

    use super::*;

    fn spec(target: &str) -> RunSpec {
        RunSpec {
            target: target.into(),
            seed: 0,
            count: 0,
            jobs: 2,
            suite: SuiteSelection::Core,
            strategy: Strategy::Random,
            corpus: PathBuf::from(DEFAULT_CORPUS),
            extended: false,
            specs: Vec::new(),
            declaration: None,
            workers: None,
            coverage_limit: None,
        }
    }

    #[test]
    fn a_cancelled_run_writes_nothing_and_lists_every_job() {
        let dir = tempfile::tempdir().unwrap();
        let out_dir = dir.path().join("out");
        let mut out = Vec::new();
        let flag = AtomicBool::new(true);
        let error = run_campaigns(&spec("demo-escrow"), out_dir.clone(), &mut out, &flag)
            .expect_err("a cancelled run is not a success");
        assert_eq!(error.exit_code(), EXIT_SETUP);
        let message = error.to_string();
        assert!(message.contains("results are incomplete"), "{message}");
        assert!(
            message.contains("job 1/2 demo-escrow-vulnerable: cancelled before completion"),
            "{message}"
        );
        assert!(
            message.contains("job 2/2 demo-escrow-corrected: not started"),
            "{message}"
        );
        assert!(out.is_empty(), "no result may look complete");
        assert!(!out_dir.exists(), "no artifact may be written");
    }

    #[test]
    fn a_cancelled_declared_run_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let out_dir = dir.path().join("out");
        let declaration = dir.path().join("declaration.json");
        fs::write(
            &declaration,
            r#"{"kind":"compatibility_profile","schema_version":1,
            "profile":{"id":"cancel","version":"1"},
            "target":{"target_id":"demo-escrow-corrected","program_id":"11111111111111111111111111111111",
            "elf_sha256":"0000000000000000000000000000000000000000000000000000000000000000"},
            "runtime":{"name":"local","version":"1",
            "dependency_lock_sha256":"0000000000000000000000000000000000000000000000000000000000000000"},
            "issuer_policy":{"declaration":{"id":"synthetic","version":"1"},
            "sha256":"0000000000000000000000000000000000000000000000000000000000000000"},
            "scope":{"kind":"campaign","observation_model":"escrow","scenario_ids":["sc_0123456789abcdef"]},
            "exclusions":[],"validity":{"not_before":1,"expires_at":2},
            "required_properties":[{"property":{"producer_namespace":"campaign_registry",
            "property_id":"INV-ACCT-001","definition_version":"tokenscope-framework/escrow/v1"},
            "positions":[0],"allow_inapplicable":false}]}"#,
        )
        .unwrap();
        let mut declared = spec("demo-escrow-corrected");
        declared.declaration = Some(read_declaration(&declaration).unwrap());
        let mut out = Vec::new();
        let flag = AtomicBool::new(true);
        let error = run_campaigns(&declared, out_dir.clone(), &mut out, &flag)
            .expect_err("a cancelled run is not a success");
        assert_eq!(error.exit_code(), EXIT_SETUP);
        assert!(error.to_string().contains("results are incomplete"));
        assert!(!out_dir.exists(), "no artifact may be written");
    }

    /// Sets the flag when the run first writes, which guided generation does after the
    /// command's own cancellation check and before the checked engine call.
    struct CancelOnWrite<'a>(&'a AtomicBool);

    impl Write for CancelOnWrite<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.store(true, Ordering::Relaxed);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_declared_run_cancelled_inside_the_checked_call_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let out_dir = dir.path().join("out");
        let sample =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/components/framework");
        let components = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integration/components.toml"),
        )
        .unwrap();
        let revision = components
            .split("[framework]")
            .nth(1)
            .and_then(|s| s.lines().find_map(|l| l.strip_prefix("rev = \"")))
            .and_then(|l| l.strip_suffix('"'))
            .unwrap();
        let mut declared = spec("demo-escrow-corrected");
        declared.strategy = Strategy::Guided;
        declared.count = 1;
        declared.declaration = Some(
            read_declaration(
                &sample
                    .join(revision)
                    .join("fixtures/declaration-identity/declaration-v1.json"),
            )
            .unwrap(),
        );
        let flag = AtomicBool::new(false);
        let error = run_campaigns(&declared, out_dir.clone(), &mut CancelOnWrite(&flag), &flag)
            .expect_err("a cancelled run is not a success");
        assert!(flag.load(Ordering::Relaxed), "the run wrote nothing");
        assert_eq!(error.exit_code(), EXIT_SETUP);
        assert!(error.to_string().contains("results are incomplete"));
        assert!(!out_dir.exists(), "no artifact may be written");
    }

    #[test]
    fn completed_jobs_keep_their_artifacts_in_the_report() {
        let targets = ["a".to_string(), "b".to_string(), "c".to_string()];
        let message = cancelled_run(&targets, 1, &[PathBuf::from("out/cp_1")]).to_string();
        assert!(
            message.contains("job 1/3 a: completed, artifacts out/cp_1"),
            "{message}"
        );
        assert!(
            message.contains("job 2/3 b: cancelled before completion, no artifact written"),
            "{message}"
        );
        assert!(message.contains("job 3/3 c: not started"), "{message}");
    }
}
