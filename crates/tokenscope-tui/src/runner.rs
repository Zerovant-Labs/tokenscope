//! Background campaign runner. Execution happens on a worker thread; the UI only receives events.
//!
//! **Event order.** One [`RunEvent::Started`], then one [`RunEvent::Run`] per completed scenario
//! in scenario order, then exactly one terminal event: [`RunEvent::Finished`] or
//! [`RunEvent::Cancelled`].
//!
//! **Cancellation** is cooperative, matching the engine's campaign contract: the flag is checked
//! before each scenario, a scenario already running finishes, and a cancelled campaign produces
//! no [`Campaign`], so there is nothing to export or to mistake for a complete result.

use std::{
    collections::{BTreeMap, VecDeque},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use tokenscope_core::isolated::{
    ProcessRunner, ResourceLimits, WorkerLimits, run_isolated_processes,
};

use tokenscope_core::{Engine, InvariantRegistry};
use tokenscope_model::{Campaign, RunRecord, Scenario};
use tokenscope_scenarios::{SuiteSelection, generate};

/// Progress events from the worker.
#[derive(Debug)]
pub enum RunEvent {
    /// A campaign with `total` scenarios started.
    Started {
        /// Number of scenarios.
        total: usize,
    },
    /// One scenario finished.
    Run(Box<RunRecord>),
    /// The state of the isolated workers changed (only when the campaign runs in worker processes).
    Workers(Box<WorkerSnapshot>),
    /// Worker processes failed or the run was refused: the runs already sent are incomplete evidence and no campaign
    /// exists. Terminal.
    Incomplete {
        /// Scenarios that completed.
        completed: usize,
        /// Scenarios the campaign would have run.
        total: usize,
    },
    /// The whole campaign finished.
    Finished(Box<Campaign>),
    /// The campaign was cancelled. Terminal: the runs already sent are incomplete evidence.
    Cancelled {
        /// Scenarios that ran to completion.
        completed: usize,
        /// Scenarios the campaign would have run.
        total: usize,
    },
}

/// Construct an [`Engine`] matching the configured program directory and invariant mode.
pub(crate) fn build_engine(program_dir: Option<&Path>, extended: bool) -> Engine {
    let registry = if extended {
        InvariantRegistry::with_extended_invariants()
    } else {
        InvariantRegistry::default()
    };
    match program_dir {
        Some(d) => Engine::with_program_dir_and_invariants(d.to_path_buf(), registry),
        None => Engine::with_invariants(registry),
    }
}

/// Scenarios a campaign runs: the built-in suite (optional) plus seeded ones.
pub fn build_scenarios(
    target: &str,
    seed: u64,
    count: usize,
    suite: SuiteSelection,
) -> Vec<Scenario> {
    let mut s = suite.scenarios(target);
    s.extend(generate(seed, count, target));
    s
}

/// Start a campaign on a worker thread and return the event stream. Dropping the receiver stops
/// the worker after the current scenario.
pub fn spawn(
    target: String,
    seed: u64,
    count: usize,
    suite: SuiteSelection,
    extended: bool,
    program_dir: Option<PathBuf>,
) -> mpsc::Receiver<RunEvent> {
    spawn_cancellable(
        target,
        seed,
        count,
        suite,
        extended,
        program_dir,
        Arc::default(),
    )
}

/// [`spawn`] with a cancellation flag. See the module documentation for what cancelling does.
pub fn spawn_cancellable(
    target: String,
    seed: u64,
    count: usize,
    suite: SuiteSelection,
    extended: bool,
    program_dir: Option<PathBuf>,
    cancelled: Arc<AtomicBool>,
) -> mpsc::Receiver<RunEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let engine = build_engine(program_dir.as_deref(), extended);
        let scenarios = build_scenarios(&target, seed, count, suite);
        if tx
            .send(RunEvent::Started {
                total: scenarios.len(),
            })
            .is_err()
        {
            return;
        }
        let mut runs = Vec::with_capacity(scenarios.len());
        for s in &scenarios {
            if cancelled.load(Ordering::Relaxed) {
                break;
            }
            let record = engine.run_scenario(s);
            runs.push(record.clone());
            if tx.send(RunEvent::Run(Box::new(record))).is_err() {
                return;
            }
        }
        // A cancel that arrives during the last scenario still cancels, as in the engine.
        let _ = tx.send(if cancelled.load(Ordering::Relaxed) {
            RunEvent::Cancelled {
                completed: runs.len(),
                total: scenarios.len(),
            }
        } else {
            RunEvent::Finished(Box::new(Campaign::new(target, seed, runs)))
        });
    });
    rx
}

