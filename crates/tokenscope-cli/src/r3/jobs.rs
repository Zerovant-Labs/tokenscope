//! The local job coordinator behind OPS-1: durable jobs, bounded event queues, limits, cancel,
//! checkpoints, crash recovery and results. It opens no listener.
//!
//! Every attempt runs in its own worker process. The worker reads one [`WorkerSpec`] line, reports
//! PROGRESS-1 lines on standard output and writes its result to the named file. The end of its
//! standard input is the request to stop, so a worker also stops when the coordinator dies.
//! Progress never decides an outcome: the exit status and the result file do.
//!
//! One directory holds one workspace, private to its owner:
//!
//! ```text
//! lock                        held by the one coordinator that uses the directory
//! inputs/<project>/<sha256>   stored inputs
//! jobs/<job>/job.json         the journal: request, snapshot, reservation and state history
//! jobs/<job>/evidence/        finished cases, written by the worker
//! jobs/<job>/checkpoint.json  digests of the finished cases
//! jobs/<job>/result           the committed result of a completed job
//! jobs/<job>/partial-result   the committed result of a failed job
//! ```

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak,
        atomic::Ordering,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::operation::{
    Budget, Capabilities, Control, ControlOutcome, ControlRequest, Decimal, Diagnostic, Envelope,
    ErrorCode, EventType, EvidenceRef, HEARTBEAT, InputRef, JobKind, JobList, JobResult,
    KindCapability, Limits, MAX_ACTIVE_JOBS, MAX_EVENT_BYTES, MAX_PAGE, MAX_QUEUED_JOBS,
    MAX_REQUEST_BYTES, MAX_UPDATES_PER_SECOND, Metric, MetricKind, MetricStatus, OperationRequest,
    Profile, REPLAY_EVENTS, Record, Rejection, ResultRef, SCHEMA, SCHEMA_VERSION, SUBSCRIBER_QUEUE,
    Snapshot, Source, Stage, State, is_id, is_text, nullable, parse, reject, resume_after,
};
use crate::{isolate::private_dir, ops::Stats};

/// Time a worker has to stop by itself before it is killed.
pub const STOP_GRACE: Duration = Duration::from_secs(2);
/// Most subscriptions to one job.
pub const MAX_SUBSCRIBERS: usize = 16;
/// Most attempts of one job, which also bounds its journal.
pub const MAX_ATTEMPTS: u32 = 64;
/// Largest result or evidence file: the limit of every saved document.
const MAX_ARTIFACT_BYTES: u64 = tokenscope_core::MAX_DOCUMENT_BYTES;
/// Largest journal file.
const MAX_JOURNAL_BYTES: u64 = 8 * 1024 * 1024;
/// Sequences reserved with one write, so volatile events need no write of their own.
const RESERVE: u64 = 1024;
/// Most metric names of one job, as in PROGRESS-1.
const MAX_METRICS: usize = 64;
const POLL: Duration = Duration::from_millis(20);
const FLUSH: Duration = Duration::from_millis(1000 / MAX_UPDATES_PER_SECOND as u64);
const JOURNAL_SCHEMA: &str = "tokenscope.job.v1";
const CHECKPOINT_SCHEMA: &str = "tokenscope.job-checkpoint.v1";

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn unavailable(_: std::io::Error) -> Rejection {
    reject(
        ErrorCode::Unavailable,
        "the job store cannot be read or written",
    )
}

const ABSENT: Rejection = reject(ErrorCode::NotFound, "no such route or job");

/// Runs jobs of one kind.
#[derive(Debug, Clone)]
pub struct Producer {
    /// Job kind.
    pub kind: JobKind,
    /// Accepted profiles.
    pub profiles: Vec<Profile>,
    /// Accepted backend.
    pub backend: String,
    /// Worker executable.
    pub program: PathBuf,
    /// Worker arguments.
    pub args: Vec<String>,
    /// The worker's whole environment, besides a fixed `PATH` and private `HOME` and `TMPDIR`.
    pub env: Vec<(String, String)>,
    /// Digest of everything that must be unchanged for a checkpoint to stay usable.
    pub identity: String,
    /// Format name of the result.
    pub format: String,
}

impl Producer {
    /// Built-in escrow campaigns: `executable` is the `tokenscope` binary and `program_dir` holds
    /// the built programs. One worker process per case, at most four at once.
    pub fn campaign(executable: &Path, program_dir: &Path) -> std::io::Result<Self> {
        let program = fs::canonicalize(executable)?;
        let program_dir = std::path::absolute(program_dir)?;
        let mut files = vec![program.clone()];
        // A missing directory is the job's setup failure, with a diagnostic.
        if let Ok(entries) = fs::read_dir(&program_dir) {
            for entry in entries {
                let path = entry?.path();
                if path.extension().is_some_and(|e| e == "so") {
                    files.push(path);
                }
            }
        }
        files[1..].sort();
        let mut identity = Sha256::new();
        for file in &files {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            identity.update(sha256(name.as_bytes()));
            identity.update(sha256(&fs::read(file)?));
        }
        Ok(Self {
            kind: JobKind::Campaign,
            profiles: vec![Profile {
                name: "escrow".into(),
                version: "1".into(),
            }],
            backend: "mollusk".into(),
            program,
            args: vec!["campaign-worker".into()],
            env: vec![(
                "TOKENSCOPE_PROGRAM_DIR".into(),
                program_dir.to_string_lossy().into_owned(),
            )],
            identity: format!("{:x}", identity.finalize()),
            format: "tokenscope.campaign".into(),
        })
    }
}

/// How a coordinator runs.
#[derive(Debug, Clone)]
pub struct Config {
    /// The workspace directory. Created private; an existing one must be private to its owner.
    pub root: PathBuf,
    /// At most one producer per kind. A kind without one is reported as unavailable.
    pub producers: Vec<Producer>,
    /// Whether jobs may run. Without it, saved jobs can be read and cancelled.
    pub execution: bool,
    /// Concurrent jobs, at most [`MAX_ACTIVE_JOBS`].
    pub active_jobs: usize,
    /// Waiting jobs, at most [`MAX_QUEUED_JOBS`].
    pub queued_jobs: usize,
    /// Longest active time of any job, whatever its budget says.
    pub max_elapsed: Duration,
}

impl Config {
    /// The contract's default limits and one hour per job, with execution enabled.
    pub fn new(root: impl Into<PathBuf>, producers: Vec<Producer>) -> Self {
        Self {
            root: root.into(),
            producers,
            execution: true,
            active_jobs: MAX_ACTIVE_JOBS,
            queued_jobs: MAX_QUEUED_JOBS,
            max_elapsed: Duration::from_secs(3600),
        }
    }
}

/// The one line a worker reads before it starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerSpec {
    /// Job kind.
    pub kind: JobKind,
    /// Target identifier.
    pub target_id: String,
    /// Profile.
    pub profile: Profile,
    /// Caller limits. The coordinator enforces the time limit.
    pub budget: Budget,
    /// The stored input.
    pub input: PathBuf,
    /// Directory for finished cases, kept across attempts. Each is one `.json` file, renamed into
    /// place when complete.
    pub evidence: PathBuf,
    /// Where to write the whole result before exiting successfully. A worker whose result is
    /// partial writes it, reports `failed` with a stable code such as `incomplete-evidence`, and
    /// exits with another status: the job is `failed` and keeps the result. It must not report
    /// success, because a completed job has complete evidence.
    pub result: PathBuf,
}

