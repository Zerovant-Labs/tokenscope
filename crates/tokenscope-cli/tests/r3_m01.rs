//! OPS-1 contract tests. Each case comes from the frozen fixtures, so Web and the provider can run
//! the same ones.

use std::{fs, path::PathBuf, time::Duration};

use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokenscope_cli::r3::operation::*;

const FILES: [&str; 3] = [
    "contracts/r3/OPS-1.json",
    "fixtures/r3/OPS-1/invalid.json",
    "fixtures/r3/OPS-1/valid.json",
];

fn bytes(path: &str) -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read(root.join(path)).unwrap()
}

fn load(path: &str) -> Value {
    serde_json::from_slice(&bytes(path)).unwrap()
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn items<'a>(doc: &'a Value, name: &str) -> &'a [Value] {
    let list = doc[name].as_array().unwrap();
    assert!(!list.is_empty(), "{name}");
    list
}

fn text<'a>(case: &'a Value, name: &str) -> &'a str {
    case[name].as_str().unwrap()
}

/// The named valid record: its type and document.
fn record<'a>(valid: &'a Value, name: &str) -> (&'a str, &'a Value) {
    let found = items(valid, "records")
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no record {name}"));
    (text(found, "record"), &found["document"])
}

fn patched(document: &Value, case: &Value) -> Value {
    let mut out = document.clone();
    for pointer in case["remove"].as_array().into_iter().flatten() {
        let (parent, key) = pointer.as_str().unwrap().rsplit_once('/').unwrap();
        let parent = out.pointer_mut(parent).unwrap().as_object_mut().unwrap();
        assert!(parent.remove(key).is_some());
    }
    for (pointer, value) in case["set"].as_object().into_iter().flatten() {
        if let Some(slot) = out.pointer_mut(pointer) {
            *slot = value.clone();
        } else {
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            out.pointer_mut(parent).unwrap()[key] = value.clone();
        }
    }
    out
}

fn typed<T: Record>(document: &Value) -> T {
    parse(document.to_string().as_bytes()).unwrap()
}

/// Parses as the named record and writes it back.
fn read(kind: &str, bytes: &[u8]) -> Result<Value, Rejection> {
    fn go<T: Record + Serialize>(bytes: &[u8]) -> Result<Value, Rejection> {
        parse::<T>(bytes).map(|r| serde_json::to_value(r).unwrap())
    }
    match kind {
        "envelope" => go::<Envelope>(bytes),
        "snapshot" => go::<Snapshot>(bytes),
        "job_list" => go::<JobList>(bytes),
        "job_result" => go::<JobResult>(bytes),
        "operation_request" => go::<OperationRequest>(bytes),
        "control_request" => go::<ControlRequest>(bytes),
        "capabilities" => go::<Capabilities>(bytes),
        "error_body" => go::<ErrorBody>(bytes),
        other => panic!("unknown record {other}"),
    }
}

fn assert_refused<T: std::fmt::Debug>(result: Result<T, Rejection>, case: &Value) {
    let name = &case["name"];
    let refused = result.expect_err(&format!("{name} was accepted"));
    assert_eq!(
        refused.code.as_str(),
        text(case, "code"),
        "{name}: {refused}"
    );
}

/// Routes, admits and checks job ownership, as a provider must.
fn access(case: &Value) -> Result<(), Rejection> {
    let session = case["session"].as_object().map(|s| Session {
        project_id: s["project_id"].as_str().unwrap(),
        idle: Duration::from_secs(s["idle_seconds"].as_u64().unwrap()),
    });
    let provider = Access {
        hosts: &["127.0.0.1:8080"],
        origin: "http://127.0.0.1:8080",
        execution: case["execution"].as_bool().unwrap(),
    };
    let route = Route::find(text(case, "method"), text(case, "path"))?;
    provider.admit(
        route,
        case["host"].as_str(),
        case["origin"].as_str(),
        session,
    )?;
    match case["job_project"].as_str() {
        Some(project) => session.unwrap().owns(project),
        None => Ok(()),
    }
}

fn cursor(case: &Value) -> Result<Decimal, Rejection> {
    let number = |name| Decimal(text(case, name).parse().unwrap());
    resume_after(
        case["last_event_id"].as_str(),
        number("oldest"),
        number("latest"),
    )
}

