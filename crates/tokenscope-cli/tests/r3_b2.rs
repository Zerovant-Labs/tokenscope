//! R3 B2: `tokenscope runtime` over the frozen EXEC-1 fixtures of Framework F01.

use std::{path::PathBuf, process::Command};

use serde_json::{Value, json};
use tempfile::TempDir;

const VALID: &str = include_str!("fixtures/r3/exec-1-valid.json");
const INVALID: &str = include_str!("fixtures/r3/exec-1-invalid.json");

fn record(name: &str) -> Value {
    let valid: Value = serde_json::from_str(VALID).unwrap();
    valid["records"][name].clone()
}

struct Ran {
    code: i32,
    out: String,
    err: String,
}

struct Files(TempDir);

impl Files {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn text(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.path().join(name);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn json(&self, name: &str, value: &Value) -> PathBuf {
        self.text(name, &value.to_string())
    }

    fn record(&self, name: &str) -> PathBuf {
        self.json(name, &record(name))
    }
}

fn runtime(args: &[&str], files: &[&PathBuf]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("runtime")
        .args(args)
        .args(files)
        .output()
        .unwrap();
    Ran {
        code: output.status.code().unwrap(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

fn compared(left: &PathBuf, right: &PathBuf) -> (i32, Value) {
    let ran = runtime(&["compare", "--format", "json"], &[left, right]);
    assert_eq!(ran.err, "");
    (ran.code, serde_json::from_str(&ran.out).unwrap())
}

fn relation<'a>(view: &'a Value, name: &str) -> Option<&'a str> {
    view["fields"]
        .as_array()?
        .iter()
        .find(|f| f["field"] == name)?["relation"]
        .as_str()
}

#[test]
fn reads_the_three_shown_kinds_and_refuses_the_rest_as_unsupported() {
    let files = Files::new();
    let valid: Value = serde_json::from_str(VALID).unwrap();
    for (name, envelope) in valid["records"].as_object().unwrap() {
        let ran = runtime(&["show"], &[&files.json(name, envelope)]);
        let kind = envelope["body"]["kind"].as_str().unwrap();
        if ["handshake", "observation", "failure"].contains(&kind) {
            assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{name}");
            assert!(ran.out.contains("record"), "{name}");
        } else {
            assert_eq!((ran.code, ran.out.as_str()), (4, ""), "{name}: {}", ran.err);
        }
    }
}

/// Sets or removes one JSON pointer of a record.
fn edit(value: &mut Value, pointer: &str, new: Option<&Value>) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    match value.pointer_mut(parent).unwrap() {
        Value::Object(map) => match new {
            Some(new) => drop(map.insert(key.to_owned(), new.clone())),
            None => drop(map.remove(key)),
        },
        Value::Array(items) => match new {
            Some(new) => items[key.parse::<usize>().unwrap()] = new.clone(),
            None => drop(items.remove(key.parse().unwrap())),
        },
        other => panic!("{pointer} is inside {other}"),
    }
}

#[test]
fn refuses_every_invalid_record_of_the_contract_and_prints_nothing() {
    let files = Files::new();
    let invalid: Value = serde_json::from_str(INVALID).unwrap();
    for case in invalid["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut envelope = record(case["base"].as_str().unwrap());
        for (pointer, new) in case["set"].as_object().into_iter().flatten() {
            edit(&mut envelope, pointer, Some(new));
        }
        for pointer in case["remove"].as_array().into_iter().flatten() {
            edit(&mut envelope, pointer.as_str().unwrap(), None);
        }
        let read = ["handshake", "observation", "failure"]
            .iter()
            .any(|kind| case["base"].as_str().unwrap().starts_with(kind));
        let ran = runtime(&["show"], &[&files.json(name, &envelope)]);
        assert_eq!(ran.out, "", "{name}");
        assert!(!ran.err.contains('\u{1b}'), "{name}");
        if case["error"] == "unsupported_schema" {
            assert_eq!(ran.code, 4, "{name}: {}", ran.err);
        } else if read {
            assert_eq!(ran.code, 2, "{name}: {}", ran.err);
        } else {
            assert!([2, 4].contains(&ran.code), "{name}: {}", ran.err);
        }
    }
    for case in invalid["raw"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let path = files.text(name, case["text"].as_str().unwrap());
        let ran = runtime(&["show"], &[&path]);
        assert_eq!(ran.out, "", "{name}");
        // The nested duplicate is in a limits record, which is refused as unsupported first.
        assert!([2, 4].contains(&ran.code), "{name}: {}", ran.err);
    }
    let failure = record("failure_setup").to_string();
    let twice = failure.replacen("\"code\":", "\"code\":\"x\",\"code\":", 1);
    assert_ne!(twice, failure);
    assert_eq!(runtime(&["show"], &[&files.text("twice", &twice)]).code, 2);
    let big = files.text("big", &" ".repeat((1 << 20) + 1));
    assert_eq!(runtime(&["show"], &[&big]).code, 2);
    // One bad file prints nothing of the good ones.
    let ran = runtime(&["show"], &[&files.record("failure_setup"), &big]);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""));
}

