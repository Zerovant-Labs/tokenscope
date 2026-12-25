//! OPS-1: the local operation contract (`contracts/r3/OPS-1.json`). Types and pure checks only.
//! This module opens no listener, starts no job and stores nothing.

use std::{collections::BTreeMap, time::Duration};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// The `schema` string of every OPS-1 record.
pub const SCHEMA: &str = "tokenscope.operation.v1";
/// The only `schema_version` this build accepts.
pub const SCHEMA_VERSION: u16 = 1;
/// SHA-256 over the frozen schema and fixtures, as defined by `compatibility.manifest` in the contract.
pub const MANIFEST_SHA256: &str =
    "f6a6c2c1613e94491580b9c74c6c94f8551516603596e257b436d32d945a33c2";

/// Largest accepted request body.
pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;
/// Largest serialized event.
pub const MAX_EVENT_BYTES: usize = 16 * 1024;
/// Largest status or error message.
pub const MAX_MESSAGE_BYTES: usize = 512;
/// Largest opaque identifier.
pub const MAX_ID_BYTES: usize = 128;
/// Most evidence references in one event.
pub const MAX_EVIDENCE: usize = 16;
/// Most jobs in one list page.
pub const MAX_PAGE: usize = 50;
/// Events kept for replay per job.
pub const REPLAY_EVENTS: usize = 512;
/// Events queued per subscriber before a forced resync.
pub const SUBSCRIBER_QUEUE: usize = 64;
/// Most coalesced producer updates per second and job.
pub const MAX_UPDATES_PER_SECOND: u32 = 4;
/// Default active jobs per workspace.
pub const MAX_ACTIVE_JOBS: usize = 4;
/// Default queued jobs per workspace.
pub const MAX_QUEUED_JOBS: usize = 16;
/// Heartbeat interval of a live job.
pub const HEARTBEAT: Duration = Duration::from_secs(5);
/// Silence after which a consumer shows a job as stale.
pub const STALE_AFTER: Duration = Duration::from_secs(15);
/// Idle time after which a session expires.
pub const SESSION_IDLE: Duration = Duration::from_secs(15 * 60);
/// Reconnect delays in seconds. The last one repeats.
pub const RETRY_SECONDS: [u64; 5] = [1, 2, 4, 8, 15];

/// Declares a wire enumeration, its kebab-case names and `ALL`, from one list.
macro_rules! wire_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $wire:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($(#[$vmeta])* #[serde(rename = $wire)] $variant),+ }

        impl $name {
            /// Every value, in contract order.
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            /// The wire name.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $wire),+ }
            }
        }
    };
}

wire_enum! {
    /// Why a request was refused.
    ErrorCode {
        /// Malformed request, record or cursor.
        Invalid = "invalid",
        /// Missing, unknown, revoked or idle-expired session.
        Expired = "expired",
        /// Host, origin or execution is not allowed.
        Prohibited = "prohibited",
        /// Absent, or owned by another project. The two are not distinguished.
        NotFound = "not-found",
        /// The job's state, attempt or idempotency key does not allow this.
        Conflict = "conflict",
        /// The cursor is outside the replayable range. Read the snapshot, then subscribe again.
        StaleCursor = "stale-cursor",
        /// The named checkpoint is not the job's current one.
        IncompatibleCheckpoint = "incompatible-checkpoint",
        /// A body or event is over its limit.
        TooLarge = "too-large",
        /// Unsupported schema version, kind or control.
        Unsupported = "unsupported",
        /// Too many jobs or requests.
        Quota = "quota",
        /// The provider cannot answer now.
        Unavailable = "unavailable",
    }
}

impl ErrorCode {
    /// The HTTP status that carries this code.
    pub const fn status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::Expired => 401,
            Self::Prohibited => 403,
            Self::NotFound => 404,
            Self::Conflict | Self::StaleCursor | Self::IncompatibleCheckpoint => 409,
            Self::TooLarge => 413,
            Self::Unsupported => 422,
            Self::Quota => 429,
            Self::Unavailable => 503,
        }
    }

    /// Whether repeating the same request later can succeed.
    pub const fn retryable(self) -> bool {
        matches!(self, Self::Quota | Self::Unavailable)
    }
}

/// A refusal: a stable code and a reason that never repeats caller input.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}: {reason}", .code.as_str())]
pub struct Rejection {
    /// Stable code.
    pub code: ErrorCode,
    /// Fixed explanation, safe to return.
    pub reason: &'static str,
}

pub(super) const fn reject(code: ErrorCode, reason: &'static str) -> Rejection {
    Rejection { code, reason }
}

fn ensure(ok: bool, reason: &'static str) -> Result<(), Rejection> {
    if ok {
        Ok(())
    } else {
        Err(reject(ErrorCode::Invalid, reason))
    }
}