/// How a campaign runs in isolated worker processes: one process per scenario, up to `workers` at once.
#[derive(Debug, Clone)]
pub struct WorkerPlan {
    /// Concurrent worker processes.
    pub workers: usize,
    /// Wall-clock deadline for one scenario in one attempt.
    pub timeout: Duration,
    /// Attempts per scenario after a recoverable failure (1 to 3).
    pub attempts: u8,
    /// The worker executable.
    pub program: PathBuf,
    /// Arguments placed before the request (the product's hidden `scenario-worker`).
    pub program_args: Vec<String>,
    /// Operating-system limits for each worker.
    pub resources: ResourceLimits,
    /// Keep finished scenarios here so an interrupted run resumes.
    pub journal: Option<PathBuf>,
}

/// What the workers are doing now, as the live screen shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkerSnapshot {
    /// Concurrent workers allowed.
    pub workers: usize,
    /// Names of the scenarios running now.
    pub active: Vec<String>,
    /// Scenarios waiting for a worker.
    pub queued: usize,
    /// Scenarios completed (including those read from the journal).
    pub completed: usize,
    /// Of those, read from the journal and not executed.
    pub resumed: usize,
    /// Scenarios that failed, with the cause the parent established.
    pub failed: Vec<(String, String)>,
    /// Per requested limit, what the workers reported.
    pub limits: Vec<(String, String)>,
    /// Why the run was refused before any worker started.
    pub refused: Option<String>,
    /// Cancellation was requested.
    pub cancelling: bool,
}

enum Slot {
    Pending,
    Done(Box<RunRecord>),
    Failed,
    Emitted,
}

struct Shared {
    queue: VecDeque<usize>,
    active: BTreeMap<usize, String>,
    slots: Vec<Slot>,
    kept: Vec<Option<RunRecord>>,
    next: usize,
    completed: usize,
    resumed: usize,
    failed: Vec<(String, String)>,
    limits: BTreeMap<String, String>,
    refused: Option<String>,
}

impl Shared {
    fn snapshot(&self, workers: usize, cancelling: bool) -> WorkerSnapshot {
        WorkerSnapshot {
            workers,
            active: self.active.values().cloned().collect(),
            queued: self.queue.len(),
            completed: self.completed,
            resumed: self.resumed,
            failed: self.failed.clone(),
            limits: self
                .limits
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            refused: self.refused.clone(),
            cancelling,
        }
    }

    /// Runs in scenario order: what is ready after the last one sent, skipping failed scenarios.
    fn ready(&mut self) -> Vec<RunRecord> {
        let mut out = Vec::new();
        while let Some(slot) = self.slots.get_mut(self.next) {
            match std::mem::replace(slot, Slot::Pending) {
                Slot::Done(run) => {
                    out.push(*run);
                    *slot = Slot::Emitted;
                }
                Slot::Failed => *slot = Slot::Emitted,
                other => {
                    *slot = other;
                    break;
                }
            }
            self.next += 1;
        }
        out
    }
}

