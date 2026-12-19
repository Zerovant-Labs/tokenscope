//! Black-box tests of `tokenscope capabilities`: the Framework's views, with unknown never shown as good.

use std::{fs, path::PathBuf, process::Command};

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
        .arg("capabilities")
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

fn json(args: &[&str]) -> serde_json::Value {
    let mut a = args.to_vec();
    a.extend(["--format", "json"]);
    let (code, out, err) = run(&a);
    assert!(code == 0 || code == 1, "{a:?}: {err}");
    serde_json::from_str(&out).expect("valid JSON")
}

#[test]
fn graph_shows_depth_privilege_and_what_is_not_established() {
    let (code, text, err) = run(&["graph", &ex("invocation-graph.json")]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("signers [payer], writable [vault]"));
    assert!(text.contains("privilege not observed"));
    assert!(text.contains("caller not established"));
    let j = json(&["graph", &ex("invocation-graph.json")]);
    assert_eq!(j["schema"], "tokenscope.invocation-graph");
    assert_eq!(j["fully_resolved"], false);
    assert_eq!(j["privilege_fully_observed"], false);
}

#[test]
fn graph_refuses_a_wrong_schema_and_a_missing_file() {
    let dir = std::env::temp_dir().join(format!("ts-cap-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.json");
    fs::write(
        &bad,
        r#"{"schema":"tokenscope.economic-checks","schema_version":1}"#,
    )
    .unwrap();
    let (code, _, err) = run(&["graph", bad.to_str().unwrap()]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("tokenscope.invocation-graph"));
    let (code, _, _) = run(&["graph", dir.join("absent.json").to_str().unwrap()]);
    assert_eq!(code, 2);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn economic_checks_are_held_violated_or_unavailable_and_exit_follows() {
    let held = run(&[
        "economic",
        "--model",
        "reserve-ledger",
        "--assets",
        "100",
        "--liabilities",
        "90",
    ]);
    assert_eq!(held.0, 0, "{}", held.2);
    assert!(held.1.contains("held"));
    let violated = run(&[
        "economic",
        "--model",
        "reserve-ledger",
        "--assets",
        "90",
        "--liabilities",
        "100",
    ]);
    assert_eq!(violated.0, 1);
    assert!(violated.1.contains("ECON-ACCT violated"));
    let none = json(&["economic", "--model", "share-vault"]);
    assert_eq!(none["overall"], "unavailable");
    assert_eq!(none["assurance"], "synthetic_control_only");
}

#[test]
fn economic_refuses_inconsistent_flags() {
    let (code, _, _) = run(&["economic", "--model", "reserve-ledger", "--assets", "5"]);
    assert_eq!(code, 2);
    let (code, _, err) = run(&["economic", "--model", "share-vault", "--fee-bps", "10"]);
    assert_eq!(code, 2, "{err}");
}

#[test]
fn runtimes_state_no_parity_when_the_runtimes_differ() {
    let (code, text, err) = run(&["runtimes", &ex("runtime-comparison.json")]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("incomparable (version, lock), outcomes not compared"));
    let j = json(&["runtimes", &ex("runtime-comparison.json")]);
    assert_eq!(j["comparison"]["result"], "incomparable");
    assert!(j["comparison"].get("outcomes_equal").is_none());
    let same = json(&["runtimes", &ex("runtime-same.json")]);
    assert_eq!(same["comparison"]["outcomes_equal"], false);
}

#[test]
fn graph_reads_a_real_sbf_run_step_and_says_privilege_was_not_observed() {
    let (code, text, err) = run(&["graph", &ex("sbf-run-share-ledger.json"), "--step", "1"]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("target [succeeded]"));
    assert!(text.contains("privilege not observed"));
    let (code, _, err) = run(&["graph", &ex("sbf-run-share-ledger.json"), "--step", "99"]);
    assert_eq!(code, 2);
    assert!(err.contains("there are 2"), "{err}");
}

#[test]
fn the_real_mollusk_comparison_is_incomparable_and_keeps_both_outcomes() {
    for (file, reported) in [
        ("runtime-comparison-corrected.json", "reported=5"),
        ("runtime-comparison-faulty.json", "reported=6"),
    ] {
        let (code, text, err) = run(&["runtimes", &ex(file)]);
        assert_eq!(code, 0, "{err}");
        assert!(
            text.contains("incomparable (version, lock), outcomes not compared"),
            "{text}"
        );
        assert_eq!(
            text.matches(reported).count(),
            2,
            "both recorded outcomes are shown: {text}"
        );
        let j = json(&["runtimes", &ex(file)]);
        assert!(j["comparison"].get("outcomes_equal").is_none());
    }
}
