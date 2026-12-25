//! `tokenscope runtime`: read-only views of saved EXEC-1 records (R3 B2).
//!
//! It runs nothing. It shows the capabilities a backend advertised, what one execution observed, and
//! a field by field comparison of two observations. A field that was not observed is never counted
//! as equal.
//!
//! shortcut: the pinned Framework has no EXEC-1 reader, so this reads handshake, observation and
//! failure records itself and does not recompute their digests; the comparison allows no declared
//! differences. Use the Framework's `ExecutionEnvelope` and comparison record once Master adopts
//! them (D2).

use std::{
    collections::BTreeMap,
    fmt::Write as _,
    io::{IsTerminal as _, Write},
    path::{Path, PathBuf},
};

use clap::Subcommand;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokenscope_model::evidence_view::Evidence;
use tokenscope_tui::r3::runtime as tui;

use crate::{EXIT_OK, capabilities::CapabilityFormat, commands::CliError, evidence_view::shown};

const SCHEMA: &str = "tokenscope.execution.v2";
const VERSION: u64 = 2;
/// The EXEC-1 limit of one envelope.
const MAX_BYTES: usize = 1 << 20;
/// Every EXEC-1 capability, in the order a handshake lists them.
const CAPABILITIES: [&str; 17] = [
    "transaction_legacy",
    "transaction_v0",
    "lookup_tables",
    "signing",
    "signature_verification",
    "blockhash_check",
    "durable_nonce",
    "fees",
    "feature_control",
    "compute_limit",
    "clock_control",
    "sysvar_control",
    "cpi_detail",
    "cpi_privileges",
    "instruction_tracing",
    "snapshot_restore",
    "reference_mode",
];
/// The record is of a schema, version or kind this command does not read.
const EXIT_UNSUPPORTED: i32 = 4;
/// The two records are no evidence about each other.
const EXIT_NOT_COMPARABLE: i32 = 5;