/// One PROGRESS-1 update in OPS-1 terms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// The producer's own state. It is a report, not the job's state.
    pub state: State,
    /// Null for `cleanup`, which keeps the previous stage.
    pub stage: Option<Stage>,
    /// Metric samples.
    pub metrics: Vec<Metric>,
    /// Safe status text.
    pub message: Option<String>,
    /// Classified diagnostic.
    pub error: Option<Diagnostic>,
}

impl Progress {
    /// Reads one PROGRESS-1 update of a job of `kind`.
    pub fn read(line: &[u8], kind: JobKind) -> Result<Self, Rejection> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Update {
            schema: String,
            schema_version: u16,
            kind: JobKind,
            state: String,
            stage: String,
            metrics: Vec<Sample>,
            #[serde(deserialize_with = "nullable")]
            message: Option<String>,
            #[serde(deserialize_with = "nullable")]
            error: Option<Problem>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Sample {
            name: String,
            kind: MetricKind,
            unit: String,
            #[serde(deserialize_with = "nullable")]
            value: Option<Decimal>,
            #[serde(deserialize_with = "nullable")]
            total: Option<Decimal>,
            quality: MetricStatus,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Problem {
            code: String,
            message: String,
        }

        let invalid = reject(ErrorCode::Invalid, "not a valid progress update");
        let update: Update = serde_json::from_slice(line).map_err(|_| invalid.clone())?;
        if update.schema != "tokenscope.progress.v1" || update.schema_version != 1 {
            return Err(reject(
                ErrorCode::Unsupported,
                "unsupported progress schema or version",
            ));
        }
        let state = State::ALL
            .iter()
            .find(|s| s.as_str().replace('-', "_") == update.state);
        let stage = match update.stage.as_str() {
            "queue" | "handshake" | "prepare" => Some(Stage::Setup),
            "fetch" if kind == JobKind::Export => Some(Stage::Collect),
            "fetch" => Some(Stage::Discovery),
            "validate" => Some(Stage::Validate),
            "execute" => Some(Stage::Execution),
            "evaluate" => Some(Stage::Evaluation),
            "minimize" => Some(Stage::Reduction),
            "persist" => Some(Stage::Persist),
            "cleanup" => None,
            _ => return Err(invalid),
        };
        let metrics: Vec<Metric> = update
            .metrics
            .into_iter()
            .map(|m| Metric {
                name: operation_id(&m.name),
                kind: m.kind,
                unit: operation_id(&m.unit),
                value: m.value,
                total: m.total,
                status: m.quality,
            })
            .collect();
        metrics.iter().try_for_each(Metric::check)?;
        // PROGRESS-1 names are unique, and two of them must not become one here.
        let names: BTreeSet<&str> = metrics.iter().map(|m| m.name.as_str()).collect();
        if names.len() != metrics.len() {
            return Err(invalid);
        }
        let error = update.error.map(|e| Diagnostic {
            code: e.code,
            message: e.message,
            retryable: false,
        });
        let safe = update.message.as_deref().is_none_or(is_text)
            && error
                .as_ref()
                .is_none_or(|e| is_id(&e.code) && is_text(&e.message));
        match state {
            Some(&state) if safe && update.kind == kind => Ok(Self {
                state,
                stage,
                metrics,
                message: update.message,
                error,
            }),
            _ => Err(invalid),
        }
    }
}

/// PROGRESS-1 allows any visible character in a metric name or unit, for example `events/s`. OPS-1
/// does not: that one becomes `events-per-s`, and any other character becomes `_`.
fn operation_id(text: &str) -> String {
    text.replace('/', "-per-").replace(
        |c: char| !c.is_ascii_alphanumeric() && !"._:-".contains(c),
        "_",
    )
}

/// The durable part of a job.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: String,
    /// Creation order in the workspace.
    order: u64,
    idempotency_key: String,
    request_sha256: String,
    request: OperationRequest,
    /// [`Producer::identity`] of the current attempt.
    producer: String,
    /// Active time that was reached at most, used after a crash.
    elapsed_bound_ms: Decimal,
    snapshot: Snapshot,
    /// Every state change, oldest first.
    history: Vec<Envelope>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    schema: String,
    request_sha256: String,
    producer: String,
    /// SHA-256 of each finished case file.
    cases: BTreeMap<String, String>,
}

struct Job {
    journal: Journal,
    /// The next sequence. After a restart it skips whatever was reserved.
    next: u64,
    /// Active time before the current attempt.
    spent: Duration,
    since: Option<Instant>,
    events: VecDeque<Envelope>,
    feeds: Vec<Weak<Feed>>,
    /// A supervisor thread owns the job.
    supervised: bool,
    pause: bool,
}

impl Job {
    fn new(journal: Journal) -> Self {
        Self {
            next: journal.snapshot.high_water.0 + 1,
            spent: Duration::from_millis(journal.elapsed_bound_ms.0),
            since: None,
            events: [journal.snapshot.latest.clone()].into(),
            feeds: Vec::new(),
            supervised: false,
            pause: false,
            journal,
        }
    }

    fn state(&self) -> State {
        self.journal.snapshot.latest.state
    }

    fn kind(&self) -> JobKind {
        self.journal.request.kind
    }

    fn elapsed(&self) -> Duration {
        self.spent + self.since.map_or(Duration::ZERO, |s| s.elapsed())
    }
}

struct Inbox {
    events: VecDeque<Envelope>,
    closed: bool,
}

struct Feed {
    inbox: Mutex<Inbox>,
    ready: Condvar,
}

impl Feed {
    /// Never blocks: a full queue is replaced by one resync event and the feed closes.
    fn push(&self, event: &Envelope, last: bool) {
        let mut inbox = lock(&self.inbox);
        if inbox.closed {
            return;
        }
        inbox.closed = last;
        if inbox.events.len() >= SUBSCRIBER_QUEUE {
            inbox.events.clear();
            inbox.events.push_back(Envelope {
                event_type: EventType::Resync,
                ..event.clone()
            });
            inbox.closed = true;
        } else {
            inbox.events.push_back(event.clone());
        }
        self.ready.notify_all();
    }

    fn close(&self) {
        lock(&self.inbox).closed = true;
        self.ready.notify_all();
    }
}

/// What a subscription yields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// The next event.
    Event(Box<Envelope>),
    /// Nothing happened in time.
    Idle,
    /// Nothing more will come: the job ended, the queue overflowed or the coordinator stopped.
    Ended,
}

/// An ordered view of one job's events. Dropping it unsubscribes.
pub struct Subscription {
    replay: VecDeque<Envelope>,
    feed: Arc<Feed>,
}