#[test]
fn shows_flags_stage_fee_nonce_and_balance_deltas() {
    let files = Files::new();
    let ran = runtime(
        &["show"],
        &[
            &files.record("handshake_local"),
            &files.record("observation_nonce_failed"),
            &files.record("observation_executed"),
        ],
    );
    assert_eq!(ran.code, 0, "{}", ran.err);
    for expected in [
        "mollusk-svm 0.16.2",
        "transaction_legacy     supported",
        "durable_nonce          unavailable: No transaction lifetime.",
        "stage      execution",
        "validation succeeded",
        "fee        5000 lamports",
        " advanced (",
        "validation unavailable",
        "fee        unavailable",
        "nonce      absent",
        " -890880",
        "limitation cpi_privileges: Observed for top-level instructions only.",
    ] {
        assert!(ran.out.contains(expected), "{expected}\n{}", ran.out);
    }
    let json = runtime(
        &["show", "--format", "json"],
        &[&files.record("failure_setup")],
    );
    let view: Value = serde_json::from_str(&json.out).unwrap();
    assert_eq!(view["records"][0]["record"], record("failure_setup"));
}

#[test]
fn compares_a_transfer_a_rollback_and_an_incomparable_runtime() {
    let files = Files::new();
    let executed = files.record("observation_executed");

    // The same transfer under another runtime: compute is not expected to match there.
    let mut other = record("observation_executed");
    let runtime_digest = json!("0".repeat(64));
    edit(&mut other, "/runtime_sha256", Some(&runtime_digest));
    edit(
        &mut other,
        "/body/record/runtime_sha256",
        Some(&runtime_digest),
    );
    let (code, view) = compared(&executed, &files.json("other", &other));
    assert_eq!((code, &view["comparable"]), (0, &json!(true)));
    assert_eq!(view["counts"]["different"], 0);
    assert_eq!(relation(&view, "compute"), None);
    assert_eq!(relation(&view, "program"), Some("same"));
    // Not observed on either side is never counted as the same.
    assert_eq!(relation(&view, "validation"), Some("missing"));
    assert_eq!(relation(&view, "fee"), Some("missing"));
    assert_eq!(view["fee_delta_lamports"], Value::Null);

    let (code, view) = compared(&executed, &files.record("observation_failed"));
    assert_eq!(code, 0, "{view}");
    for name in ["outcome", "stage", "program"] {
        assert_eq!(relation(&view, name), Some("different"), "{name}");
    }

    let nonce = files.record("observation_nonce_failed");
    let mut dearer = record("observation_nonce_failed");
    edit(
        &mut dearer,
        "/body/record/fee_lamports/value",
        Some(&json!("4000")),
    );
    let (code, view) = compared(&nonce, &files.json("dearer", &dearer));
    assert_eq!((code, &view["fee_delta_lamports"]), (0, &json!("-1000")));
    assert_eq!(relation(&view, "nonce"), Some("same"));

    for (right, reason) in [
        (
            "failure_unsupported",
            "right has no observation: unsupported (unsupported_capability)",
        ),
        ("observation_rejected", "different cases"),
    ] {
        let (code, view) = compared(&executed, &files.record(right));
        assert_eq!((code, view["reason"].as_str()), (5, Some(reason)));
        assert_eq!(view["counts"], Value::Null);
    }
    let mut input = record("observation_executed");
    edit(
        &mut input,
        "/input_sha256",
        Some(&json!({ "state": "unknown" })),
    );
    assert_eq!(compared(&executed, &files.json("input", &input)).0, 5);

    let text = runtime(
        &["compare"],
        &[&executed, &files.record("observation_failed")],
    );
    assert!(text.out.contains("comparable: yes"), "{}", text.out);
    assert!(text.out.contains("different: program"), "{}", text.out);
}

#[test]
fn refuses_a_handshake_in_compare_and_a_view_without_a_terminal() {
    let files = Files::new();
    let handshake = files.record("handshake_local");
    let ran = runtime(&["compare"], &[&handshake, &handshake]);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""));
    let ran = runtime(&["ui"], &[&handshake]);
    assert_eq!((ran.code, ran.out.as_str()), (2, ""));
    assert!(ran.err.contains("needs a terminal"), "{}", ran.err);
}