/// `tokenscope runtime` subcommands.
#[derive(Debug, Subcommand)]
pub enum RuntimeCommand {
    /// Show saved EXEC-1 records: runtime flags, or validation stage, fee, nonce and balance deltas.
    Show {
        /// EXEC-1 handshake, observation or failure files.
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// Compare two saved observations field by field. Exit 5 if they cannot be compared.
    Compare {
        /// EXEC-1 observation or failure file.
        left: PathBuf,
        /// EXEC-1 observation or failure file.
        right: PathBuf,
        /// Output format.
        #[arg(long, value_enum, default_value = "text")]
        format: CapabilityFormat,
    },
    /// Read saved EXEC-1 records in the terminal. Two observations also get a comparison page.
    Ui {
        /// EXEC-1 handshake, observation or failure files.
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    schema: String,
    schema_version: u16,
    producer: Value,
    target_sha256: Value,
    input_sha256: Evidence<String>,
    configuration_sha256: Value,
    runtime_sha256: Option<String>,
    evidence: Value,
    limitations: Vec<String>,
    body: Body,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "record", rename_all = "snake_case")]
enum Body {
    Handshake(Box<Handshake>),
    Observation(Box<Observation>),
    Failure(FailureRecord),
}

#[derive(Debug, Serialize, Deserialize)]
struct Handshake {
    identity: Identity,
    capabilities: Vec<Capability>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Identity {
    runtime: Runtime,
    backend: Evidence<String>,
    backend_version: Evidence<String>,
    host_triple: Evidence<String>,
    worker_sha256: Value,
    active_features: Evidence<Vec<String>>,
    builtins: Value,
    programs: Value,
    config_sha256: Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct Runtime {
    schema_version: u32,
    name: String,
    version: String,
    features: Vec<String>,
    lock_sha256: Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct Capability {
    id: String,
    status: Status,
    reason: Option<String>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Supported,
    Unavailable,
    Conditional,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stage {
    Setup,
    Validation,
    Execution,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Unsupported,
    SetupError,
    ValidationRejected,
    ExecutionFailed,
    Executed,
    InvariantViolated,
    NotComparable,
    Interrupted,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Outcome {
    kind: Kind,
    execution: Option<Kind>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum StageResult {
    Succeeded,
    Failed { error: String },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct State {
    owner: String,
    lamports: String,
    executable: bool,
    rent_epoch: Evidence<String>,
    data_len: u64,
    data_sha256: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Account {
    address: String,
    before: Evidence<State>,
    after: Evidence<State>,
    lamports_delta: Evidence<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Nonce {
    account: String,
    before: String,
    after: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Observation {
    case_id: String,
    request_sha256: Value,
    runtime_sha256: String,
    stage: Stage,
    validation: Evidence<StageResult>,
    program: Evidence<StageResult>,
    accounts: Evidence<Vec<Account>>,
    fee_lamports: Evidence<String>,
    nonce: Evidence<Nonce>,
    compute_units: Evidence<String>,
    invocations: Value,
    logs_sha256: Value,
    logs_truncated: Evidence<bool>,
    outcome: Outcome,
    limitations: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct FailureRecord {
    outcome: Kind,
    stage: Stage,
    code: String,
    reason: String,
}

/// Why a file is not shown.
enum Refused {
    Invalid(String),
    Unsupported(String),
    /// The output could not be written.
    Output(CliError),
}

impl From<CliError> for Refused {
    fn from(e: CliError) -> Self {
        Self::Output(e)
    }
}

impl From<std::io::Error> for Refused {
    fn from(e: std::io::Error) -> Self {
        Self::Output(e.into())
    }
}

struct Record {
    file: String,
    envelope: Envelope,
}

/// Every string of a record is printable ASCII, so none can drive a terminal.
fn printable(value: &Value) -> bool {
    let text = |s: &str| s.len() <= 512 && s.bytes().all(|b| (0x20..0x7f).contains(&b));
    match value {
        Value::String(s) => text(s),
        Value::Array(items) => items.iter().all(printable),
        Value::Object(map) => map.iter().all(|(k, v)| text(k) && printable(v)),
        _ => true,
    }
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Refused> {
    serde_json::from_str(text).map_err(|e| Refused::Invalid(e.to_string()))
}

fn read_envelope(text: &str) -> Result<Envelope, Refused> {
    if text.len() > MAX_BYTES {
        return Err(Refused::Invalid("over the 1 MiB limit of a record".into()));
    }
    let value: Value = parse(text)?;
    let other_schema = value["schema"].as_str().is_some_and(|s| s != SCHEMA);
    let other_version = value["schema_version"]
        .as_u64()
        .is_some_and(|v| v != VERSION);
    if other_schema || other_version {
        return Err(Refused::Unsupported(format!(
            "only {SCHEMA} version {VERSION} is read"
        )));
    }
    if matches!(
        value["body"]["kind"].as_str(),
        Some("limits" | "fixture" | "request" | "snapshot" | "migration")
    ) {
        return Err(Refused::Unsupported(
            "only handshake, observation and failure records are shown".into(),
        ));
    }
    let envelope: Envelope = parse(text)?;
    // Writing the record back must give the same document: no field was unknown or left out.
    if serde_json::to_value(&envelope).ok().as_ref() != Some(&value) || !printable(&value) {
        return Err(Refused::Invalid(
            "a field is unknown, missing, or not printable ASCII".into(),
        ));
    }
    check(&envelope).map_err(|why| Refused::Invalid(why.into()))?;
    Ok(envelope)
}

/// A canonical decimal, as EXEC-1 writes every quantity.
fn decimal<T: std::str::FromStr + ToString>(text: &str) -> Result<T, &'static str> {
    text.parse::<T>()
        .ok()
        .filter(|n| n.to_string() == text)
        .ok_or("a quantity is not a canonical decimal")
}

fn check_quantity(value: &Evidence<String>) -> Result<(), &'static str> {
    if let Evidence::Observed { value } = value {
        decimal::<u64>(value)?;
    }
    Ok(())
}

/// Lamports of one side of an account. `None` if it was not observed.
fn lamports(state: &Evidence<State>) -> Result<Option<i128>, &'static str> {
    Ok(match state {
        Evidence::Observed { value } => Some(decimal::<u64>(&value.lamports)?.into()),
        Evidence::Absent => Some(0),
        _ => None,
    })
}

/// The EXEC-1 rules behind what is shown, so that no record reads as a pass it does not record.
fn check(envelope: &Envelope) -> Result<(), &'static str> {
    match &envelope.body {
        Body::Handshake(handshake) => {
            let listed = handshake.capabilities.iter().map(|c| c.id.as_str());
            if !listed.eq(CAPABILITIES) {
                return Err("a handshake lists every capability once, in order");
            }
            if handshake
                .capabilities
                .iter()
                .any(|c| c.reason.is_none() != (c.status == Status::Supported))
            {
                return Err("a capability has a reason exactly when it is not supported");
            }
            let runtime = &handshake.identity.runtime;
            if runtime.name.is_empty() || runtime.version.is_empty() {
                return Err("the runtime has no name or version");
            }
            if let Evidence::Observed { value } = &handshake.identity.active_features
                && !value.windows(2).all(|w| w[0] < w[1])
            {
                return Err("active features are not sorted and unique");
            }
        }
        Body::Observation(o) => {
            if envelope.runtime_sha256.as_ref() != Some(&o.runtime_sha256) {
                return Err("the envelope runtime is not the runtime of the record");
            }
            check_outcome(o)?;
            check_quantity(&o.fee_lamports)?;
            check_quantity(&o.compute_units)?;
            let Evidence::Observed { value: accounts } = &o.accounts else {
                return Ok(());
            };
            if !accounts.windows(2).all(|w| w[0].address < w[1].address) {
                return Err("accounts are not sorted and unique");
            }
            for account in accounts {
                let sides = lamports(&account.before)?.zip(lamports(&account.after)?);
                let delta = match &account.lamports_delta {
                    Evidence::Observed { value } => Some(decimal::<i128>(value)?),
                    _ => None,
                };
                if delta.is_some_and(|d| sides.is_none_or(|(b, a)| a - b != d)) {
                    return Err("a lamports delta is not the difference of its two sides");
                }
            }
        }
        Body::Failure(f) => {
            if matches!(
                f.outcome,
                Kind::Executed
                    | Kind::ExecutionFailed
                    | Kind::InvariantViolated
                    | Kind::NotComparable
            ) {
                return Err("that outcome needs an observation");
            }
        }
    }
    Ok(())
}

fn check_outcome(o: &Observation) -> Result<(), &'static str> {
    const CONTRADICTS: &str = "the outcome contradicts the stage or the results";
    let Outcome { kind, execution } = o.outcome;
    let verdict = |k| matches!(k, Kind::InvariantViolated | Kind::NotComparable);
    if verdict(kind) != execution.is_some() || execution.is_some_and(verdict) {
        return Err("a verdict keeps the execution outcome, and nothing else does");
    }
    let succeeded = |r: &Evidence<StageResult>| matches!(r, Evidence::Observed { value } if *value == StageResult::Succeeded);
    let failed = |r: &Evidence<StageResult>| matches!(r, Evidence::Observed { value } if *value != StageResult::Succeeded);
    let none = |r: &Evidence<StageResult>| !matches!(r, Evidence::Observed { .. });
    let holds = match execution.unwrap_or(kind) {
        Kind::Executed => o.stage == Stage::Complete && succeeded(&o.program),
        Kind::ExecutionFailed => o.stage == Stage::Execution && failed(&o.program),
        Kind::ValidationRejected => {
            o.stage == Stage::Validation && failed(&o.validation) && none(&o.program)
        }
        Kind::Unsupported | Kind::SetupError => {
            o.stage == Stage::Setup && none(&o.validation) && none(&o.program)
        }
        _ => true,
    };
    if holds { Ok(()) } else { Err(CONTRADICTS) }
}

fn word<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unavailable".into())
}

fn outcome_word(outcome: Outcome) -> String {
    match outcome.execution {
        Some(execution) => format!("{} (execution {})", word(&outcome.kind), word(&execution)),
        None => word(&outcome.kind),
    }
}

fn result_word(result: &StageResult) -> String {
    match result {
        StageResult::Succeeded => "succeeded".into(),
        StageResult::Failed { error } => format!("failed: {error}"),
    }
}

/// The durable nonce across runtimes: whether it moved, not the runtime's own blockhash.
fn nonce_word(nonce: &Nonce) -> String {
    let moved = if nonce.before == nonce.after {
        "unchanged"
    } else {
        "advanced"
    };
    format!("{} {moved}", nonce.account)
}

fn state_word(s: &State) -> String {
    format!(
        "owner {} lamports {} executable {} data {} bytes {}",
        s.owner, s.lamports, s.executable, s.data_len, s.data_sha256
    )
}

fn list(items: &[String]) -> String {
    if items.is_empty() {
        "none".into()
    } else {
        items.join(", ")
    }
}

impl Record {
    fn load(path: &Path) -> Result<Self, Refused> {
        let file = path.display().to_string().replace(char::is_control, "?");
        let refused = |r| match r {
            Refused::Invalid(why) => {
                Refused::Invalid(format!("{file}: {}", why.replace(char::is_control, "?")))
            }
            Refused::Unsupported(why) => Refused::Unsupported(format!("{file}: {why}")),
            other => other,
        };
        let text = tokenscope_core::read_document(path)
            .map_err(|e| refused(Refused::Invalid(e.to_string())))?;
        let envelope = read_envelope(&text).map_err(refused)?;
        Ok(Self { file, envelope })
    }

    fn text(&self) -> String {
        let mut out = String::new();
        let mut line = |name: &str, value: String| {
            let _ = writeln!(out, "{name:11}{value}");
        };
        line("file", self.file.clone());
        match &self.envelope.body {
            Body::Handshake(h) => {
                let id = &h.identity;
                line("record", "runtime handshake".into());
                line(
                    "runtime",
                    format!("{} {}", id.runtime.name, id.runtime.version),
                );
                line(
                    "backend",
                    format!(
                        "{} {} on {}",
                        shown(&id.backend, Clone::clone),
                        shown(&id.backend_version, Clone::clone),
                        shown(&id.host_triple, Clone::clone)
                    ),
                );
                line(
                    "digest",
                    self.envelope.runtime_sha256.clone().unwrap_or("-".into()),
                );
                line("features", list(&id.runtime.features));
                line("active", shown(&id.active_features, |f| list(f)));
                line("flags", String::new());
                for c in &h.capabilities {
                    let reason = c.reason.as_ref().map(|r| format!(": {r}"));
                    line(
                        "",
                        format!(
                            "{:23}{}{}",
                            c.id,
                            word(&c.status),
                            reason.unwrap_or_default()
                        ),
                    );
                }
            }
            Body::Observation(o) => {
                line("record", "observation".into());
                line("case", o.case_id.clone());
                line("digest", o.runtime_sha256.clone());
                line("outcome", outcome_word(o.outcome));
                line("stage", word(&o.stage));
                line("validation", shown(&o.validation, result_word));
                line("program", shown(&o.program, result_word));
                line("fee", shown(&o.fee_lamports, |f| format!("{f} lamports")));
                line(
                    "nonce",
                    shown(&o.nonce, |n| {
                        format!("{} ({} -> {})", nonce_word(n), n.before, n.after)
                    }),
                );
                line("compute", shown(&o.compute_units, Clone::clone));
                line(
                    "accounts",
                    shown(&o.accounts, |a| format!("{}, lamports delta:", a.len())),
                );
                if let Evidence::Observed { value } = &o.accounts {
                    for a in value {
                        let delta = shown(&a.lamports_delta, Clone::clone);
                        line("", format!("{} {delta}", a.address));
                    }
                }
            }
            Body::Failure(f) => {
                line("record", "failure".into());
                line("outcome", word(&f.outcome));
                line("stage", word(&f.stage));
                line("code", f.code.clone());
                line("reason", f.reason.clone());
            }
        }
        for limitation in limitations(&self.envelope) {
            line("limitation", limitation.clone());
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Relation {
    Same,
    Different,
    Missing,
}

#[derive(Debug, Serialize)]
struct Field {
    field: String,
    left: String,
    right: String,
    relation: Relation,
}

fn relate<T: PartialEq>(left: &Evidence<T>, right: &Evidence<T>) -> Relation {
    use Evidence::{Absent, Observed};
    match (left, right) {
        (Observed { value: l }, Observed { value: r }) if l == r => Relation::Same,
        (Absent, Absent) => Relation::Same,
        (Observed { .. } | Absent, Observed { .. } | Absent) => Relation::Different,
        _ => Relation::Missing,
    }
}

fn field<T: PartialEq>(
    name: impl Into<String>,
    left: &Evidence<T>,
    right: &Evidence<T>,
    show: impl Fn(&T) -> String,
) -> Field {
    Field {
        field: name.into(),
        relation: relate(left, right),
        left: shown(left, &show),
        right: shown(right, &show),
    }
}

fn observed<T>(value: T) -> Evidence<T> {
    Evidence::Observed { value }
}

/// The same availability, with the value as it is compared.
fn map<T>(evidence: &Evidence<T>, f: impl FnOnce(&T) -> String) -> Evidence<String> {
    match evidence {
        Evidence::Observed { value } => observed(f(value)),
        Evidence::Absent => Evidence::Absent,
        Evidence::Missing => Evidence::Missing,
        Evidence::Unknown => Evidence::Unknown,
        Evidence::Redacted => Evidence::Redacted,
        Evidence::Unavailable => Evidence::Unavailable,
    }
}

/// One backend may not observe the rent epoch, so it only counts when both did.
fn starts_differ(a: &Evidence<State>, b: &Evidence<State>) -> bool {
    let rent = match (a, b) {
        (Evidence::Observed { value: a }, Evidence::Observed { value: b }) => {
            relate(&a.rent_epoch, &b.rent_epoch)
        }
        _ => Relation::Same,
    };
    rent == Relation::Different
        || relate(&map(a, state_word), &map(b, state_word)) == Relation::Different
}

fn accounts(o: &Observation) -> BTreeMap<&str, &Account> {
    match &o.accounts {
        Evidence::Observed { value } => value.iter().map(|a| (a.address.as_str(), a)).collect(),
        _ => BTreeMap::new(),
    }
}

/// Why two records say nothing about each other.
fn not_comparable(left: &Record, right: &Record) -> Option<String> {
    for (side, record) in [("left", left), ("right", right)] {
        match &record.envelope.body {
            Body::Failure(f) => {
                return Some(format!(
                    "{side} has no observation: {} ({})",
                    word(&f.outcome),
                    f.code
                ));
            }
            Body::Observation(o)
                if !matches!(
                    o.outcome.kind,
                    Kind::Executed
                        | Kind::ExecutionFailed
                        | Kind::ValidationRejected
                        | Kind::InvariantViolated
                ) =>
            {
                return Some(format!("{side} outcome is {}", outcome_word(o.outcome)));
            }
            _ => {}
        }
    }
    let (Body::Observation(l), Body::Observation(r)) = (&left.envelope.body, &right.envelope.body)
    else {
        return Some("a handshake is not an execution".into());
    };
    if l.case_id != r.case_id {
        return Some("different cases".into());
    }
    if !matches!(
        (&left.envelope.input_sha256, &right.envelope.input_sha256),
        (Evidence::Observed { value: a }, Evidence::Observed { value: b }) if a == b
    ) {
        return Some("the input digests differ or are not recorded".into());
    }
    let others = accounts(r);
    let moved = accounts(l).into_iter().any(|(address, a)| {
        others
            .get(address)
            .is_some_and(|b| starts_differ(&a.before, &b.before))
    });
    moved.then(|| "different starting account state".into())
}

fn fields(l: &Observation, r: &Observation) -> Vec<Field> {
    let mut rows = vec![
        field("outcome", &observed(l.outcome), &observed(r.outcome), |o| {
            outcome_word(*o)
        }),
        field("stage", &observed(l.stage), &observed(r.stage), word),
        field("validation", &l.validation, &r.validation, result_word),
        field("program", &l.program, &r.program, result_word),
        field("fee", &l.fee_lamports, &r.fee_lamports, Clone::clone),
    ];
    rows.push(field(
        "nonce",
        &map(&l.nonce, nonce_word),
        &map(&r.nonce, nonce_word),
        Clone::clone,
    ));
    // Compute is not expected to match between two runtimes.
    if l.runtime_sha256 == r.runtime_sha256 {
        rows.push(field(
            "compute",
            &l.compute_units,
            &r.compute_units,
            Clone::clone,
        ));
    }
    let (left, right) = (accounts(l), accounts(r));
    if !matches!(
        (&l.accounts, &r.accounts),
        (Evidence::Observed { .. }, Evidence::Observed { .. })
    ) {
        let listed = |a| shown(a, |a: &Vec<Account>| format!("{} listed", a.len()));
        rows.push(Field {
            field: "accounts".into(),
            left: listed(&l.accounts),
            right: listed(&r.accounts),
            relation: Relation::Missing,
        });
        return rows;
    }
    let mut addresses: Vec<&str> = left.keys().chain(right.keys()).copied().collect();
    addresses.sort_unstable();
    addresses.dedup();
    for address in addresses {
        let (Some(a), Some(b)) = (left.get(address), right.get(address)) else {
            let listed = |found: bool| if found { "listed" } else { "not listed" }.to_owned();
            rows.push(Field {
                field: format!("account {address}"),
                left: listed(left.contains_key(address)),
                right: listed(right.contains_key(address)),
                relation: Relation::Missing,
            });
            continue;
        };
        rows.push(field(
            format!("state {address}"),
            &map(&a.after, state_word),
            &map(&b.after, state_word),
            Clone::clone,
        ));
        if let (Evidence::Observed { value: x }, Evidence::Observed { value: y }) =
            (&a.after, &b.after)
        {
            rows.push(field(
                format!("rent epoch {address}"),
                &x.rent_epoch,
                &y.rent_epoch,
                Clone::clone,
            ));
        }
        rows.push(field(
            format!("lamports delta {address}"),
            &a.lamports_delta,
            &b.lamports_delta,
            Clone::clone,
        ));
    }
    rows
}

struct Comparison {
    json: Value,
    text: String,
    comparable: bool,
}

fn limitations(envelope: &Envelope) -> Vec<&String> {
    let record = match &envelope.body {
        Body::Observation(o) => o.limitations.as_slice(),
        _ => &[],
    };
    envelope.limitations.iter().chain(record).collect()
}

fn side(record: &Record) -> Value {
    let (case, outcome) = match &record.envelope.body {
        Body::Observation(o) => (Some(&o.case_id), outcome_word(o.outcome)),
        Body::Failure(f) => (None, word(&f.outcome)),
        Body::Handshake(_) => (None, "handshake".into()),
    };
    json!({
        "file": record.file,
        "case_id": case,
        "limitations": limitations(&record.envelope),
        "runtime_sha256": record.envelope.runtime_sha256,
        "outcome": outcome,
    })
}

fn compare(left: &Record, right: &Record) -> Comparison {
    let mut text = String::from("Field by field, with no declared differences allowed.\n");
    for (name, record) in [("left", left), ("right", right)] {
        let side = side(record);
        let _ = writeln!(
            text,
            "{name:6}{}  runtime {}  {}",
            record.file,
            side["runtime_sha256"].as_str().unwrap_or("-"),
            side["outcome"].as_str().unwrap_or("-"),
        );
        for limitation in limitations(&record.envelope) {
            let _ = writeln!(text, "      limitation: {limitation}");
        }
    }
    let mut json = json!({
        "schema": "tokenscope.execution-comparison",
        "schema_version": 1,
        "left": side(left),
        "right": side(right),
        "comparable": false,
        "reason": null,
        "counts": null,
        "fee_delta_lamports": null,
        "fields": [],
    });
    let reason = not_comparable(left, right);
    let (None, Body::Observation(l), Body::Observation(r)) =
        (&reason, &left.envelope.body, &right.envelope.body)
    else {
        let reason = reason.unwrap_or_default();
        let _ = writeln!(text, "comparable: no, {reason}");
        json["reason"] = reason.into();
        return Comparison {
            json,
            text,
            comparable: false,
        };
    };
    let rows = fields(l, r);
    let count = |relation| rows.iter().filter(|f| f.relation == relation).count();
    let (same, different, missing) = (
        count(Relation::Same),
        count(Relation::Different),
        count(Relation::Missing),
    );
    // Both were checked to be canonical u64 when read.
    let fee_delta = match (&l.fee_lamports, &r.fee_lamports) {
        (Evidence::Observed { value: a }, Evidence::Observed { value: b }) => a
            .parse::<i128>()
            .ok()
            .zip(b.parse::<i128>().ok())
            .map(|(a, b)| (b - a).to_string()),
        _ => None,
    };
    let _ = writeln!(text, "comparable: yes");
    let _ = writeln!(
        text,
        "fields: {same} same, {different} different, {missing} not observed"
    );
    let _ = writeln!(
        text,
        "fee delta: {}",
        fee_delta.as_deref().unwrap_or("not observed")
    );
    let both = |f: &str| {
        rows.iter()
            .find(|row| row.field == f)
            .map(|row| format!("left {}, right {}", row.left, row.right))
            .unwrap_or_default()
    };
    let _ = writeln!(text, "nonce: {}", both("nonce"));
    for (title, relation) in [
        ("different", Relation::Different),
        ("not observed", Relation::Missing),
    ] {
        for f in rows.iter().filter(|f| f.relation == relation) {
            let _ = writeln!(
                text,
                "{title}: {}\n  left  {}\n  right {}",
                f.field, f.left, f.right
            );
        }
    }
    json["comparable"] = true.into();
    json["counts"] = json!({ "same": same, "different": different, "missing": missing });
    json["fee_delta_lamports"] = json!(fee_delta);
    json["fields"] = json!(rows);
    Comparison {
        json,
        text,
        comparable: true,
    }
}

fn load_all(files: &[PathBuf]) -> Result<Vec<Record>, Refused> {
    files.iter().map(|f| Record::load(f)).collect()
}

fn page(title: &str, text: &str) -> tui::Page {
    tui::Page {
        title: title.to_owned(),
        lines: text.lines().map(str::to_owned).collect(),
    }
}

/// One page per file, after a comparison page when exactly two files are executions.
fn pages(records: &[Record]) -> Vec<tui::Page> {
    let executions: Vec<&Record> = records
        .iter()
        .filter(|r| !matches!(r.envelope.body, Body::Handshake(_)))
        .collect();
    let comparison = match executions[..] {
        [left, right] => Some(page("Comparison", &compare(left, right).text)),
        _ => None,
    };
    comparison
        .into_iter()
        .chain(records.iter().map(|r| page(&r.file, &r.text())))
        .collect()
}

fn print(out: &mut dyn Write, value: &Value) -> Result<(), CliError> {
    let text = serde_json::to_string_pretty(value).map_err(|e| CliError::Setup(e.to_string()))?;
    writeln!(out, "{text}")?;
    Ok(())
}

fn execute(command: RuntimeCommand, out: &mut dyn Write) -> Result<i32, Refused> {
    match command {
        RuntimeCommand::Show { files, format } => {
            // Every file is read before anything is printed.
            let records = load_all(&files)?;
            if format == CapabilityFormat::Json {
                let records: Vec<Value> = records
                    .iter()
                    .map(|r| json!({ "file": r.file, "record": r.envelope }))
                    .collect();
                let view = json!({
                    "schema": "tokenscope.execution-view",
                    "schema_version": 1,
                    "records": records,
                });
                print(out, &view)?;
            } else {
                let text: Vec<String> = records.iter().map(Record::text).collect();
                write!(out, "{}", text.join("\n"))?;
            }
        }
        RuntimeCommand::Compare {
            left,
            right,
            format,
        } => {
            let (left, right) = (Record::load(&left)?, Record::load(&right)?);
            if [&left, &right]
                .iter()
                .any(|r| matches!(r.envelope.body, Body::Handshake(_)))
            {
                return Err(Refused::Invalid(
                    "compare needs observation or failure records, not a handshake".into(),
                ));
            }
            let comparison = compare(&left, &right);
            if format == CapabilityFormat::Json {
                print(out, &comparison.json)?;
            } else {
                write!(out, "{}", comparison.text)?;
            }
            if !comparison.comparable {
                return Ok(EXIT_NOT_COMPARABLE);
            }
        }
        RuntimeCommand::Ui { files } => {
            let records = load_all(&files)?;
            if !std::io::stdout().is_terminal() {
                return Err(Refused::Invalid("`runtime ui` needs a terminal".into()));
            }
            tui::run(pages(&records))?;
        }
    }
    Ok(EXIT_OK)
}

pub(crate) fn run(command: RuntimeCommand, out: &mut dyn Write) -> Result<i32, CliError> {
    match execute(command, out) {
        Ok(code) => Ok(code),
        Err(Refused::Invalid(why)) => Err(CliError::Usage(why)),
        Err(Refused::Unsupported(why)) => {
            eprintln!("error: {why}");
            Ok(EXIT_UNSUPPORTED)
        }
        Err(Refused::Output(error)) => Err(error),
    }
}