impl Subscription {
    /// Waits up to `timeout` for the next event.
    pub fn next(&mut self, timeout: Duration) -> Next {
        if let Some(event) = self.replay.pop_front() {
            return Next::Event(Box::new(event));
        }
        let (mut inbox, _) = self
            .feed
            .ready
            .wait_timeout_while(lock(&self.feed.inbox), timeout, |i| {
                i.events.is_empty() && !i.closed
            })
            .unwrap_or_else(PoisonError::into_inner);
        match inbox.events.pop_front() {
            Some(event) => Next::Event(Box::new(event)),
            None if inbox.closed => Next::Ended,
            None => Next::Idle,
        }
    }
}

#[derive(Default)]
struct Jobs {
    all: BTreeMap<String, Job>,
    /// Jobs waiting for a slot, first come first served.
    waiting: VecDeque<String>,
    active: usize,
    closing: bool,
}

struct Inner {
    config: Config,
    // shortcut: one lock covers every job and its journal writes, split it per job if the four
    // active jobs ever wait on each other's disk writes.
    jobs: Mutex<Jobs>,
    idle: Condvar,
    stats: Stats,
    unreadable: Vec<String>,
    _lock: File,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How an attempt ended, before cancel and pause are considered.
enum End {
    /// Exit status zero.
    Finished,
    /// A classified error.
    Failed(Diagnostic),
    /// An error the worker reported itself. A result it wrote before is partial evidence.
    Reported(Diagnostic),
    /// No recorded outcome, with the worker's own explanation if it gave one.
    Lost(Option<String>),
}

fn diagnostic(code: &str, message: &str) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        message: message.into(),
        retryable: false,
    }
}

fn input_path(root: &Path, project: &str, digest: &str) -> PathBuf {
    root.join("inputs")
        .join(sha256(project.as_bytes()))
        .join(digest)
}

/// Stores an input in the workspace at `root`. It needs no lock, so a client on this machine can add
/// an input while another process runs the workspace.
pub fn store_input(root: &Path, project: &str, bytes: &[u8]) -> Result<InputRef, Rejection> {
    if !is_id(project) {
        return Err(reject(ErrorCode::Invalid, "invalid identifier"));
    }
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(reject(ErrorCode::TooLarge, "input is over 1 MiB"));
    }
    let digest = sha256(bytes);
    let path = input_path(root, project, &digest);
    ensure_dir(path.parent().unwrap_or(&path)).map_err(unavailable)?;
    if fs::read(&path).ok().as_deref() != Some(bytes) {
        write_durable(&path, bytes).map_err(unavailable)?;
    }
    Ok(InputRef {
        reference: format!("sha256:{digest}"),
        digest,
    })
}

/// Runs and keeps the jobs of one workspace. Dropping it stops them, as [`Coordinator::shutdown`].
pub struct Coordinator {
    inner: Arc<Inner>,
}