wire_enum! {
    /// What a job does.
    JobKind {
        /// Prepare a target or backend.
        Setup = "setup",
        /// Find and classify inputs.
        Discovery = "discovery",
        /// Check selected properties.
        Assessment = "assessment",
        /// Generate and run cases. The only kind with checkpoints.
        Campaign = "campaign",
        /// Compare two runtimes or targets.
        Differential = "differential",
        /// Run a saved case again.
        Replay = "replay",
        /// Reduce a failing case.
        Minimize = "minimize",
        /// Check token extension support.
        Compatibility = "compatibility",
        /// Run a protocol pack.
        Pack = "pack",
        /// Run analysis tools.
        Analysis = "analysis",
        /// Compare two program versions.
        Upgrade = "upgrade",
        /// Watch a target.
        Monitor = "monitor",
        /// Write evidence.
        Export = "export",
    }
}

wire_enum! {
    /// Execution state of a job. Connection problems are not job states.
    State {
        /// Accepted, not started.
        Queued = "queued",
        /// Setting up.
        Preparing = "preparing",
        /// Working.
        Running = "running",
        /// Stopped at a checkpoint.
        Paused = "paused",
        /// Starting the next attempt.
        Resuming = "resuming",
        /// Cancellation accepted, worker not yet told.
        CancelRequested = "cancel-requested",
        /// Worker is stopping.
        Stopping = "stopping",
        /// Execution ended without a recorded outcome. Not terminal.
        Interrupted = "interrupted",
        /// Terminal: the result is durable.
        Completed = "completed",
        /// Terminal: a classified error.
        Failed = "failed",
        /// Terminal: the worker acknowledged or its end was recorded.
        Cancelled = "cancelled",
    }
}

impl State {
    /// Whether the job can never change again.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }

    /// The states that may directly follow this one for a job of `kind`.
    pub const fn successors(self, kind: JobKind) -> &'static [Self] {
        use State::*;
        let campaign = matches!(kind, JobKind::Campaign);
        match self {
            Queued => &[Preparing, CancelRequested],
            Preparing => &[Running, CancelRequested, Interrupted, Failed],
            Running if campaign => &[Paused, CancelRequested, Interrupted, Completed, Failed],
            Running => &[CancelRequested, Interrupted, Completed, Failed],
            Paused if campaign => &[Resuming, CancelRequested, Interrupted, Failed],
            Resuming if campaign => &[Running, CancelRequested, Interrupted, Failed],
            CancelRequested => &[Stopping, Interrupted, Failed],
            Stopping => &[Interrupted, Failed, Cancelled],
            Interrupted if campaign => &[Resuming, CancelRequested],
            Interrupted => &[CancelRequested],
            Paused | Resuming | Completed | Failed | Cancelled => &[],
        }
    }
}

wire_enum! {
    /// Where a job is inside its state. A producer's own stages are mapped to these.
    Stage {
        /// Resolving inputs.
        Discovery = "discovery",
        /// Loading programs, accounts and backend.
        Setup = "setup",
        /// Running cases or transactions.
        Execution = "execution",
        /// Checking properties.
        Evaluation = "evaluation",
        /// Reducing a case.
        Reduction = "reduction",
        /// Gathering evidence.
        Collect = "collect",
        /// Validating evidence.
        Validate = "validate",
        /// Rendering evidence.
        Format = "format",
        /// Writing the durable result.
        Persist = "persist",
    }
}

wire_enum! {
    /// What an event reports.
    EventType {
        /// The state or stage changed.
        State = "state",
        /// New metric values.
        Metrics = "metrics",
        /// New evidence references.
        Evidence = "evidence",
        /// The job is alive.
        Heartbeat = "heartbeat",
        /// Events were dropped. Read the snapshot, then subscribe again.
        Resync = "resync",
    }
}

wire_enum! {
    /// How consumers combine metric values.
    MetricKind {
        /// Accumulates across attempts.
        Counter = "counter",
        /// Replaces the previous value.
        Gauge = "gauge",
    }
}

wire_enum! {
    /// How far a metric value can be trusted.
    MetricStatus {
        /// Exact.
        Measured = "measured",
        /// Estimated from samples.
        Sampled = "sampled",
        /// Not observable. `value` is null.
        Unavailable = "unavailable",
        /// A lower bound: recording stopped at a limit.
        Truncated = "truncated",
    }
}

wire_enum! {
    /// An operation on a running job.
    Control {
        /// Stop the job.
        Cancel = "cancel",
        /// Record a campaign checkpoint, optionally pausing there.
        Checkpoint = "checkpoint",
        /// Start the next attempt from the current checkpoint.
        Resume = "resume",
    }
}

impl Control {
    /// Whether a job of this kind and state can offer the control.
    pub const fn applies(self, kind: JobKind, state: State) -> bool {
        use State::*;
        let campaign = matches!(kind, JobKind::Campaign);
        match self {
            Self::Cancel => matches!(
                state,
                Queued | Preparing | Running | Paused | Resuming | Interrupted
            ),
            Self::Checkpoint => campaign && matches!(state, Running),
            Self::Resume => campaign && matches!(state, Paused | Interrupted),
        }
    }
}

/// An unsigned 64-bit integer written as a decimal string, so JavaScript reads it exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Decimal(pub u64);

