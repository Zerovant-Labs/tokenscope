//! `tokenscope run --workers`: every scenario in its own local worker process, with a deadline, cancellation, crash
//! recovery that keeps the finished evidence, and resume. The mechanism is Framework's `tokenscope_core::isolated`; the
//! worker process is this binary's hidden `scenario-worker` command, which does what Framework's `tokenscope-worker`
//! does. Memory limits are not enforced, and the worker-run document says so.

use std::{
    io::{BufRead, Read, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use serde::Deserialize;
use tokenscope_adapter::{EscrowAdapter, EscrowFlavor, default_program_dir};

use tokenscope_core::{
    Engine,
    isolated::{ProcessRunner, WorkerLimits, WorkerRequest, run_isolated_processes},
};
use tokenscope_invariants::PropertyRequirements;
use tokenscope_model::{Campaign, Scenario};

use tokenscope_scenarios::SuiteSelection;
use tokenscope_tui::runner::{
    RunEvent, WorkerPlan, WorkerSnapshot, build_scenarios, spawn_workers,
};

use crate::{
    EXIT_OK, EXIT_SETUP,
    commands::CliError,
    r3::{jobs::WorkerSpec, operation::Decimal},
};

/// Largest worker count Framework accepts.
const MAX_WORKERS: usize = 16;

/// What `--workers` asked for.
#[derive(Debug, Clone)]
pub(crate) struct WorkerOptions {
    workers: usize,
    timeout: Duration,
    attempts: u8,
    journal: Option<PathBuf>,
    resources: tokenscope_core::isolated::ResourceLimits,
}

/// How an isolated run ended.
pub(crate) enum Outcome {
    /// Every scenario completed; the campaign is the same one an in-process run gives.
    Complete(Campaign),
    /// At least one scenario did not complete. Nothing was written as a campaign.
    Incomplete,
}

fn usage(why: impl Into<String>) -> CliError {
    CliError::Usage(why.into())
}

pub(crate) fn options(
    workers: Option<usize>,
    timeout_secs: u64,
    attempts: u8,
    journal: Option<PathBuf>,
    (memory_mb, cpu_seconds, max_procs): (Option<u64>, Option<u64>, Option<u64>),
    require: &[String],
) -> Result<Option<WorkerOptions>, CliError> {
    let Some(workers) = workers else {
        return Ok(None);
    };
    if !(1..=MAX_WORKERS).contains(&workers) {
        return Err(usage(format!(
            "--workers must be between 1 and {MAX_WORKERS}"
        )));
    }
    if !(1..=3).contains(&attempts) {
        return Err(usage("--attempts must be between 1 and 3"));
    }
    if timeout_secs == 0 || timeout_secs > 24 * 3600 {
        return Err(usage(
            "--scenario-timeout must be between 1 and 86400 seconds",
        ));
    }
    let positive = |what: &str, v: Option<u64>| match v {
        Some(0) => Err(usage(format!("{what} must be at least 1"))),
        other => Ok(other),
    };
    let memory_mb = positive("--worker-memory-mb", memory_mb)?;
    let mut required = tokenscope_core::isolated::RequiredLimits::default();
    for name in require {
        match name.as_str() {
            "memory" => required.memory = true,
            "cpu" => required.cpu = true,
            "processes" => required.processes = true,
            other => {
                return Err(usage(format!(
                    "--worker-require: `{other}` is not memory, cpu or processes"
                )));
            }
        }
    }
    if (required.memory && memory_mb.is_none())
        || (required.cpu && cpu_seconds.is_none())
        || (required.processes && max_procs.is_none())
    {
        return Err(usage(
            "--worker-require names a limit that has no value (set --worker-memory-mb, --worker-cpu-seconds or --worker-max-procs)",
        ));
    }
    let resources = tokenscope_core::isolated::ResourceLimits {
        required,
        memory_bytes: memory_mb
            .map(|m| {
                m.checked_mul(1024 * 1024)
                    .ok_or_else(|| usage("--worker-memory-mb is too large"))
            })
            .transpose()?,
        cpu_seconds: positive("--worker-cpu-seconds", cpu_seconds)?,
        max_processes: positive("--worker-max-procs", max_procs)?,
    };
    Ok(Some(WorkerOptions {
        resources,
        workers,
        timeout: Duration::from_secs(timeout_secs),
        attempts,
        journal,
    }))
}

/// Let the named mandatory limits be met by an approximate mechanism (the memory watchdog). Without this a mandatory
/// limit that only an approximation can satisfy refuses the run; it is never downgraded silently.
pub(crate) fn allow_approximate(
    opts: Option<WorkerOptions>,
    names: &[String],
) -> Result<Option<WorkerOptions>, CliError> {
    let Some(mut opts) = opts else {
        if names.is_empty() {
            return Ok(None);
        }
        return Err(usage("--worker-allow-approximate needs --workers"));
    };
    for name in names {
        let allow = &mut opts.resources.required.allow_approximate;
        match name.as_str() {
            "memory" => allow.memory = true,
            "cpu" => allow.cpu = true,
            "processes" => allow.processes = true,
            other => {
                return Err(usage(format!(
                    "--worker-allow-approximate: `{other}` is not memory, cpu or processes"
                )));
            }
        }
        let required = &opts.resources.required;
        if !(required.memory && name == "memory"
            || required.cpu && name == "cpu"
            || required.processes && name == "processes")
        {
            return Err(usage(format!(
                "--worker-allow-approximate {name}: only a mandatory limit can be approximated; add it to --worker-require"
            )));
        }
    }
    Ok(Some(opts))
}

/// The live terminal UI's worker plan: the same limits, run through this binary's hidden `scenario-worker` command.
pub(crate) fn tui_plan(
    opts: WorkerOptions,
) -> Result<tokenscope_tui::runner::WorkerPlan, CliError> {
    Ok(tokenscope_tui::runner::WorkerPlan {
        workers: opts.workers,
        timeout: opts.timeout,
        attempts: opts.attempts,
        program: std::env::current_exe().map_err(|e| CliError::Setup(e.to_string()))?,
        program_args: vec!["scenario-worker".to_owned()],
        resources: opts.resources,
        journal: opts.journal,
    })
}

pub(crate) fn coverage_limit(limit: Option<usize>) -> Result<Option<NonZeroUsize>, CliError> {
    limit
        .map(|n| NonZeroUsize::new(n).ok_or_else(|| usage("--coverage-limit must be at least 1")))
        .transpose()
}

/// An engine that records observed program locations. Built-in escrow targets only.
pub(crate) fn observing(target: &str, limit: NonZeroUsize) -> Result<Engine, CliError> {
    tokenscope_core::observed::observing_engine(target, None, limit).map_err(usage)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    opts: &WorkerOptions,
    declared: Option<(&Engine, PropertyRequirements)>,
    target: &str,
    seed: u64,
    extended: bool,
    scenarios: &[Scenario],
    cancelled: &AtomicBool,
    out_dir: &Path,
    out: &mut dyn Write,
) -> Result<Outcome, CliError> {
    let program = std::env::current_exe().map_err(|e| CliError::Setup(e.to_string()))?;
    let mut runner = ProcessRunner::new(program);
    runner.args = vec!["scenario-worker".to_owned()];
    runner.extended_invariants = extended;
    runner.resources = opts.resources;
    if let Some((engine, requirements)) = &declared {
        // The same identity gate as an in-process declared run, before any worker starts.
        engine
            .verify_declared_identity(target, scenarios)
            .map_err(|e| match e {
                tokenscope_core::CheckedCampaignError::Preparation(_) => {
                    CliError::Setup(e.to_string())
                }
                other => usage(other.to_string()),
            })?;
        runner.property_requirements = Some(requirements.clone());
    }
    let limits = WorkerLimits {
        max_workers: opts.workers,
        scenario_timeout: opts.timeout,
        max_attempts: opts.attempts,
        ..WorkerLimits::default()
    };
    let run = run_isolated_processes(
        &runner,
        scenarios,
        limits,
        cancelled,
        opts.journal.as_deref(),
    );
    write!(out, "{}", run.render())?;
    let incomplete = run.incomplete();
    if !incomplete.is_empty() || run.cancelled {
        let record = out_dir.join(format!("worker-run-{target}.json"));
        std::fs::create_dir_all(out_dir).map_err(|e| CliError::Setup(e.to_string()))?;
        std::fs::write(&record, run.to_json())
            .map_err(|e| CliError::Setup(format!("{}: {e}", record.display())))?;
        if let Some(reason) = &run.refused {
            writeln!(out, "refused before any worker started: {reason}")?;
        }
        writeln!(
            out,
            "incomplete: {} of {} scenarios did not complete; no campaign was written for {target}.{} Worker record: {}",
            incomplete.len(),
            scenarios.len(),
            match &opts.journal {
                Some(dir) => format!(
                    " Finished scenarios are kept in {}; run again with the same --journal to resume.",
                    dir.display()
                ),
                None => " Finished scenarios were not kept (no --journal), so a rerun starts over."
                    .to_owned(),
            },
            record.display()
        )?;
        return Ok(Outcome::Incomplete);
    }
    let mut runs: Vec<_> = run.completed().cloned().collect();
    if declared.is_some() {
        // As a checked in-process run does: a run with in-memory requirements has no identity claim to inherit.
        for r in &mut runs {
            if let Some(evidence) = r
                .trace
                .as_mut()
                .and_then(|t| t.required_property_evidence.as_mut())
            {
                evidence
                    .identity
                    .get_or_insert(tokenscope_model::IdentityBinding::Unestablished);
            }
        }
    }
    Ok(Outcome::Complete(Campaign::new(
        target.to_owned(),
        seed,
        runs,
    )))
}

/// The hidden `scenario-worker` command: one request on stdin, one `RunRecord` on stdout. A malformed request exits 2.
pub(crate) fn scenario_worker() -> Result<i32, CliError> {
    let mut input = String::new();
    std::io::stdin()
        .take(tokenscope_core::MAX_DOCUMENT_BYTES)
        .read_to_string(&mut input)
        .map_err(|e| usage(format!("cannot read the request: {e}")))?;
    let request: WorkerRequest =
        serde_json::from_str(&input).map_err(|e| usage(format!("malformed request: {e}")))?;
    let run = request.engine().run_scenario(&request.scenario);
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &run).map_err(|e| CliError::Setup(e.to_string()))?;
    stdout.flush().map_err(|e| CliError::Setup(e.to_string()))?;
    Ok(EXIT_OK)
}

/// Memory limit of one case, and the most a job budget can ask for.
const CASE_MEMORY_BYTES: u64 = 1024 * 1024 * 1024;
/// Time and CPU limit of one case.
const CASE_SECS: u64 = 10;
/// Most concurrent case processes of one job.
const MAX_CASE_WORKERS: usize = 4;
/// Most generated cases of one job.
const MAX_CASES: usize = 10_000;

/// The stored input of a campaign job.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CampaignInput {
    schema: String,
    /// Built-in suite, as `run --suite` names it.
    suite: String,
    seed: Decimal,
    /// Generated cases, besides the suite.
    generated: usize,
    workers: usize,
}