impl Coordinator {
    /// Opens a workspace and reconciles jobs that an earlier coordinator left behind. Fails if
    /// another coordinator uses the directory or if other users can access it.
    pub fn open(config: Config) -> std::io::Result<Self> {
        let root = &config.root;
        if let Some(parent) = root.parent() {
            fs::create_dir_all(parent)?;
        }
        ensure_dir(root)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if fs::metadata(root)?.permissions().mode() & 0o077 != 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "the job directory is accessible to other users",
                ));
            }
        }
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(root.join("lock"))?;
        file.try_lock().map_err(std::io::Error::from)?;
        ensure_dir(&root.join("inputs"))?;
        ensure_dir(&root.join("jobs"))?;

        let mut jobs = Jobs::default();
        let mut unreadable = Vec::new();
        for entry in fs::read_dir(root.join("jobs"))? {
            let entry = entry?;
            let id = entry.file_name().to_string_lossy().into_owned();
            // An empty directory is a job that was never accepted.
            if fs::remove_dir(entry.path()).is_ok() {
                continue;
            }
            match load(&entry.path(), &id) {
                Some(journal) => {
                    jobs.all.insert(id, Job::new(journal));
                }
                None => unreadable.push(id),
            }
        }
        let coordinator = Self {
            inner: Arc::new(Inner {
                config,
                jobs: Mutex::default(),
                idle: Condvar::new(),
                stats: Stats::default(),
                unreadable,
                _lock: file,
            }),
        };
        coordinator.inner.reconcile(&mut jobs);
        *lock(&coordinator.inner.jobs) = jobs;
        coordinator.inner.start_waiting(&mut coordinator.jobs());
        Ok(coordinator)
    }

    fn jobs(&self) -> MutexGuard<'_, Jobs> {
        lock(&self.inner.jobs)
    }

    /// Directories under `jobs/` whose journal could not be read. They are left untouched.
    pub fn unreadable(&self) -> &[String] {
        &self.inner.unreadable
    }

    /// Counters for operators, without identifiers or paths.
    pub fn metrics(&self) -> String {
        self.inner.stats.metrics(self.inner.active_limit() as u64)
    }

    /// Kinds, profiles, controls and limits.
    pub fn capabilities(&self) -> Capabilities {
        let config = &self.inner.config;
        Capabilities {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            supported_versions: vec![SCHEMA_VERSION],
            execution_enabled: config.execution,
            kinds: JobKind::ALL
                .iter()
                .map(|&kind| {
                    let profiles = self
                        .inner
                        .producer(kind)
                        .map_or_else(Vec::new, |p| p.profiles.clone());
                    KindCapability {
                        kind,
                        controls: Control::ALL
                            .iter()
                            .copied()
                            .filter(|c| *c == Control::Cancel || kind == JobKind::Campaign)
                            .collect(),
                        unavailable_reason: profiles
                            .is_empty()
                            .then(|| "This provider has no producer for the kind.".into()),
                        profiles,
                    }
                })
                .collect(),
            limits: Limits {
                active_jobs: self.inner.active_limit(),
                queued_jobs: self.inner.queue_limit(),
                ..Limits::default()
            },
        }
    }

    /// Stores an input for `project` and returns the reference a request needs.
    pub fn put_input(&self, project: &str, bytes: &[u8]) -> Result<InputRef, Rejection> {
        store_input(&self.inner.config.root, project, bytes)
    }

    /// Accepts a job, or returns the one the key already created. The key belongs to the project.
    pub fn submit(&self, key: &str, request: OperationRequest) -> Result<Snapshot, Rejection> {
        request.validate()?;
        if !is_id(key) {
            return Err(reject(ErrorCode::Invalid, "invalid idempotency key"));
        }
        let inner = &self.inner;
        let mut jobs = self.jobs();
        if let Some(job) = jobs.all.values().find(|j| {
            j.journal.request.project_id == request.project_id && j.journal.idempotency_key == key
        }) {
            request.check_replay(&job.journal.request_sha256)?;
            return Ok(job.journal.snapshot.clone());
        }
        inner.check_execution(&jobs)?;
        let producer = inner.producer(request.kind).ok_or_else(|| {
            reject(
                ErrorCode::Unsupported,
                "this provider cannot run the job kind",
            )
        })?;
        if !producer.profiles.contains(&request.profile) || producer.backend != request.backend {
            return Err(reject(
                ErrorCode::Unsupported,
                "unsupported profile or backend",
            ));
        }
        if request.input.reference != format!("sha256:{}", request.input.digest)
            || !input_path(
                &inner.config.root,
                &request.project_id,
                &request.input.digest,
            )
            .is_file()
        {
            return Err(reject(ErrorCode::NotFound, "no such input"));
        }
        inner.check_queue(&jobs)?;

        let id = new_uuid();
        let latest = Envelope {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            job_id: id.clone(),
            parent_id: None,
            project_id: request.project_id.clone(),
            target_id: request.target_id.clone(),
            kind: request.kind,
            attempt: 1,
            source: Source {
                component: "tokenscope".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                revision: "unrecorded".into(),
            },
            runtime: None,
            sequence: Decimal(1),
            elapsed_ms: Decimal(0),
            emitted_at: timestamp(SystemTime::now()),
            event_type: EventType::State,
            state: State::Queued,
            stage: None,
            message: None,
            error: None,
            metrics: Vec::new(),
            evidence: Vec::new(),
        };
        let snapshot = Snapshot {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            latest: latest.clone(),
            high_water: Decimal(1),
            controls: vec![Control::Cancel],
            checkpoint: None,
            last_heartbeat_at: None,
            result: None,
            partial: false,
        };
        let journal = Journal {
            schema: JOURNAL_SCHEMA.into(),
            order: jobs
                .all
                .values()
                .map(|j| j.journal.order + 1)
                .max()
                .unwrap_or(0),
            idempotency_key: key.into(),
            request_sha256: request.digest()?,
            producer: producer.identity.clone(),
            elapsed_bound_ms: Decimal(0),
            snapshot: snapshot.clone(),
            history: vec![latest],
            request,
        };
        private_dir(&inner.job_dir(&id)).map_err(unavailable)?;
        inner.save(&journal)?;
        jobs.all.insert(id.clone(), Job::new(journal));
        jobs.waiting.push_back(id);
        inner.start_waiting(&mut jobs);
        Ok(snapshot)
    }

    /// The jobs of a project, newest first.
    pub fn list(&self, project: &str, cursor: Option<&str>) -> Result<JobList, Rejection> {
        let jobs = self.jobs();
        let mut own: Vec<&Job> = jobs
            .all
            .values()
            .filter(|j| j.journal.request.project_id == project)
            .collect();
        own.sort_by_key(|j| std::cmp::Reverse(j.journal.order));
        let start = match cursor {
            None => 0,
            Some(id) => {
                1 + own
                    .iter()
                    .position(|j| j.journal.snapshot.latest.job_id == id)
                    .ok_or_else(|| reject(ErrorCode::Invalid, "invalid page cursor"))?
            }
        };
        let page: Vec<Snapshot> = own[start..]
            .iter()
            .take(MAX_PAGE)
            .map(|j| j.journal.snapshot.clone())
            .collect();
        Ok(JobList {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            next_cursor: page
                .last()
                .filter(|_| own.len() > start + MAX_PAGE)
                .map(|s| s.latest.job_id.clone()),
            jobs: page,
        })
    }

    /// The authoritative view of one job.
    pub fn snapshot(&self, project: &str, id: &str) -> Result<Snapshot, Rejection> {
        Ok(owned(&mut self.jobs(), project, id)?
            .journal
            .snapshot
            .clone())
    }

    /// Events after `last_event_id`, which is the sequence of the snapshot read before.
    pub fn subscribe(
        &self,
        project: &str,
        id: &str,
        last_event_id: Option<&str>,
    ) -> Result<Subscription, Rejection> {
        let mut jobs = self.jobs();
        let closing = jobs.closing;
        let job = owned(&mut jobs, project, id)?;
        let latest = job.journal.snapshot.latest.sequence;
        let oldest = job.events.front().map_or(latest, |e| e.sequence);
        let cursor = resume_after(last_event_id, oldest, latest)?;
        job.feeds.retain(|f| f.strong_count() > 0);
        if job.feeds.len() >= MAX_SUBSCRIBERS {
            return Err(reject(ErrorCode::Quota, "too many subscriptions"));
        }
        let feed = Arc::new(Feed {
            inbox: Mutex::new(Inbox {
                events: VecDeque::new(),
                closed: closing || job.state().is_terminal(),
            }),
            ready: Condvar::new(),
        });
        job.feeds.push(Arc::downgrade(&feed));
        Ok(Subscription {
            replay: job
                .events
                .iter()
                .filter(|e| e.sequence > cursor)
                .cloned()
                .collect(),
            feed,
        })
    }

    /// Cancels, checkpoints or resumes a job. A pause takes effect when the worker has stopped.
    pub fn control(
        &self,
        project: &str,
        id: &str,
        control: Control,
        request: &ControlRequest,
    ) -> Result<(ControlOutcome, Snapshot), Rejection> {
        let inner = &self.inner;
        let mut jobs = self.jobs();
        let job = owned(&mut jobs, project, id)?;
        let outcome = job.journal.snapshot.decide(control, request)?;
        if outcome == ControlOutcome::Accepted {
            match control {
                Control::Cancel => {
                    if job.state() != State::CancelRequested && job.state() != State::Stopping {
                        inner.enter(job, State::CancelRequested, None)?;
                        inner.stats.cancellations.fetch_add(1, Ordering::SeqCst);
                    }
                    if !job.supervised {
                        inner.finish_cancel(job)?;
                        jobs.waiting.retain(|w| w != id);
                    }
                }
                Control::Checkpoint => {
                    let checkpoint = inner.checkpoint(job)?;
                    inner.publish(job, EventType::Evidence, |s| {
                        s.checkpoint = Some(checkpoint);
                    })?;
                    job.pause |= request.pause;
                }
                Control::Resume => {
                    inner.check_execution(&jobs)?;
                    inner.check_queue(&jobs)?;
                    let job = owned(&mut jobs, project, id)?;
                    if job.journal.snapshot.latest.attempt >= MAX_ATTEMPTS {
                        return Err(reject(
                            ErrorCode::Conflict,
                            "the job has used all its attempts",
                        ));
                    }
                    inner.verify_checkpoint(job)?;
                    inner.enter(job, State::Resuming, None)?;
                    jobs.waiting.push_back(id.into());
                    inner.start_waiting(&mut jobs);
                }
            }
        }
        let snapshot = owned(&mut jobs, project, id)?.journal.snapshot.clone();
        Ok((outcome, snapshot))
    }

    /// The durable result reference of an ended job.
    pub fn result(&self, project: &str, id: &str) -> Result<JobResult, Rejection> {
        let snapshot = self.snapshot(project, id)?;
        Ok(JobResult {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            job_id: id.into(),
            attempt: snapshot.latest.attempt,
            state: snapshot.latest.state,
            partial: snapshot.partial,
            result: snapshot
                .result
                .ok_or_else(|| reject(ErrorCode::Conflict, "the job has no committed result"))?,
        })
    }

    /// The bytes behind the job's result or checkpoint digest, checked against that digest.
    pub fn artifact(&self, project: &str, id: &str, digest: &str) -> Result<Vec<u8>, Rejection> {
        let snapshot = self.snapshot(project, id)?;
        let file = if snapshot.result.is_some_and(|r| r.digest == digest) {
            if snapshot.partial {
                "partial-result"
            } else {
                "result"
            }
        } else if snapshot.checkpoint.is_some_and(|c| c.digest == digest) {
            "checkpoint.json"
        } else {
            return Err(reject(ErrorCode::NotFound, "no such artifact"));
        };
        read_bounded(&self.inner.job_dir(id).join(file), MAX_ARTIFACT_BYTES)
            .ok()
            .filter(|bytes| sha256(bytes) == digest)
            .ok_or_else(|| {
                reject(
                    ErrorCode::Unavailable,
                    "the stored artifact is missing or changed",
                )
            })
    }

    /// Stops every worker and waits for them. Running jobs become `interrupted`; waiting jobs keep
    /// waiting for the next coordinator.
    pub fn shutdown(&self) {
        let mut jobs = self.jobs();
        jobs.closing = true;
        while jobs.active > 0 {
            jobs = self
                .inner
                .idle
                .wait(jobs)
                .unwrap_or_else(PoisonError::into_inner);
        }
        for feed in jobs.all.values().flat_map(|j| &j.feeds) {
            if let Some(feed) = feed.upgrade() {
                feed.close();
            }
        }
    }
}