/// Canonical decimal: digits only, no sign and no leading zero.
fn parse_decimal(text: &str) -> Option<u64> {
    let canonical =
        text.bytes().all(|b| b.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
    if canonical { text.parse().ok() } else { None }
}

impl Serialize for Decimal {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        parse_decimal(&String::deserialize(d)?)
            .map(Self)
            .ok_or_else(|| serde::de::Error::custom("not a canonical decimal string"))
    }
}

/// The component that emitted an event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Component name.
    pub component: String,
    /// Component version.
    pub version: String,
    /// Component source revision.
    pub revision: String,
}

/// A classified job error.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    /// Stable producer code.
    pub code: String,
    /// Safe text.
    pub message: String,
    /// Whether another attempt can succeed.
    pub retryable: bool,
}

/// One metric sample.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    /// Stable name.
    pub name: String,
    /// Counter or gauge.
    pub kind: MetricKind,
    /// Unit, for example `count`, `ms` or `bytes`.
    pub unit: String,
    /// The value. Null exactly when `status` is `unavailable`.
    #[serde(deserialize_with = "nullable")]
    pub value: Option<Decimal>,
    /// Known total work. Null when unknown: show no percentage.
    #[serde(deserialize_with = "nullable")]
    pub total: Option<Decimal>,
    /// Measurement quality.
    pub status: MetricStatus,
}

/// A reference to stored evidence inside the job's project. Never a path or URL.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRef {
    /// What the artifact is, for example `report`.
    pub kind: String,
    /// SHA-256 of the artifact bytes.
    pub digest: String,
}

/// A nullable field that must still be present.
pub(super) fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    Option::deserialize(d)
}

/// The full event envelope. The stream sends it and the snapshot embeds the latest one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Job UUID.
    pub job_id: String,
    /// Parent job UUID.
    #[serde(deserialize_with = "nullable")]
    pub parent_id: Option<String>,
    /// Owning project.
    pub project_id: String,
    /// Target inside the project.
    pub target_id: String,
    /// Job kind.
    pub kind: JobKind,
    /// Attempt, from 1.
    pub attempt: u32,
    /// Emitting component.
    pub source: Source,
    /// Runtime identity digest, once known.
    #[serde(deserialize_with = "nullable")]
    pub runtime: Option<String>,
    /// Strictly increasing per job, across attempts and restarts.
    pub sequence: Decimal,
    /// Accumulated active time across attempts.
    pub elapsed_ms: Decimal,
    /// UTC time for display only, `YYYY-MM-DDTHH:MM:SS.mmmZ`.
    pub emitted_at: String,
    /// What this event reports.
    pub event_type: EventType,
    /// Execution state.
    pub state: State,
    /// Stage. Null until the first stage starts.
    #[serde(deserialize_with = "nullable")]
    pub stage: Option<Stage>,
    /// Safe status text.
    #[serde(deserialize_with = "nullable")]
    pub message: Option<String>,
    /// Set exactly when `state` is `failed`.
    #[serde(deserialize_with = "nullable")]
    pub error: Option<Diagnostic>,
    /// Metric samples.
    pub metrics: Vec<Metric>,
    /// Evidence references.
    pub evidence: Vec<EvidenceRef>,
}

/// A committed result artifact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultRef {
    /// Artifact format name.
    pub format: String,
    /// SHA-256 of the artifact bytes.
    pub digest: String,
    /// Artifact size.
    pub size_bytes: Decimal,
}

/// The authoritative view of one job.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Latest full envelope. Subscribe after its sequence.
    pub latest: Envelope,
    /// Highest sequence the journal has reserved. Never reissued after a restart.
    pub high_water: Decimal,
    /// Controls the provider accepts now.
    pub controls: Vec<Control>,
    /// Current checkpoint.
    #[serde(deserialize_with = "nullable")]
    pub checkpoint: Option<EvidenceRef>,
    /// Time of the latest heartbeat.
    #[serde(deserialize_with = "nullable")]
    pub last_heartbeat_at: Option<String>,
    /// Durable result. Present for `completed`; optional for other terminal states.
    #[serde(deserialize_with = "nullable")]
    pub result: Option<ResultRef>,
    /// Whether evidence is incomplete.
    pub partial: bool,
}

/// One page of `GET /api/v2/jobs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobList {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// At most [`MAX_PAGE`] jobs.
    pub jobs: Vec<Snapshot>,
    /// Pass as `?cursor=` for the next page. Null at the end.
    #[serde(deserialize_with = "nullable")]
    pub next_cursor: Option<String>,
}

/// The body of `GET /api/v2/jobs/{id}/result`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobResult {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Job UUID.
    pub job_id: String,
    /// Attempt that committed the result.
    pub attempt: u32,
    /// Terminal state.
    pub state: State,
    /// Whether evidence is incomplete.
    pub partial: bool,
    /// The artifact.
    pub result: ResultRef,
}

/// A stored input: its digest and its opaque name inside the project. Never a path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputRef {
    /// SHA-256 of the input bytes.
    pub digest: String,
    /// Opaque project-scoped identifier.
    pub reference: String,
}