fn control(valid: &Value, case: &Value) -> Result<ControlOutcome, Rejection> {
    let snapshot: Snapshot = typed(record(valid, text(case, "snapshot")).1);
    let body: ControlRequest = typed(&patched(record(valid, text(case, "body")).1, case));
    let control = serde_json::from_value(case["control"].clone()).unwrap();
    snapshot.decide(control, &body)
}

#[test]
fn valid_records_are_read_and_written_unchanged() {
    let valid = load(FILES[2]);
    for case in items(&valid, "records") {
        let document = &case["document"];
        let again = read(text(case, "record"), document.to_string().as_bytes());
        assert_eq!(again.as_ref(), Ok(document), "{}", case["name"]);
    }
}

#[test]
fn invalid_records_are_refused_with_their_code() {
    let (valid, invalid) = (load(FILES[2]), load(FILES[1]));
    for case in items(&invalid, "records") {
        let (kind, document) = record(&valid, text(case, "from"));
        let changed = patched(document, case);
        assert_ne!(&changed, document, "{}", case["name"]);
        assert_refused(read(kind, changed.to_string().as_bytes()), case);
    }
    for case in items(&invalid, "raw") {
        assert_refused(
            read(text(case, "record"), text(case, "text").as_bytes()),
            case,
        );
    }
}

#[test]
fn a_request_body_over_the_limit_is_refused_before_parsing() {
    let valid = load(FILES[2]);
    let mut body = record(&valid, "request").1.to_string().into_bytes();
    body.resize(MAX_REQUEST_BYTES, b' ');
    assert!(parse_body::<OperationRequest>(&body).is_ok());
    body.push(b' ');
    let refused = parse_body::<OperationRequest>(&body).unwrap_err();
    assert_eq!(refused.code, ErrorCode::TooLarge);
}

#[test]
fn journals_accept_only_valid_successors() {
    let (valid, invalid) = (load(FILES[2]), load(FILES[1]));
    for sequence in items(&valid, "sequences") {
        let names = sequence.as_array().unwrap();
        let events: Vec<Envelope> = names
            .iter()
            .map(|name| typed(record(&valid, name.as_str().unwrap()).1))
            .collect();
        for pair in events.windows(2) {
            assert_eq!(pair[0].check_next(&pair[1]), Ok(()));
        }
    }
    for case in items(&invalid, "events") {
        let previous: Envelope = typed(record(&valid, text(case, "previous")).1);
        let next: Envelope = typed(&patched(record(&valid, text(case, "next")).1, case));
        assert_refused(previous.check_next(&next), case);
    }
}

#[test]
fn access_cursors_and_controls_follow_the_fixtures() {
    let (valid, invalid) = (load(FILES[2]), load(FILES[1]));
    for case in items(&valid, "access") {
        assert_eq!(access(case), Ok(()), "{}", case["name"]);
    }
    for case in items(&invalid, "access") {
        assert_refused(access(case), case);
    }
    for case in items(&valid, "cursors") {
        assert!(cursor(case).is_ok(), "{}", case["name"]);
    }
    for case in items(&invalid, "cursors") {
        assert_refused(cursor(case), case);
    }
    for case in items(&valid, "controls") {
        let want = match text(case, "outcome") {
            "accepted" => ControlOutcome::Accepted,
            "already-ended" => ControlOutcome::AlreadyEnded,
            other => panic!("unknown outcome {other}"),
        };
        assert_eq!(control(&valid, case), Ok(want), "{}", case["name"]);
    }
    for case in items(&invalid, "controls") {
        assert_refused(control(&valid, case), case);
    }
}

#[test]
fn an_idempotency_key_replays_only_the_same_request() {
    let (valid, invalid) = (load(FILES[2]), load(FILES[1]));
    let document = record(&valid, "request").1;
    let request: OperationRequest = typed(document);
    let digest = text(&valid["request_digest"], "sha256");
    assert_eq!(request.digest().unwrap(), digest);
    assert_eq!(request.check_replay(digest), Ok(()));
    for case in items(&invalid, "idempotency") {
        let other: OperationRequest = typed(&patched(document, case));
        assert_refused(other.check_replay(digest), case);
    }
}