impl Drop for Coordinator {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// A foreign job looks absent.
fn owned<'a>(jobs: &'a mut Jobs, project: &str, id: &str) -> Result<&'a mut Job, Rejection> {
    jobs.all
        .get_mut(id)
        .filter(|j| j.journal.request.project_id == project)
        .ok_or(ABSENT)
}

impl Inner {
    fn active_limit(&self) -> usize {
        self.config.active_jobs.clamp(1, MAX_ACTIVE_JOBS)
    }

    fn queue_limit(&self) -> usize {
        self.config.queued_jobs.clamp(1, MAX_QUEUED_JOBS)
    }

    fn producer(&self, kind: JobKind) -> Option<&Producer> {
        self.config.producers.iter().find(|p| p.kind == kind)
    }

    fn job_dir(&self, id: &str) -> PathBuf {
        self.config.root.join("jobs").join(id)
    }

    fn check_execution(&self, jobs: &Jobs) -> Result<(), Rejection> {
        if jobs.closing {
            return Err(reject(
                ErrorCode::Unavailable,
                "the coordinator is stopping",
            ));
        }
        if !self.config.execution {
            return Err(reject(
                ErrorCode::Prohibited,
                "local execution is not enabled",
            ));
        }
        Ok(())
    }

    fn check_queue(&self, jobs: &Jobs) -> Result<(), Rejection> {
        // A free slot takes the job at once, so only a job that has to wait needs a queue place.
        if jobs.active >= self.active_limit() && jobs.waiting.len() >= self.queue_limit() {
            self.stats.shed.fetch_add(1, Ordering::SeqCst);
            return Err(reject(ErrorCode::Quota, "too many waiting jobs"));
        }
        Ok(())
    }

    fn save(&self, journal: &Journal) -> Result<(), Rejection> {
        let bytes = serde_json::to_vec(journal).map_err(|e| unavailable(e.into()))?;
        let id = &journal.snapshot.latest.job_id;
        write_durable(&self.job_dir(id).join("job.json"), &bytes).map_err(unavailable)
    }

    /// Applies `change`, checks the contract, saves what must be durable, and only then shows it.
    /// A refused or unsaved change leaves the job as it was.
    fn publish(
        &self,
        job: &mut Job,
        event_type: EventType,
        change: impl FnOnce(&mut Snapshot),
    ) -> Result<(), Rejection> {
        let mut snapshot = job.journal.snapshot.clone();
        let elapsed = job.elapsed().as_millis() as u64;
        snapshot.latest.sequence = Decimal(job.next);
        snapshot.latest.elapsed_ms = Decimal(elapsed);
        snapshot.latest.emitted_at = timestamp(SystemTime::now());
        snapshot.latest.event_type = event_type;
        change(&mut snapshot);
        let (kind, state) = (job.kind(), snapshot.latest.state);
        let evidence = [
            snapshot.checkpoint.clone(),
            snapshot.result.as_ref().map(|r| EvidenceRef {
                kind: "result".into(),
                digest: r.digest.clone(),
            }),
        ];
        snapshot.latest.evidence = evidence.into_iter().flatten().collect();
        snapshot.controls = Control::ALL
            .iter()
            .copied()
            .filter(|c| c.applies(kind, state))
            .filter(|c| *c != Control::Resume || snapshot.checkpoint.is_some())
            .collect();
        snapshot.partial = matches!(
            state,
            State::Paused | State::Interrupted | State::Failed | State::Cancelled
        );
        if event_type == EventType::Heartbeat {
            snapshot.last_heartbeat_at = Some(snapshot.latest.emitted_at.clone());
        }

        let changed = state != job.state();
        let durable = !matches!(event_type, EventType::State | EventType::Metrics)
            || changed
            || job.next > snapshot.high_water.0;
        if durable {
            snapshot.high_water = Decimal(if state.is_terminal() {
                job.next
            } else {
                job.next + RESERVE
            });
        }
        snapshot.validate()?;
        job.journal.snapshot.latest.check_next(&snapshot.latest)?;
        let event = snapshot.latest.clone();
        if durable {
            let mut journal = job.journal.clone();
            journal.snapshot = snapshot;
            // While a worker runs, a save happens at least every heartbeat.
            let slack = job.since.map_or(0, |_| 2 * HEARTBEAT.as_millis() as u64);
            journal.elapsed_bound_ms = Decimal(elapsed + slack);
            if changed {
                journal.history.push(event.clone());
            }
            self.save(&journal)?;
            job.journal = journal;
        } else {
            job.journal.snapshot = snapshot;
        }
        job.next += 1;
        let ended = state.is_terminal();
        // A restart skips sequences. Events from before the gap would make a stale cursor look valid.
        let gap = job
            .events
            .back()
            .is_some_and(|e| e.sequence.0 + 1 != event.sequence.0);
        if ended || gap {
            job.events.clear();
        } else if job.events.len() >= REPLAY_EVENTS {
            job.events.pop_front();
        }
        job.events.push_back(event.clone());
        job.feeds.retain(|feed| match feed.upgrade() {
            Some(feed) => {
                feed.push(&event, ended);
                true
            }
            None => false,
        });
        Ok(())
    }

    fn enter(&self, job: &mut Job, state: State, message: Option<&str>) -> Result<(), Rejection> {
        self.publish(job, EventType::State, |s| {
            if state == State::Resuming {
                s.latest.attempt += 1;
            }
            s.latest.state = state;
            s.latest.message = message.map(Into::into);
        })
    }

    /// Cancels a job that has no worker, or whose worker has stopped.
    fn finish_cancel(&self, job: &mut Job) -> Result<(), Rejection> {
        if job.state() == State::CancelRequested {
            self.enter(job, State::Stopping, None)?;
        }
        let checkpoint = self.last_checkpoint(job);
        self.publish(job, EventType::State, |s| {
            s.checkpoint = checkpoint;
            s.latest.state = State::Cancelled;
        })
    }