/// A named, versioned set of checks or settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Profile name.
    pub name: String,
    /// Profile version.
    pub version: String,
}

/// Limits the caller sets. The provider may apply stricter ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    /// Active time limit.
    pub max_elapsed_ms: Decimal,
    /// Case limit. Null for none.
    #[serde(deserialize_with = "nullable")]
    pub max_cases: Option<Decimal>,
    /// Worker memory limit. Null for the provider default.
    #[serde(deserialize_with = "nullable")]
    pub max_memory_bytes: Option<Decimal>,
}

/// The body of `POST /api/v2/jobs`. The idempotency key travels in the `Idempotency-Key` header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationRequest {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Project the job belongs to.
    pub project_id: String,
    /// Target inside the project.
    pub target_id: String,
    /// Job kind.
    pub kind: JobKind,
    /// Stored input.
    pub input: InputRef,
    /// Versioned profile.
    pub profile: Profile,
    /// Backend identifier.
    pub backend: String,
    /// Caller limits.
    pub budget: Budget,
}

/// The body of the cancel, checkpoint and resume routes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlRequest {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// The attempt the caller saw. A different current attempt is a conflict.
    pub attempt: u32,
    /// Checkpoint only: pause once the checkpoint is durable.
    pub pause: bool,
    /// Resume only: digest of the checkpoint the caller saw.
    #[serde(deserialize_with = "nullable")]
    pub checkpoint: Option<String>,
}

/// One kind in the capabilities document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindCapability {
    /// Job kind.
    pub kind: JobKind,
    /// Controls this kind can offer.
    pub controls: Vec<Control>,
    /// Accepted profiles. Empty exactly when unavailable.
    pub profiles: Vec<Profile>,
    /// Why the kind cannot run. Null when it can.
    #[serde(deserialize_with = "nullable")]
    pub unavailable_reason: Option<String>,
}

/// Effective provider limits. Each is at most the contract limit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// See [`MAX_REQUEST_BYTES`].
    pub request_bytes: usize,
    /// See [`MAX_EVENT_BYTES`].
    pub event_bytes: usize,
    /// See [`REPLAY_EVENTS`].
    pub replay_events: usize,
    /// See [`SUBSCRIBER_QUEUE`].
    pub subscriber_queue: usize,
    /// See [`MAX_PAGE`].
    pub page_jobs: usize,
    /// See [`MAX_ACTIVE_JOBS`].
    pub active_jobs: usize,
    /// See [`MAX_QUEUED_JOBS`].
    pub queued_jobs: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            request_bytes: MAX_REQUEST_BYTES,
            event_bytes: MAX_EVENT_BYTES,
            replay_events: REPLAY_EVENTS,
            subscriber_queue: SUBSCRIBER_QUEUE,
            page_jobs: MAX_PAGE,
            active_jobs: MAX_ACTIVE_JOBS,
            queued_jobs: MAX_QUEUED_JOBS,
        }
    }
}

/// The body of `GET /api/v2/capabilities`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Accepted schema versions.
    pub supported_versions: Vec<u16>,
    /// Whether this provider accepts new jobs.
    pub execution_enabled: bool,
    /// One entry per kind the provider knows.
    pub kinds: Vec<KindCapability>,
    /// Effective limits.
    pub limits: Limits,
}

/// The body of every refusal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorBody {
    /// [`SCHEMA`].
    pub schema: String,
    /// [`SCHEMA_VERSION`].
    pub schema_version: u16,
    /// Stable code.
    pub code: ErrorCode,
    /// Safe text.
    pub message: String,
    /// Whether the same request can succeed later.
    pub retryable: bool,
    /// Identifier to quote when reporting the problem.
    pub request_id: String,
}

impl ErrorBody {
    /// The body for `rejection`.
    pub fn new(rejection: &Rejection, request_id: &str) -> Self {
        Self {
            schema: SCHEMA.into(),
            schema_version: SCHEMA_VERSION,
            code: rejection.code,
            message: rejection.reason.into(),
            retryable: rejection.code.retryable(),
            request_id: request_id.into(),
        }
    }
}