#[test]
fn consumers_detect_duplicates_gaps_and_resyncs() {
    let valid = load(FILES[2]);
    let event: Envelope = typed(record(&valid, "event-heartbeat").1);
    assert_eq!(Delivery::of(Decimal(8), &event), Delivery::Duplicate);
    assert_eq!(Delivery::of(Decimal(7), &event), Delivery::Apply);
    assert_eq!(Delivery::of(Decimal(6), &event), Delivery::Resync);
    let resync: Envelope = typed(record(&valid, "event-resync").1);
    assert_eq!(Delivery::of(Decimal(89), &resync), Delivery::Resync);

    let frame = event.sse_frame().unwrap();
    assert!(frame.ends_with("\n\n"));
    let lines: Vec<&str> = frame.trim_end().lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[..2], ["id: 8", "event: heartbeat"]);
    let data = lines[2].strip_prefix("data: ").unwrap();
    assert_eq!(parse::<Envelope>(data.as_bytes()), Ok(event));
}

/// The published contract states the same enumerations, transitions, routes and limits as the code.
#[test]
fn the_contract_document_matches_the_types() {
    let contract = load(FILES[0]);
    let defs = &contract["$defs"];
    macro_rules! same_names {
        ($($def:literal: $ty:ty),+ $(,)?) => {$(
            let names: Vec<&str> = <$ty>::ALL.iter().map(|v| v.as_str()).collect();
            assert_eq!(defs[$def]["enum"], json!(names), $def);
        )+};
    }
    same_names!(
        "kind": JobKind,
        "state": State,
        "stage": Stage,
        "event_type": EventType,
        "metric_kind": MetricKind,
        "metric_status": MetricStatus,
        "control": Control,
        "error_code": ErrorCode,
    );

    for kind in JobKind::ALL {
        let campaign = *kind == JobKind::Campaign;
        let table = if campaign { "campaign" } else { "other" };
        for state in State::ALL {
            let next: Vec<&str> = state.successors(*kind).iter().map(|s| s.as_str()).collect();
            let stated = &contract["transitions"][table][state.as_str()];
            assert_eq!(stated, &json!(next), "{kind:?} {state:?}");
            assert!(!state.is_terminal() || next.is_empty());
        }
    }
    for code in ErrorCode::ALL {
        assert_eq!(contract["errors"][code.as_str()], code.status());
        let listed = items(&contract, "retryable_errors").contains(&json!(code.as_str()));
        assert_eq!(listed, code.retryable());
    }

    let id = "0b6f2a54-6c1f-4f7e-9a3d-2f1c5d8e7a10";
    let routes = items(&contract, "routes");
    assert_eq!(routes.len(), 9);
    for route in routes {
        let path = text(route, "path").replace("{id}", id);
        assert!(Route::find(text(route, "method"), &path).is_ok(), "{path}");
    }

    let limits = serde_json::to_value(Limits::default()).unwrap();
    for (name, value) in limits.as_object().unwrap() {
        let stated = &defs["limits"]["properties"][name]["maximum"];
        assert_eq!(stated, value, "{name}");
    }
    assert_eq!(defs["id"]["maxLength"], MAX_ID_BYTES);
    assert_eq!(defs["text"]["maxLength"], MAX_MESSAGE_BYTES);
    let evidence = &defs["envelope"]["properties"]["evidence"];
    assert_eq!(evidence["maxItems"], MAX_EVIDENCE);
    assert_eq!(
        contract["timing"],
        json!({
            "updates_per_second": MAX_UPDATES_PER_SECOND,
            "heartbeat_seconds": HEARTBEAT.as_secs(),
            "stale_after_seconds": STALE_AFTER.as_secs(),
            "session_idle_seconds": SESSION_IDLE.as_secs(),
            "retry_seconds": RETRY_SECONDS,
        })
    );
}

/// Any byte change to the contract or its fixtures needs a new version, not a new digest here.
#[test]
fn the_frozen_manifest_digest_holds() {
    let lines: String = FILES
        .iter()
        .map(|path| {
            let content = bytes(path);
            format!("{path}\0{}\0{}\n", content.len(), sha256(&content))
        })
        .collect();
    assert_eq!(sha256(lines.as_bytes()), MANIFEST_SHA256);
}