    /// Records which cases are finished. Each file is made durable before the record names it.
    fn checkpoint(&self, job: &Job) -> Result<EvidenceRef, Rejection> {
        let dir = self.job_dir(&job.journal.snapshot.latest.job_id);
        let cases = finished_cases(&dir.join("evidence")).map_err(unavailable)?;
        let record = Checkpoint {
            schema: CHECKPOINT_SCHEMA.into(),
            request_sha256: job.journal.request_sha256.clone(),
            producer: job.journal.producer.clone(),
            cases,
        };
        let bytes = serde_json::to_vec(&record).map_err(|e| unavailable(e.into()))?;
        write_durable(&dir.join("checkpoint.json"), &bytes).map_err(unavailable)?;
        Ok(EvidenceRef {
            kind: "checkpoint".into(),
            digest: sha256(&bytes),
        })
    }

    /// The evidence an attempt leaves behind: a new checkpoint for a campaign that ran, or the
    /// earlier one if a new one cannot be written.
    fn last_checkpoint(&self, job: &Job) -> Option<EvidenceRef> {
        let dir = self.job_dir(&job.journal.snapshot.latest.job_id);
        if job.kind() == JobKind::Campaign
            && dir.join("evidence").is_dir()
            && let Ok(checkpoint) = self.checkpoint(job)
        {
            return Some(checkpoint);
        }
        job.journal.snapshot.checkpoint.clone()
    }

    /// Whether the next attempt may reuse the finished cases.
    fn verify_checkpoint(&self, job: &Job) -> Result<(), Rejection> {
        let dir = self.job_dir(&job.journal.snapshot.latest.job_id);
        let usable = || {
            let digest = &job.journal.snapshot.checkpoint.as_ref()?.digest;
            let bytes = read_bounded(&dir.join("checkpoint.json"), MAX_ARTIFACT_BYTES).ok()?;
            let record: Checkpoint = serde_json::from_slice(&bytes).ok()?;
            let same = sha256(&bytes) == *digest
                && record.schema == CHECKPOINT_SCHEMA
                && record.request_sha256 == job.journal.request_sha256
                && record.producer == self.producer(job.kind())?.identity
                && record.cases == finished_cases(&dir.join("evidence")).ok()?;
            same.then_some(())
        };
        usable().ok_or_else(|| {
            reject(
                ErrorCode::IncompatibleCheckpoint,
                "the program, input or finished cases changed since the checkpoint",
            )
        })
    }

    /// Settles jobs whose worker belonged to an earlier coordinator. A job whose change cannot be
    /// saved stays as it was and is settled by the next open.
    fn reconcile(&self, jobs: &mut Jobs) {
        let mut waiting = Vec::new();
        for (id, job) in &mut jobs.all {
            let _ = match job.state() {
                State::Queued => {
                    waiting.push((job.journal.order, id.clone()));
                    Ok(())
                }
                // The worker had succeeded and its result was committed, only not published.
                State::Running if self.job_dir(id).join("result").is_file() => {
                    read_bounded(&self.job_dir(id).join("result"), MAX_ARTIFACT_BYTES)
                        .map_err(unavailable)
                        .and_then(|bytes| {
                            let result = self.describe(job, &bytes);
                            self.complete(job, result)
                        })
                }
                State::Preparing | State::Running | State::Resuming => {
                    self.interrupt(job, "The coordinator stopped before the job finished.")
                }
                State::CancelRequested | State::Stopping => self.finish_cancel(job),
                _ => Ok(()),
            };
        }
        waiting.sort();
        jobs.waiting = waiting.into_iter().map(|(_, id)| id).collect();
    }

    fn interrupt(&self, job: &mut Job, message: &str) -> Result<(), Rejection> {
        let checkpoint = self.last_checkpoint(job);
        self.publish(job, EventType::State, |s| {
            s.checkpoint = checkpoint;
            s.latest.state = State::Interrupted;
            s.latest.message = Some(message.into());
        })
    }

    /// Publishes a committed result.
    fn complete(&self, job: &mut Job, result: ResultRef) -> Result<(), Rejection> {
        self.publish(job, EventType::State, |s| {
            s.result = Some(result);
            s.latest.state = State::Completed;
            s.latest.message = None;
        })
    }

    fn start_waiting(self: &Arc<Self>, jobs: &mut Jobs) {
        while self.config.execution && !jobs.closing && jobs.active < self.active_limit() {
            let Some(id) = jobs.waiting.pop_front() else {
                return;
            };
            let Some(job) = jobs.all.get_mut(&id) else {
                continue;
            };
            job.supervised = true;
            job.pause = false;
            jobs.active += 1;
            self.stats.active.fetch_add(1, Ordering::SeqCst);
            let inner = Arc::clone(self);
            thread::spawn(move || inner.supervise(&id));
        }
    }

    fn with_job<T>(&self, id: &str, act: impl FnOnce(&mut Job) -> T) -> Option<T> {
        lock(&self.jobs).all.get_mut(id).map(act)
    }

    fn supervise(self: &Arc<Self>, id: &str) {
        let end = self
            .attempt(id)
            .unwrap_or_else(|_| End::Lost(Some("The job state could not be saved.".into())));
        let mut jobs = lock(&self.jobs);
        if let Some(job) = jobs.all.get_mut(id) {
            job.spent = job.elapsed();
            job.since = None;
            // Unsaved, the job keeps its last durable state without a heartbeat, and the next
            // coordinator settles it.
            let _ = self.settle(job, end);
            job.supervised = false;
        }
        jobs.active -= 1;
        self.stats.active.fetch_sub(1, Ordering::SeqCst);
        self.start_waiting(&mut jobs);
        self.idle.notify_all();
    }

    fn settle(&self, job: &mut Job, end: End) -> Result<(), Rejection> {
        if matches!(job.state(), State::CancelRequested | State::Stopping) {
            return self.finish_cancel(job);
        }
        let mut partial = None;
        let failure = match end {
            End::Finished => match self.commit(job, "result") {
                Ok(result) => {
                    if job.state() != State::Running {
                        self.enter(job, State::Running, None)?;
                    }
                    return self.complete(job, result);
                }
                Err(error) => error,
            },
            End::Failed(error) => error,
            End::Reported(error) => {
                partial = self.commit(job, "partial-result").ok();
                error
            }
            End::Lost(_) if job.pause && job.state() == State::Running => {
                let checkpoint = self.checkpoint(job)?;
                return self.publish(job, EventType::State, |s| {
                    s.checkpoint = Some(checkpoint);
                    s.latest.state = State::Paused;
                    s.latest.message = None;
                });
            }
            End::Lost(message) => {
                let message =
                    message.unwrap_or_else(|| "The worker stopped before the job finished.".into());
                return self.interrupt(job, &message);
            }
        };
        let checkpoint = self.last_checkpoint(job);
        self.publish(job, EventType::State, |s| {
            s.checkpoint = checkpoint;
            s.latest.state = State::Failed;
            s.latest.message = None;
            s.latest.error = Some(failure);
            s.result = partial;
        })
    }

    /// Copies the worker's result to its durable place. It is not published yet. A partial result
    /// has its own name, so that a restart never takes it for a complete one.
    fn commit(&self, job: &Job, name: &str) -> Result<ResultRef, Diagnostic> {
        let dir = self.job_dir(&job.journal.snapshot.latest.job_id);
        let bytes =
            read_bounded(&dir.join("attempt-result"), MAX_ARTIFACT_BYTES).map_err(|_| {
                diagnostic(
                    "no-result",
                    "The worker left no result, or one over the size limit.",
                )
            })?;
        write_durable(&dir.join(name), &bytes)
            .map_err(|_| diagnostic("result-not-saved", "The result could not be saved."))?;
        Ok(self.describe(job, &bytes))
    }