/// An opaque identifier: ASCII, starts with a letter or digit, no path separator.
pub(super) fn is_id(text: &str) -> bool {
    text.len() <= MAX_ID_BYTES
        && text.starts_with(|c: char| c.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

fn is_lower_hex(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_digest(text: &str) -> bool {
    text.len() == 64 && is_lower_hex(text)
}

fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.iter().map(|g| g.len()).eq([8, 4, 4, 4, 12]) && groups.iter().all(|g| is_lower_hex(g))
}

/// Not empty, bounded, and free of control and direction characters.
pub(super) fn is_text(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= MAX_MESSAGE_BYTES
        && !text.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

/// Exactly `YYYY-MM-DDTHH:MM:SS.mmmZ`, a real calendar date.
fn is_timestamp(text: &str) -> bool {
    let shape = text.len() == 24
        && text
            .bytes()
            .zip(b"0000-00-00T00:00:00.000Z")
            .all(|(b, &want)| {
                if want == b'0' {
                    b.is_ascii_digit()
                } else {
                    b == want
                }
            });
    if !shape {
        return false;
    }
    let part = |from: usize, to: usize| text[from..to].parse::<u32>().unwrap_or(u32::MAX);
    let (year, month, day) = (part(0, 4), part(5, 7), part(8, 10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=days).contains(&day) && part(11, 13) < 24 && part(14, 16) < 60 && part(17, 19) < 60
}

fn header(schema: &str, version: u16) -> Result<(), Rejection> {
    if schema == SCHEMA && version == SCHEMA_VERSION {
        Ok(())
    } else {
        Err(reject(
            ErrorCode::Unsupported,
            "unsupported schema or version",
        ))
    }
}

/// A record with rules its field types cannot express.
pub trait Record: DeserializeOwned {
    /// Checks every rule of the record.
    fn validate(&self) -> Result<(), Rejection>;
}

/// Reads one record. The schema and version are checked first, so a newer record is reported as
/// unsupported and not as malformed. Duplicate and unknown fields are refused.
pub fn parse<T: Record>(bytes: &[u8]) -> Result<T, Rejection> {
    #[derive(Deserialize)]
    struct Header {
        schema: String,
        schema_version: u16,
    }
    let malformed = |_| reject(ErrorCode::Invalid, "not a valid record");
    let head: Header = serde_json::from_slice(bytes).map_err(malformed)?;
    header(&head.schema, head.schema_version)?;
    let record: T = serde_json::from_slice(bytes).map_err(malformed)?;
    record.validate()?;
    Ok(record)
}

/// Reads a request body, refusing one over [`MAX_REQUEST_BYTES`] before parsing it.
pub fn parse_body<T: Record>(bytes: &[u8]) -> Result<T, Rejection> {
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(reject(ErrorCode::TooLarge, "request body is over 1 MiB"));
    }
    parse(bytes)
}

impl EvidenceRef {
    fn check(&self) -> Result<(), Rejection> {
        ensure(
            is_id(&self.kind) && is_digest(&self.digest),
            "invalid evidence reference",
        )
    }
}

impl ResultRef {
    fn check(&self) -> Result<(), Rejection> {
        ensure(
            is_id(&self.format) && is_digest(&self.digest),
            "invalid result reference",
        )
    }
}

impl Profile {
    fn check(&self) -> Result<(), Rejection> {
        ensure(is_id(&self.name) && is_id(&self.version), "invalid profile")
    }
}

impl Metric {
    pub(super) fn check(&self) -> Result<(), Rejection> {
        ensure(
            is_id(&self.name) && is_id(&self.unit),
            "invalid metric name or unit",
        )?;
        ensure(
            self.value.is_none() == (self.status == MetricStatus::Unavailable),
            "a metric value is null exactly when it is unavailable",
        )?;
        ensure(
            self.kind == MetricKind::Gauge
                || self.total.is_none_or(|total| self.value <= Some(total)),
            "a counter is over its total",
        )
    }
}

impl Record for Envelope {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(
            is_uuid(&self.job_id) && self.parent_id.as_deref().is_none_or(is_uuid),
            "invalid job identifier",
        )?;
        ensure(
            self.parent_id.as_ref() != Some(&self.job_id),
            "a job is its own parent",
        )?;
        ensure(
            is_id(&self.project_id) && is_id(&self.target_id),
            "invalid project or target identifier",
        )?;
        ensure(
            [
                &self.source.component,
                &self.source.version,
                &self.source.revision,
            ]
            .into_iter()
            .all(|s| is_id(s)),
            "invalid source",
        )?;
        ensure(
            self.runtime.as_deref().is_none_or(is_digest),
            "invalid runtime digest",
        )?;
        ensure(
            self.attempt >= 1 && self.sequence.0 >= 1,
            "attempt and sequence start at 1",
        )?;
        ensure(is_timestamp(&self.emitted_at), "invalid time")?;
        ensure(
            self.message.as_deref().is_none_or(is_text),
            "invalid message",
        )?;
        ensure(
            self.error.is_some() == (self.state == State::Failed),
            "an error is present exactly when the job failed",
        )?;
        ensure(
            self.error
                .as_ref()
                .is_none_or(|e| is_id(&e.code) && is_text(&e.message)),
            "invalid error",
        )?;
        ensure(
            self.kind == JobKind::Campaign
                || !matches!(self.state, State::Paused | State::Resuming),
            "only a campaign can pause or resume",
        )?;
        ensure(
            self.event_type != EventType::Metrics || !self.metrics.is_empty(),
            "a metrics event has no metrics",
        )?;
        ensure(
            self.event_type != EventType::Evidence || !self.evidence.is_empty(),
            "an evidence event has no evidence",
        )?;
        ensure(
            self.evidence.len() <= MAX_EVIDENCE,
            "too many evidence references",
        )?;
        self.metrics.iter().try_for_each(Metric::check)?;
        self.evidence.iter().try_for_each(EvidenceRef::check)?;
        self.data().map(drop)
    }
}

impl Envelope {
    fn data(&self) -> Result<String, Rejection> {
        let data = serde_json::to_string(self)
            .map_err(|_| reject(ErrorCode::Unavailable, "an event could not be written"))?;
        if data.len() > MAX_EVENT_BYTES {
            return Err(reject(ErrorCode::TooLarge, "event is over 16 KiB"));
        }
        Ok(data)
    }

    /// The `text/event-stream` frame: `id` is the sequence, `event` the event type.
    pub fn sse_frame(&self) -> Result<String, Rejection> {
        let (id, event) = (self.sequence.0, self.event_type.as_str());
        Ok(format!(
            "id: {id}\nevent: {event}\ndata: {}\n\n",
            self.data()?
        ))
    }

    /// Checks that `next` may follow this event in the same job's journal.
    pub fn check_next(&self, next: &Self) -> Result<(), Rejection> {
        let conflict = |ok: bool, reason| {
            if ok {
                Ok(())
            } else {
                Err(reject(ErrorCode::Conflict, reason))
            }
        };
        conflict(
            self.job_id == next.job_id
                && self.parent_id == next.parent_id
                && self.project_id == next.project_id
                && self.target_id == next.target_id
                && self.kind == next.kind
                && (self.runtime.is_none() || self.runtime == next.runtime),
            "job identity changed",
        )?;
        conflict(!self.state.is_terminal(), "the job already ended")?;
        conflict(self.sequence < next.sequence, "sequence did not increase")?;
        conflict(self.elapsed_ms <= next.elapsed_ms, "elapsed time went back")?;
        conflict(
            self.state == next.state || self.state.successors(self.kind).contains(&next.state),
            "invalid state transition",
        )?;
        let resumed = self.state != State::Resuming && next.state == State::Resuming;
        conflict(
            self.attempt.checked_add(u32::from(resumed)) == Some(next.attempt),
            "only a resume starts the next attempt",
        )
    }
}

impl Record for Snapshot {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        self.latest.validate()?;
        let (kind, state) = (self.latest.kind, self.latest.state);
        ensure(
            self.high_water >= self.latest.sequence,
            "high water is behind the latest event",
        )?;
        ensure(
            self.controls
                .iter()
                .enumerate()
                .all(|(i, c)| c.applies(kind, state) && !self.controls[..i].contains(c)),
            "a control is repeated or does not apply to this state",
        )?;
        ensure(
            self.checkpoint.is_none() || kind == JobKind::Campaign,
            "only a campaign has a checkpoint",
        )?;
        ensure(
            self.checkpoint.is_some()
                || (state != State::Paused && !self.controls.contains(&Control::Resume)),
            "paused and resumable jobs need a checkpoint",
        )?;
        self.checkpoint
            .as_ref()
            .map_or(Ok(()), EvidenceRef::check)?;
        self.result.as_ref().map_or(Ok(()), ResultRef::check)?;
        ensure(
            self.last_heartbeat_at.as_deref().is_none_or(is_timestamp),
            "invalid time",
        )?;
        ensure(
            self.result.is_none() || state.is_terminal(),
            "a job that has not ended has no result",
        )?;
        ensure(
            state != State::Completed || (self.result.is_some() && !self.partial),
            "a completed job has a durable and complete result",
        )
    }
}

/// What the provider does with an accepted control request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlOutcome {
    /// `202`: apply the control.
    Accepted,
    /// `200`: a cancel found the job already ended. Return the snapshot unchanged.
    AlreadyEnded,
}