/// A diagnostic for the job: a stable code and safe text.
type Problem = (&'static str, String);

/// The hidden `campaign-worker` command: one [`WorkerSpec`] line on stdin, PROGRESS-1 lines on stdout, and the campaign
/// in the file the spec names. The end of stdin cancels the campaign; finished cases stay in the evidence directory.
pub(crate) fn campaign_worker() -> Result<i32, CliError> {
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .take(64 * 1024)
        .read_line(&mut line)
        .map_err(|e| usage(format!("cannot read the job: {e}")))?;
    let spec: WorkerSpec =
        serde_json::from_str(&line).map_err(|e| usage(format!("malformed job: {e}")))?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancelled);
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        flag.store(true, Ordering::Relaxed);
    });
    match campaign_job(&spec, &cancelled) {
        Ok(done) => Ok(if done { EXIT_OK } else { EXIT_SETUP }),
        Err((code, message)) => {
            report("failed", "cleanup", &[], None, Some((code, &message)));
            Ok(EXIT_SETUP)
        }
    }
}

/// Whether the campaign finished. A setup problem runs no case.
fn campaign_job(spec: &WorkerSpec, cancelled: &Arc<AtomicBool>) -> Result<bool, Problem> {
    report("preparing", "validate", &[], None, None);
    let text = tokenscope_core::read_document(&spec.input)
        .map_err(|_| ("input-unreadable", "The job input cannot be read.".into()))?;
    let input = serde_json::from_str::<CampaignInput>(&text)
        .ok()
        .filter(|i| i.schema == "tokenscope.campaign-input.v1")
        .filter(|i| i.generated <= MAX_CASES && (1..=MAX_CASE_WORKERS).contains(&i.workers))
        .ok_or_else(|| ("invalid-input", "The campaign input is not valid.".into()))?;
    let suite = SuiteSelection::parse(&input.suite)
        .ok_or_else(|| ("invalid-input", "The campaign suite is not known.".into()))?;
    let flavor = EscrowFlavor::from_target_id(&spec.target_id).ok_or_else(|| {
        (
            "unknown-target",
            "The target is not a built-in escrow.".into(),
        )
    })?;
    let scenarios = build_scenarios(&spec.target_id, input.seed.0, input.generated, suite);
    if scenarios.is_empty() {
        return Err(("no-cases", "The campaign has no cases.".into()));
    }
    if spec
        .budget
        .max_cases
        .is_some_and(|max| scenarios.len() as u64 > max.0)
    {
        return Err((
            "case-limit",
            "The campaign has more cases than its budget allows.".into(),
        ));
    }
    report("preparing", "prepare", &[], None, None);
    let program_dir = default_program_dir();
    EscrowAdapter::with_program_dir(flavor, &program_dir)
        .prepare_campaign(&scenarios)
        .map_err(|_| {
            (
                "setup-failed",
                "The built programs are missing or do not fit the target.".into(),
            )
        })?;
    let mut resources = tokenscope_core::isolated::ResourceLimits {
        memory_bytes: Some(
            spec.budget
                .max_memory_bytes
                .map_or(CASE_MEMORY_BYTES, |m| m.0.min(CASE_MEMORY_BYTES)),
        ),
        // Also ends a case whose job worker was killed.
        cpu_seconds: Some(CASE_SECS),
        ..Default::default()
    };
    resources.required.memory = true;
    resources.required.allow_approximate.memory = true;
    let events = spawn_workers(
        spec.target_id.clone(),
        input.seed.0,
        input.generated,
        suite,
        false,
        Some(program_dir),
        Arc::clone(cancelled),
        WorkerPlan {
            workers: input.workers,
            timeout: Duration::from_secs(CASE_SECS),
            attempts: 2,
            program: std::env::current_exe()
                .map_err(|_| ("setup-failed", "The worker cannot find itself.".into()))?,
            program_args: vec!["scenario-worker".to_owned()],
            resources,
            journal: Some(spec.evidence.clone()),
        },
    );
    let (total, mut findings, mut last) = (scenarios.len(), 0, WorkerSnapshot::default());
    for event in events {
        match event {
            RunEvent::Run(run) => findings += run.findings.len(),
            RunEvent::Workers(now) => {
                last = *now;
                report(
                    "running",
                    "execute",
                    &samples(&last, findings, total),
                    None,
                    None,
                );
            }
            RunEvent::Finished(campaign) => {
                report(
                    "running",
                    "persist",
                    &samples(&last, findings, total),
                    None,
                    None,
                );
                if campaign.totals().setup_errors > 0 {
                    return Err((
                        "setup-failed",
                        "At least one case could not be set up.".into(),
                    ));
                }
                let text = campaign.to_json();
                if text.len() as u64 > tokenscope_core::MAX_DOCUMENT_BYTES {
                    return Err((
                        "result-too-large",
                        "The campaign is over the 32 MiB document limit.".into(),
                    ));
                }
                std::fs::write(&spec.result, text)
                    .map_err(|_| ("result-not-saved", "The result could not be saved.".into()))?;
                report(
                    "completed",
                    "cleanup",
                    &samples(&last, findings, total),
                    None,
                    None,
                );
                return Ok(true);
            }
            RunEvent::Incomplete { completed, total } => {
                if last.refused.is_some() {
                    return Err((
                        "limit-unavailable",
                        "This platform cannot enforce the memory limit.".into(),
                    ));
                }
                let message = format!(
                    "{} of {total} cases did not finish within their limits.",
                    total - completed
                );
                report("interrupted", "cleanup", &[], Some(&message), None);
                return Ok(false);
            }
            RunEvent::Cancelled { .. } => return Ok(false),
            _ => {}
        }
    }
    Ok(false)
}