    fn describe(&self, job: &Job, bytes: &[u8]) -> ResultRef {
        ResultRef {
            format: self
                .producer(job.kind())
                .map_or_else(|| "unrecorded".into(), |p| p.format.clone()),
            digest: sha256(bytes),
            size_bytes: Decimal(bytes.len() as u64),
        }
    }

    /// Runs one worker process to its end.
    fn attempt(&self, id: &str) -> Result<End, Rejection> {
        let dir = self.job_dir(id);
        let lost = || reject(ErrorCode::NotFound, "no such route or job");
        let (request, limit) = self
            .with_job(id, |job| {
                job.since = Some(Instant::now());
                if job.state() == State::Queued {
                    self.enter(job, State::Preparing, None)?;
                }
                let budget = Duration::from_millis(job.journal.request.budget.max_elapsed_ms.0);
                let limit = budget.min(self.config.max_elapsed);
                Ok::<_, Rejection>((job.journal.request.clone(), limit.saturating_sub(job.spent)))
            })
            .ok_or_else(lost)??;
        let kind = request.kind;
        let Some(producer) = self.producer(kind) else {
            return Ok(End::Failed(diagnostic(
                "no-producer",
                "This provider cannot run the job kind.",
            )));
        };
        let input = input_path(
            &self.config.root,
            &request.project_id,
            &request.input.digest,
        );
        if !read_bounded(&input, MAX_REQUEST_BYTES as u64)
            .is_ok_and(|bytes| sha256(&bytes) == request.input.digest)
        {
            return Ok(End::Failed(diagnostic(
                "input-changed",
                "The stored input is missing or changed.",
            )));
        }
        let spec = WorkerSpec {
            kind,
            target_id: request.target_id,
            profile: request.profile,
            budget: request.budget,
            input,
            evidence: dir.join("evidence"),
            result: dir.join("attempt-result"),
        };
        ensure_dir(&spec.evidence).map_err(unavailable)?;
        let _ = fs::remove_file(&spec.result);
        let scratch = dir.join("tmp");
        let _ = fs::remove_dir_all(&scratch);
        private_dir(&scratch).map_err(unavailable)?;
        let Ok(child) = spawn(producer, &scratch) else {
            return Ok(End::Failed(diagnostic(
                "worker-not-started",
                "The worker process could not be started.",
            )));
        };
        let end = self.watch(id, kind, Worker(child), &spec, limit);
        let _ = fs::remove_dir_all(&scratch);
        end
    }