impl Snapshot {
    /// Decides a control request without changing the job.
    pub fn decide(
        &self,
        control: Control,
        request: &ControlRequest,
    ) -> Result<ControlOutcome, Rejection> {
        request.validate_for(control)?;
        let state = self.latest.state;
        if control == Control::Cancel {
            if state.is_terminal() {
                return Ok(ControlOutcome::AlreadyEnded);
            }
        } else if self.latest.kind != JobKind::Campaign {
            return Err(reject(
                ErrorCode::Unsupported,
                "this kind has no checkpoints",
            ));
        }
        if request.attempt != self.latest.attempt {
            return Err(reject(ErrorCode::Conflict, "the job is on another attempt"));
        }
        // A repeated cancel is the same request, so it is accepted again.
        if control == Control::Cancel && matches!(state, State::CancelRequested | State::Stopping) {
            return Ok(ControlOutcome::Accepted);
        }
        if !self.controls.contains(&control) {
            return Err(reject(
                ErrorCode::Conflict,
                "the control is not available now",
            ));
        }
        if control == Control::Resume
            && request.checkpoint.as_ref() != self.checkpoint.as_ref().map(|c| &c.digest)
        {
            return Err(reject(
                ErrorCode::IncompatibleCheckpoint,
                "the checkpoint is not the current one",
            ));
        }
        Ok(ControlOutcome::Accepted)
    }
}

impl Record for JobList {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(self.jobs.len() <= MAX_PAGE, "too many jobs in one page")?;
        ensure(
            self.next_cursor.as_deref().is_none_or(is_id),
            "invalid page cursor",
        )?;
        self.jobs.iter().try_for_each(Snapshot::validate)
    }
}

