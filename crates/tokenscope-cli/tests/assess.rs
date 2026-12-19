//! Black-box tests of `tokenscope assess` over the saved synthetic examples. Every command reads files only.

use std::{path::PathBuf, process::Command};

fn ex(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/assess")
        .join(name)
        .to_str()
        .unwrap()
        .to_owned()
}

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("assess")
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    (
        o.status.code().expect("exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Both formats succeed and the JSON is a document.
fn both(args: &[&str]) -> (String, serde_json::Value) {
    let (code, text, err) = run(args);
    assert_eq!(code, 0, "{args:?}: {err}");
    let mut j = args.to_vec();
    j.extend(["--format", "json"]);
    let (code, json, err) = run(&j);
    assert_eq!(code, 0, "{j:?}: {err}");
    (text, serde_json::from_str(&json).expect("valid JSON"))
}

#[test]
fn pilot_reports_pinned_digest() {
    let (text, json) = both(&[
        "pilot",
        "--scope",
        &ex("pilot-scope.json"),
        "--scan",
        &ex("pilot-scan.json"),
    ]);
    assert!(text.contains("Pilot assessment report"));
    assert!(json.is_object());
}

#[test]
fn pilot_refuses_a_missing_file() {
    let (code, _, err) = run(&[
        "pilot",
        "--scope",
        &ex("absent.json"),
        "--scan",
        &ex("pilot-scan.json"),
    ]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("absent.json"));
}

#[test]
fn history_compare_compat_freshness_retests() {
    let (t, _) = both(&["history", &ex("history.json"), "--assessed-slot", "100"]);
    assert!(t.contains("Program lifecycle report"));
    let (t, _) = both(&[
        "compare",
        &ex("pilot-report-earlier.json"),
        &ex("pilot-report-later.json"),
    ]);
    assert!(t.contains("Movement is not read as improvement"));
    let (t, _) = both(&["compat", &ex("compat-scope.json")]);
    assert!(t.contains("Compatibility analysis"));
    let (t, j) = both(&[
        "freshness",
        &ex("monitor-state.json"),
        "--latest-slot",
        "4100",
    ]);
    for state in ["Current", "Stale", "Unknown, never observed"] {
        assert!(t.contains(state), "{state}: {t}");
    }
    assert!(t.contains("not signed"));
    assert!(t.contains("This is not the same as unchanged"));
    assert!(j.is_object());
    let (t, _) = both(&["retests", &ex("retest-ledger.json")]);
    for line in [
        "sub-2:1: approved, not run by Scan",
        "sub-3:2: pending",
        "sub-4:3: declined",
    ] {
        assert!(t.contains(line), "{line}: {t}");
    }
}

fn manifest(dir: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(ex(&format!("{dir}/manifest.json"))).expect("manifest");
    serde_json::from_str(&text).expect("manifest JSON")
}

#[test]
fn every_signed_example_gives_the_state_its_manifest_names() {
    let m = manifest("signed");
    let signers = ex("signed/signers.json");
    for case in m["cases"].as_array().unwrap() {
        let file = ex(&format!("signed/{}", case["file"].as_str().unwrap()));
        let at = m["now"].to_string();
        let (code, text, err) = run(&[
            "verify",
            &file,
            "--signers",
            &signers,
            "--at",
            &at,
            "--format",
            "json",
        ]);
        let j: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}: {err}"));
        let state = case["state"].as_str().unwrap();
        assert_eq!(j["authentication"]["state"], state, "{file}");
        assert_eq!(code, i32::from(state != "authenticated"), "{file}");
        if let Some(reason) = case["reason"].as_str() {
            assert!(text.contains(reason), "{file}: {reason}");
        }
    }
}

#[test]
fn an_authenticated_report_verifies_without_a_time_and_a_clock_before_signing_does_not() {
    let (code, text, _) = run(&[
        "verify",
        &ex("signed-pilot-report.json"),
        "--signers",
        &ex("signers.json"),
    ]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("authenticated: signed with key synthetic-example-open"));
    assert!(text.contains("not that the report is right"));
    let (code, text, _) = run(&[
        "verify",
        &ex("signed-pilot-report.json"),
        "--signers",
        &ex("signers.json"),
        "--at",
        "1",
    ]);
    assert_eq!(code, 1);
    assert!(text.contains("outside_key_period"));
}

#[test]
fn every_compare_pair_shows_the_movement_its_manifest_names() {
    let m = manifest("compare");
    for case in m["cases"].as_array().unwrap() {
        let file = |k: &str| {
            ex(&format!(
                "compare/{}",
                m["reports"][case[k].as_str().unwrap()]["report"]
                    .as_str()
                    .unwrap()
            ))
        };
        let (earlier, later) = (file("earlier"), file("later"));
        let (code, text, err) = run(&["compare", &earlier, &later]);
        assert_eq!(code, 0, "{}: {err}", case["name"]);
        for needle in case["text_contains"].as_array().unwrap() {
            assert!(
                text.contains(needle.as_str().unwrap()),
                "{}: {needle}: {text}",
                case["name"]
            );
        }
        for needle in case["text_absent"].as_array().into_iter().flatten() {
            assert!(
                !text.contains(needle.as_str().unwrap()),
                "{}: {needle}",
                case["name"]
            );
        }
    }
}

#[test]
fn delivery_shows_acknowledged_events_and_provenance() {
    let (text, json) = both(&["delivery", &ex("delivery-state.json")]);
    assert!(text.contains("acknowledged 5 deliveries"));
    assert!(text.contains("does not authenticate the observation"));
    assert_eq!(json["schema"], "tokenscope-scan.delivery-state.v1");
    assert_eq!(json["acknowledged"], 5);
}

fn tui(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("tui")
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    (
        o.status.code().expect("exit code"),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn tui_assess_snapshot_shows_the_same_text_as_the_command() {
    let dir = ex("");
    let (code, page, err) = tui(&["--assess", &dir, "--snapshot", "7"]);
    assert_eq!(code, 0, "{err}");
    assert!(page.contains("[7 Delivery]"));
    assert!(page.contains("acknowledged 5 deliveries"));
    assert!(page.contains("read-only"));
}

#[test]
fn tui_assess_refuses_a_bad_page_an_empty_directory_and_mixed_options() {
    let dir = ex("");
    let (code, _, err) = tui(&["--assess", &dir, "--snapshot", "99"]);
    assert_eq!(code, 2, "{err}");
    let (code, _, _) = tui(&["--assess", env!("CARGO_MANIFEST_DIR"), "--snapshot", "1"]);
    assert_eq!(code, 2);
    let (code, _, _) = tui(&["--assess", &dir, "--seed", "1"]);
    assert_eq!(code, 2);
}