type Sample = (
    &'static str,
    &'static str,
    &'static str,
    usize,
    Option<usize>,
);

fn samples(now: &WorkerSnapshot, findings: usize, total: usize) -> [Sample; 4] {
    [
        ("cases", "counter", "cases", now.completed, Some(total)),
        ("cases.resumed", "gauge", "cases", now.resumed, None),
        ("findings", "counter", "findings", findings, None),
        ("workers", "gauge", "workers", now.active.len(), None),
    ]
}

/// Write one PROGRESS-1 update. The pinned Framework has no type for it yet. A closed pipe is not an error: the
/// coordinator is gone, and the end of stdin stops the campaign.
fn report(
    state: &str,
    stage: &str,
    samples: &[Sample],
    message: Option<&str>,
    error: Option<(&str, &str)>,
) {
    let metrics: Vec<_> = samples
        .iter()
        .map(|(name, kind, unit, value, total)| {
            serde_json::json!({
                "name": name, "kind": kind, "unit": unit, "value": value.to_string(),
                "total": total.map(|t| t.to_string()), "quality": "measured",
            })
        })
        .collect();
    let update = serde_json::json!({
        "schema": "tokenscope.progress.v1", "schema_version": 1, "kind": "campaign",
        "state": state, "stage": stage, "metrics": metrics, "message": message,
        "error": error.map(|(code, message)| serde_json::json!({"code": code, "message": message})),
    });
    let _ = writeln!(std::io::stdout().lock(), "{update}");
}