impl Record for JobResult {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(
            is_uuid(&self.job_id) && self.attempt >= 1,
            "invalid job identifier or attempt",
        )?;
        ensure(
            self.state.is_terminal(),
            "a job that has not ended has no result",
        )?;
        ensure(
            self.state != State::Completed || !self.partial,
            "a completed job has a durable and complete result",
        )?;
        self.result.check()
    }
}

impl Record for OperationRequest {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(
            [
                &self.project_id,
                &self.target_id,
                &self.input.reference,
                &self.backend,
            ]
            .into_iter()
            .all(|s| is_id(s)),
            "invalid identifier",
        )?;
        ensure(is_digest(&self.input.digest), "invalid input digest")?;
        self.profile.check()?;
        let b = &self.budget;
        ensure(
            b.max_elapsed_ms.0 > 0
                && b.max_cases.is_none_or(|v| v.0 > 0)
                && b.max_memory_bytes.is_none_or(|v| v.0 > 0),
            "a budget is zero",
        )
    }
}

impl OperationRequest {
    /// The request digest: SHA-256 over the length-framed schema and canonical JSON.
    pub fn digest(&self) -> Result<String, Rejection> {
        let value = serde_json::to_value(self)
            .map_err(|_| reject(ErrorCode::Unavailable, "a request could not be written"))?;
        Ok(framed_sha256(&[
            SCHEMA.as_bytes(),
            canonical_json(&value).as_bytes(),
        ]))
    }

    /// Checks a repeated idempotency key against the digest stored with it.
    pub fn check_replay(&self, stored_digest: &str) -> Result<(), Rejection> {
        if self.digest()? == stored_digest {
            Ok(())
        } else {
            Err(reject(
                ErrorCode::Conflict,
                "the idempotency key belongs to another request",
            ))
        }
    }
}

impl Record for ControlRequest {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(self.attempt >= 1, "attempt starts at 1")?;
        ensure(
            self.checkpoint.as_deref().is_none_or(is_digest),
            "invalid checkpoint digest",
        )
    }
}

impl ControlRequest {
    fn validate_for(&self, control: Control) -> Result<(), Rejection> {
        self.validate()?;
        ensure(
            !self.pause || control == Control::Checkpoint,
            "only a checkpoint can pause",
        )?;
        ensure(
            self.checkpoint.is_some() == (control == Control::Resume),
            "a checkpoint is named exactly when resuming",
        )
    }
}

impl Record for Capabilities {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(
            self.supported_versions.contains(&SCHEMA_VERSION),
            "the supported versions omit this one",
        )?;
        for (i, k) in self.kinds.iter().enumerate() {
            ensure(
                self.kinds[..i].iter().all(|other| other.kind != k.kind),
                "a kind is repeated",
            )?;
            ensure(
                k.controls
                    .iter()
                    .all(|c| *c == Control::Cancel || k.kind == JobKind::Campaign),
                "a control does not apply to its kind",
            )?;
            ensure(
                k.unavailable_reason.is_some() == k.profiles.is_empty()
                    && k.unavailable_reason.as_deref().is_none_or(is_text),
                "a kind needs profiles or a reason",
            )?;
            k.profiles.iter().try_for_each(Profile::check)?;
        }
        let (l, max) = (&self.limits, Limits::default());
        ensure(
            [
                (l.request_bytes, max.request_bytes),
                (l.event_bytes, max.event_bytes),
                (l.replay_events, max.replay_events),
                (l.subscriber_queue, max.subscriber_queue),
                (l.page_jobs, max.page_jobs),
                (l.active_jobs, max.active_jobs),
                (l.queued_jobs, max.queued_jobs),
            ]
            .iter()
            .all(|(value, max)| (1..=*max).contains(value)),
            "a limit is zero or over the contract limit",
        )
    }
}

impl Record for ErrorBody {
    fn validate(&self) -> Result<(), Rejection> {
        header(&self.schema, self.schema_version)?;
        ensure(
            is_text(&self.message) && is_id(&self.request_id),
            "invalid error",
        )
    }
}

/// JSON with sorted keys and no spaces. Records hold no floats.
fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, &Value> = map.iter().collect();
            let members: Vec<String> = sorted
                .into_iter()
                .map(|(k, v)| format!("{}:{}", Value::from(k.as_str()), canonical_json(v)))
                .collect();
            format!("{{{}}}", members.join(","))
        }
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", items.join(","))
        }
        scalar => scalar.to_string(),
    }
}