    fn watch(
        &self,
        id: &str,
        kind: JobKind,
        mut worker: Worker,
        spec: &WorkerSpec,
        limit: Duration,
    ) -> Result<End, Rejection> {
        let started = Instant::now();
        let mut stdin = worker.0.stdin.take();
        let mut line = serde_json::to_vec(spec).map_err(|e| unavailable(e.into()))?;
        line.push(b'\n');
        if let Some(stdin) = &mut stdin {
            // A worker that exits without reading is reported by its exit status.
            let _ = stdin.write_all(&line);
        }
        let (tx, rx) = mpsc::sync_channel(SUBSCRIBER_QUEUE);
        if let Some(stdout) = worker.0.stdout.take() {
            // A full channel blocks the worker, not the coordinator's memory. The thread is not
            // joined: a stray descendant could keep the pipe open.
            thread::spawn(move || read_lines(stdout, &tx));
        }
        let mut progress = Pending::default();
        let mut flushed: Option<Instant> = None;
        let mut beat = Instant::now();
        let mut stopping: Option<Instant> = None;
        let mut timed_out = false;
        let status = loop {
            match rx.recv_timeout(POLL) {
                Ok(line) => progress.take(line.as_deref(), kind),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => thread::sleep(POLL),
            }
            if progress.waiting && flushed.is_none_or(|at| at.elapsed() >= FLUSH) {
                self.flush(id, &mut progress)?;
                flushed = Some(Instant::now());
            }
            if beat.elapsed() >= HEARTBEAT {
                self.with_job(id, |job| self.publish(job, EventType::Heartbeat, |_| {}))
                    .transpose()?;
                beat = Instant::now();
            }
            if stopping.is_none() {
                timed_out = started.elapsed() >= limit;
                let stop = {
                    let mut jobs = lock(&self.jobs);
                    let closing = jobs.closing;
                    let job = jobs.all.get_mut(id).ok_or(ABSENT)?;
                    if job.state() == State::CancelRequested {
                        self.enter(job, State::Stopping, None)?;
                    }
                    closing || job.state() == State::Stopping || job.pause || timed_out
                };
                if stop {
                    drop(stdin.take());
                    stopping = Some(Instant::now());
                }
            }
            if let Ok(Some(status)) = worker.0.try_wait() {
                break status;
            }
            if stopping.is_some_and(|at| at.elapsed() >= STOP_GRACE) {
                worker.kill();
            }
        };
        // What the worker wrote before it exited, without waiting for a stray descendant.
        let drain = Instant::now();
        while drain.elapsed() < STOP_GRACE {
            match rx.recv_timeout(POLL) {
                Ok(line) => progress.take(line.as_deref(), kind),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        if progress.waiting {
            self.flush(id, &mut progress)?;
        }
        Ok(if status.success() {
            End::Finished
        } else if timed_out {
            self.stats.deadline_stops.fetch_add(1, Ordering::SeqCst);
            End::Failed(diagnostic(
                "time-limit",
                "The job reached its time limit and was stopped.",
            ))
        } else if let Some(error) = progress.error {
            End::Reported(error)
        } else {
            End::Lost(progress.interrupted.then_some(progress.message).flatten())
        })
    }

    /// Publishes what the worker reported since the last flush. Telemetry that does not fit the
    /// contract is dropped and counted; only a failed save is an error.
    fn flush(&self, id: &str, progress: &mut Pending) -> Result<(), Rejection> {
        progress.waiting = false;
        let mut jobs = lock(&self.jobs);
        let job = jobs.all.get_mut(id).ok_or(ABSENT)?;
        if progress.running && matches!(job.state(), State::Preparing | State::Resuming) {
            self.enter(job, State::Running, None)?;
        }
        let stage = progress.stage.or(job.journal.snapshot.latest.stage);
        let metrics = progress.merged(&job.journal.snapshot.latest.metrics);
        let event = if stage != job.journal.snapshot.latest.stage || metrics.is_empty() {
            EventType::State
        } else {
            EventType::Metrics
        };
        let message = progress.message.clone();
        let published = self.publish(job, event, |s| {
            s.latest.stage = stage;
            s.latest.metrics = metrics;
            s.latest.message = message;
        });
        match published {
            Err(e) if e.code == ErrorCode::Unavailable => Err(e),
            Err(_) => {
                progress.metrics.clear();
                progress.rejected += 1;
                Ok(())
            }
            Ok(()) => Ok(()),
        }
    }
}

/// Worker reports that are not published yet.
#[derive(Default)]
struct Pending {
    waiting: bool,
    running: bool,
    interrupted: bool,
    stage: Option<Stage>,
    metrics: BTreeMap<String, Metric>,
    message: Option<String>,
    error: Option<Diagnostic>,
    rejected: u64,
}

impl Pending {
    fn take(&mut self, line: Option<&[u8]>, kind: JobKind) {
        self.waiting = true;
        let Some(Ok(update)) = line.map(|l| Progress::read(l, kind)) else {
            self.rejected += 1;
            return;
        };
        self.running |= update.state == State::Running;
        self.interrupted = update.state == State::Interrupted;
        self.stage = update.stage.or(self.stage);
        self.message = update.message;
        self.error = update.error;
        for metric in update.metrics {
            self.metrics.insert(metric.name.clone(), metric);
        }
        // More names than one update may hold cannot fit an event either.
        if self.metrics.len() > MAX_METRICS {
            self.metrics.clear();
            self.rejected += 1;
        }
    }

    /// `earlier` with the new samples. A counter never goes down, although each attempt starts its
    /// own count.
    fn merged(&self, earlier: &[Metric]) -> Vec<Metric> {
        let mut all: BTreeMap<String, Metric> = earlier
            .iter()
            .map(|m| (m.name.clone(), m.clone()))
            .collect();
        for new in self.metrics.values() {
            let mut new = new.clone();
            if let Some(old) = all.get(&new.name)
                && (old.kind, new.kind) == (MetricKind::Counter, MetricKind::Counter)
                && new.value.is_some()
            {
                new.value = new.value.max(old.value);
                new.total = new.total.filter(|total| new.value <= Some(*total));
            }
            all.insert(new.name.clone(), new);
        }
        if self.rejected > 0 {
            let name = "progress.rejected".to_owned();
            all.insert(
                name.clone(),
                Metric {
                    name,
                    kind: MetricKind::Gauge,
                    unit: "updates".into(),
                    value: Some(Decimal(self.rejected)),
                    total: None,
                    status: MetricStatus::Measured,
                },
            );
        }
        all.into_values().collect()
    }
}

/// A worker process that never outlives its supervisor.
struct Worker(Child);

impl Worker {
    /// Kills the worker's own process group.
    fn kill(&mut self) {
        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", self.0.id())])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = self.0.kill();
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            self.kill();
            let _ = self.0.wait();
        }
    }
}

fn spawn(producer: &Producer, scratch: &Path) -> std::io::Result<Child> {
    let mut command = Command::new(&producer.program);
    command
        .args(&producer.args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
        .env("HOME", scratch)
        .env("TMPDIR", scratch)
        .envs(producer.env.iter().map(|(k, v)| (k, v)))
        .current_dir(scratch)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // Raw diagnostics can hold paths and account data, so they are not kept.
        .stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command.spawn()
}

/// Sends each line, or `None` for one over [`MAX_EVENT_BYTES`], until the pipe or channel closes.
fn read_lines(stdout: impl Read, tx: &mpsc::SyncSender<Option<Vec<u8>>>) {
    let mut reader = BufReader::new(stdout);
    let mut oversize = false;
    loop {
        let mut line = Vec::new();
        let read = (&mut reader)
            .take(MAX_EVENT_BYTES as u64 + 1)
            .read_until(b'\n', &mut line);
        if !matches!(read, Ok(n) if n > 0) {
            return;
        }
        let whole = line.last() == Some(&b'\n');
        let rest_of_oversize = oversize;
        oversize = !whole && line.len() > MAX_EVENT_BYTES;
        if rest_of_oversize {
            continue;
        }
        if tx.send((!oversize).then_some(line)).is_err() {
            return;
        }
    }
}

fn load(dir: &Path, id: &str) -> Option<Journal> {
    let bytes = read_bounded(&dir.join("job.json"), MAX_JOURNAL_BYTES).ok()?;
    let journal: Journal = serde_json::from_slice(&bytes).ok()?;
    // The embedded records pass the same checks as records from outside.
    let snapshot = serde_json::to_vec(&journal.snapshot).ok()?;
    parse::<Snapshot>(&snapshot).ok()?;
    journal.request.validate().ok()?;
    let same = journal.schema == JOURNAL_SCHEMA
        && journal.snapshot.latest.job_id == id
        && journal.snapshot.latest.project_id == journal.request.project_id
        && journal.snapshot.latest.kind == journal.request.kind
        && journal.request.digest().ok()? == journal.request_sha256;
    same.then_some(journal)
}

/// Every finished case with its digest, after making the file durable.
fn finished_cases(dir: &Path) -> std::io::Result<BTreeMap<String, String>> {
    let mut cases = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_file() && name.ends_with(".json") {
            let bytes = read_bounded(&entry.path(), MAX_ARTIFACT_BYTES)?;
            File::open(entry.path())?.sync_all()?;
            cases.insert(name, sha256(&bytes));
        }
    }
    sync_dir(dir)?;
    Ok(cases)
}

fn ensure_dir(path: &Path) -> std::io::Result<()> {
    match private_dir(path) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => Err(e),
        _ if fs::symlink_metadata(path)?.is_dir() => Ok(()),
        _ => Err(std::io::ErrorKind::NotADirectory.into()),
    }
}

fn read_bounded(path: &Path, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(std::io::ErrorKind::FileTooLarge.into());
    }
    Ok(bytes)
}

/// Replaces a file so that a crash leaves the old or the new content, never a part.
fn write_durable(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    let mut file = File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&tmp, path)?;
    path.parent().map_or(Ok(()), sync_dir)
}

#[cfg(unix)]
fn sync_dir(path: &Path) -> std::io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(not(unix))]
fn sync_dir(_: &Path) -> std::io::Result<()> {
    Ok(())
}

/// A random (version 4) UUID from the standard library's hash keys. It names a job; it is not a
/// secret, because every access is checked against the project.
fn new_uuid() -> String {
    use std::hash::{BuildHasher, RandomState};
    let word = || RandomState::new().hash_one((SystemTime::now(), std::process::id()));
    let (a, b) = (word(), word());
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xfff,
        0x8000 | ((b >> 48) & 0x3fff),
        b & 0xffff_ffff_ffff
    )
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ`. The date conversion is Howard Hinnant's `civil_from_days`.
fn timestamp(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let (days, secs) = (since.as_secs() / 86_400, since.as_secs() % 86_400);
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        secs / 3600,
        secs / 60 % 60,
        secs % 60,
        since.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_and_identifiers_have_the_contract_form() {
        let at = |secs: u64| timestamp(UNIX_EPOCH + Duration::from_millis(secs * 1000 + 7));
        assert_eq!(at(0), "1970-01-01T00:00:00.007Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00.007Z");
        assert_eq!(at(1_798_761_599), "2026-12-31T23:59:59.007Z");
        assert_eq!(at(4_107_542_400), "2100-03-01T00:00:00.007Z");
        let id = new_uuid();
        assert!(id.len() == 36 && id.as_bytes()[14] == b'4', "{id}");
        assert_ne!(id, new_uuid());
    }
}