#[cfg(test)]
mod tests {
    const NONE: (Option<u64>, Option<u64>, Option<u64>) = (None, None, None);
    use super::*;

    #[test]
    fn options_are_bounded() {
        assert!(options(None, 60, 2, None, NONE, &[]).unwrap().is_none());
        assert!(options(Some(0), 60, 2, None, NONE, &[]).is_err());
        assert!(options(Some(17), 60, 2, None, NONE, &[]).is_err());
        assert!(options(Some(4), 0, 2, None, NONE, &[]).is_err());
        assert!(options(Some(4), 60, 4, None, NONE, &[]).is_err());
        assert!(options(Some(16), 60, 3, None, NONE, &[]).unwrap().is_some());
        assert!(options(Some(2), 60, 2, None, (Some(0), None, None), &[]).is_err());
        let o = options(Some(2), 60, 2, None, (Some(512), Some(30), None), &[])
            .unwrap()
            .unwrap();
        assert_eq!(o.resources.memory_bytes, Some(512 * 1024 * 1024));
        assert_eq!(o.resources.cpu_seconds, Some(30));
        assert_eq!(o.resources.max_processes, None);
        // A mandatory limit needs a value and a known name.
        let req = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert!(options(Some(2), 60, 2, None, NONE, &req(&["memory"])).is_err());
        assert!(
            options(
                Some(2),
                60,
                2,
                None,
                (Some(64), None, None),
                &req(&["disk"])
            )
            .is_err()
        );
        let o = options(
            Some(2),
            60,
            2,
            None,
            (Some(64), None, None),
            &req(&["memory"]),
        )
        .unwrap()
        .unwrap();
        assert!(o.resources.required.memory && !o.resources.required.cpu);
        assert!(coverage_limit(Some(0)).is_err());
        assert!(coverage_limit(None).unwrap().is_none());
    }

    #[test]
    fn a_cancelled_run_writes_no_campaign_but_keeps_a_worker_record() {
        let dir = std::env::temp_dir().join(format!("ts-workers-{}", std::process::id()));
        let opts = options(Some(2), 30, 1, Some(dir.join("journal")), NONE, &[])
            .unwrap()
            .unwrap();
        let scenarios = tokenscope_scenarios::builtin_suite("demo-escrow-vulnerable");
        let cancelled = AtomicBool::new(true);
        let mut out = Vec::new();
        let outcome = run(
            &opts,
            None,
            "demo-escrow-vulnerable",
            0,
            false,
            &scenarios,
            &cancelled,
            &dir,
            &mut out,
        )
        .unwrap();
        assert!(matches!(outcome, Outcome::Incomplete));
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("incomplete:"), "{text}");
        assert!(
            text.contains("run again with the same --journal to resume"),
            "{text}"
        );
        let record: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("worker-run-demo-escrow-vulnerable.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(record["schema"], "tokenscope.worker-run");
        assert!(!cancelled.load(Ordering::Relaxed) || record["cancelled"] == true);
        std::fs::remove_dir_all(dir).ok();
    }
}