/// [`spawn_cancellable`] with every scenario in its own worker process, so a crash, a runaway loop or an exceeded
/// limit of one scenario is reported and does not stop the others. Besides [`RunEvent::Run`] (in scenario order) it
/// sends a [`RunEvent::Workers`] snapshot at every change.
#[allow(clippy::too_many_arguments)]
pub fn spawn_workers(
    target: String,
    seed: u64,
    count: usize,
    suite: SuiteSelection,
    extended: bool,
    program_dir: Option<PathBuf>,
    cancelled: Arc<AtomicBool>,
    plan: WorkerPlan,
) -> mpsc::Receiver<RunEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let scenarios = build_scenarios(&target, seed, count, suite);
        let total = scenarios.len();
        if tx.send(RunEvent::Started { total }).is_err() {
            return;
        }
        let mut runner = ProcessRunner::new(plan.program.clone());
        runner.args = plan.program_args.clone();
        runner.program_dir = program_dir;
        runner.extended_invariants = extended;
        runner.resources = plan.resources;
        let limits = WorkerLimits {
            max_workers: 1,
            scenario_timeout: plan.timeout,
            max_attempts: plan.attempts,
            ..WorkerLimits::default()
        };
        let workers = plan.workers.clamp(1, 16);
        let shared = Mutex::new(Shared {
            queue: (0..total).collect(),
            active: BTreeMap::new(),
            slots: (0..total).map(|_| Slot::Pending).collect(),
            kept: (0..total).map(|_| None).collect(),
            next: 0,
            completed: 0,
            resumed: 0,
            failed: Vec::new(),
            limits: BTreeMap::new(),
            refused: None,
        });
        let send_snapshot = |state: &Shared| {
            let _ = tx.send(RunEvent::Workers(Box::new(
                state.snapshot(workers, cancelled.load(Ordering::Relaxed)),
            )));
        };
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let index = {
                            let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
                            if cancelled.load(Ordering::Relaxed) || state.refused.is_some() {
                                return;
                            }
                            let Some(index) = state.queue.pop_front() else {
                                return;
                            };
                            state.active.insert(index, scenarios[index].name.clone());
                            send_snapshot(&state);
                            index
                        };
                        let run = run_isolated_processes(
                            &runner,
                            std::slice::from_ref(&scenarios[index]),
                            limits,
                            &cancelled,
                            plan.journal.as_deref(),
                        );
                        let mut state = shared.lock().unwrap_or_else(|e| e.into_inner());
                        state.active.remove(&index);
                        for (k, v) in &run.enforcement {
                            state.limits.insert(k.clone(), v.clone());
                        }
                        if let Some(reason) = &run.refused {
                            state.refused = Some(reason.clone());
                            state.slots[index] = Slot::Failed;
                        } else if let Some(done) = run.slots.first().and_then(|s| match s {
                            tokenscope_core::isolated::ProcessSlot::Completed {
                                run,
                                resumed,
                                ..
                            } => Some((run.clone(), *resumed)),
                            _ => None,
                        }) {
                            state.completed += 1;
                            state.resumed += usize::from(done.1);
                            state.kept[index] = Some((*done.0).clone());
                            state.slots[index] = Slot::Done(done.0);
                        } else {
                            let why = match run.slots.first() {
                                Some(tokenscope_core::isolated::ProcessSlot::Interrupted {
                                    failure,
                                    attempts,
                                    ..
                                }) => format!("{failure:?} after {attempts} attempt(s)"),
                                _ => "did not start (cancelled)".to_owned(),
                            };
                            if !cancelled.load(Ordering::Relaxed) {
                                state.failed.push((scenarios[index].name.clone(), why));
                            }
                            state.slots[index] = Slot::Failed;
                        }
                        let ready = state.ready();
                        for record in ready {
                            let _ = tx.send(RunEvent::Run(Box::new(record)));
                        }
                        send_snapshot(&state);
                    }
                });
            }
        });
        let mut state = shared.into_inner().unwrap_or_else(|e| e.into_inner());
        // Whatever finished after a failed scenario is still shown.
        for slot in &mut state.slots {
            if let Slot::Done(run) = std::mem::replace(slot, Slot::Emitted) {
                let _ = tx.send(RunEvent::Run(run));
            }
        }
        let cancelling = cancelled.load(Ordering::Relaxed);
        let _ = tx.send(RunEvent::Workers(Box::new(
            state.snapshot(workers, cancelling),
        )));
        let _ = tx.send(if cancelling {
            RunEvent::Cancelled {
                completed: state.completed,
                total,
            }
        } else if !state.failed.is_empty() || state.refused.is_some() || !state.queue.is_empty() {
            RunEvent::Incomplete {
                completed: state.completed,
                total,
            }
        } else {
            // Every scenario completed: the campaign is the one an in-process run gives.
            RunEvent::Finished(Box::new(Campaign::new(
                target,
                seed,
                state.kept.into_iter().flatten().collect(),
            )))
        });
    });
    rx
}