/// Lower-case SHA-256 over each part preceded by its length as a big-endian `u64`.
fn framed_sha256(parts: &[&[u8]]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// An OPS-1 route. No route is served by this release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route<'a> {
    /// `GET /api/v2/capabilities`
    Capabilities,
    /// `POST /api/v2/jobs`
    Create,
    /// `GET /api/v2/jobs`
    List,
    /// `GET /api/v2/jobs/{id}`
    Show(&'a str),
    /// `GET /api/v2/jobs/{id}/events`
    Events(&'a str),
    /// `GET /api/v2/jobs/{id}/result`
    Result(&'a str),
    /// `POST /api/v2/jobs/{id}/cancel`, `/checkpoint` or `/resume`
    Control(&'a str, Control),
}

impl<'a> Route<'a> {
    /// Finds the route for a method and a path without its query. Anything else is `not-found`.
    pub fn find(method: &str, path: &'a str) -> Result<Self, Rejection> {
        let absent = reject(ErrorCode::NotFound, "no such route or job");
        let rest = path
            .strip_prefix("/api/v2/")
            .ok_or_else(|| absent.clone())?;
        let parts: Vec<&str> = rest.split('/').collect();
        if let ["jobs", id, ..] = parts[..]
            && !is_uuid(id)
        {
            return Err(absent);
        }
        match (method, &parts[..]) {
            ("GET", ["capabilities"]) => Ok(Self::Capabilities),
            ("POST", ["jobs"]) => Ok(Self::Create),
            ("GET", ["jobs"]) => Ok(Self::List),
            ("GET", ["jobs", id]) => Ok(Self::Show(id)),
            ("GET", ["jobs", id, "events"]) => Ok(Self::Events(id)),
            ("GET", ["jobs", id, "result"]) => Ok(Self::Result(id)),
            ("POST", ["jobs", id, action]) => Control::ALL
                .iter()
                .find(|c| c.as_str() == *action)
                .map(|c| Self::Control(id, *c))
                .ok_or(absent),
            _ => Err(absent),
        }
    }
}

/// What a provider allows. One provider serves one workspace.
#[derive(Clone, Copy, Debug)]
pub struct Access<'a> {
    /// Allowed `Host` values, with the port.
    pub hosts: &'a [&'a str],
    /// The one allowed browser origin.
    pub origin: &'a str,
    /// Whether local execution was enabled explicitly.
    pub execution: bool,
}

/// The session found for a presented bearer token.
#[derive(Clone, Copy, Debug)]
pub struct Session<'a> {
    /// The project this session is bound to.
    pub project_id: &'a str,
    /// Time since its last accepted request.
    pub idle: Duration,
}

impl Access<'_> {
    /// Admits a request, checking host, origin, session and execution in that order. `session` is
    /// `None` for a missing, unknown or revoked token. A missing origin is allowed, because a
    /// client that is not a browser sends none and still needs the token.
    pub fn admit(
        &self,
        route: Route<'_>,
        host: Option<&str>,
        origin: Option<&str>,
        session: Option<Session<'_>>,
    ) -> Result<(), Rejection> {
        if !host.is_some_and(|h| self.hosts.contains(&h)) {
            return Err(reject(ErrorCode::Prohibited, "host not allowed"));
        }
        if origin.is_some_and(|o| o != self.origin) {
            return Err(reject(ErrorCode::Prohibited, "origin not allowed"));
        }
        if session.is_none_or(|s| s.idle >= SESSION_IDLE) {
            return Err(reject(ErrorCode::Expired, "session missing or expired"));
        }
        let executes = matches!(route, Route::Create | Route::Control(_, Control::Resume));
        if executes && !self.execution {
            return Err(reject(
                ErrorCode::Prohibited,
                "local execution is not enabled",
            ));
        }
        Ok(())
    }
}

impl Session<'_> {
    /// Checks that a job belongs to this session. A foreign job looks absent.
    pub fn owns(&self, project_id: &str) -> Result<(), Rejection> {
        if self.project_id == project_id {
            Ok(())
        } else {
            Err(reject(ErrorCode::NotFound, "no such route or job"))
        }
    }
}

/// Checks `Last-Event-ID` and returns the sequence to replay after. `oldest` is the oldest event
/// still kept and `latest` the newest one. The header is required: read the snapshot first.
pub fn resume_after(
    last_event_id: Option<&str>,
    oldest: Decimal,
    latest: Decimal,
) -> Result<Decimal, Rejection> {
    let cursor = last_event_id
        .and_then(parse_decimal)
        .ok_or_else(|| reject(ErrorCode::Invalid, "a valid Last-Event-ID is required"))?;
    if cursor > latest.0 || cursor < oldest.0.saturating_sub(1) {
        return Err(reject(
            ErrorCode::StaleCursor,
            "read the snapshot and subscribe again",
        ));
    }
    Ok(Decimal(cursor))
}

/// What a consumer does with a received event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// The next event: apply it.
    Apply,
    /// Already applied: ignore it.
    Duplicate,
    /// Events are missing: replace the state from the snapshot.
    Resync,
}

impl Delivery {
    /// Classifies `event` for a consumer that has applied everything up to `cursor`.
    pub fn of(cursor: Decimal, event: &Envelope) -> Self {
        if event.sequence <= cursor {
            Self::Duplicate
        } else if event.event_type == EventType::Resync || event.sequence.0 - cursor.0 > 1 {
            Self::Resync
        } else {
            Self::Apply
        }
    }
}
