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

fn campaign(target: &str, dir: &std::path::Path) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(["run", "--target", target, "--count", "0", "--out"])
        .arg(dir)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    assert!(
        matches!(o.status.code(), Some(0 | 1)),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let id = fs::read_dir(dir).unwrap().next().unwrap().unwrap().path();
    id.join("campaign.json").to_str().unwrap().to_owned()
}

#[test]
fn differential_comparison_of_two_real_campaigns_is_reproducible_and_executes_nothing() {
    let dir = std::env::temp_dir().join(format!("ts-diff-{}", std::process::id()));
    let (l, r) = (
        campaign("demo-escrow-vulnerable", &dir.join("l")),
        campaign("demo-escrow-corrected", &dir.join("r")),
    );
    let (code, text, err) = run(&["differential", &l, &r]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("8 of 14 cases differ"), "{text}");
    assert!(text.contains("fee-2pct-deposit outcome_differs: invariant_violation / pass"));
    let a = json(&["differential", &l, &r]);
    let b = json(&["differential", &l, &r]);
    assert_eq!(a, b, "byte-reproducible");
    assert_eq!(a["schema"], "tokenscope.differential-comparison");
    let same = run(&["differential", &l, &l]).1;
    assert!(same.contains("0 of 14 cases differ"));
    let cov = json(&["coverage", &l]);
    assert_eq!(cov["schema"], "tokenscope.campaign-coverage");
    assert_eq!(
        cov["status"], "unavailable",
        "coverage was not recorded by this campaign"
    );
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_chain_carries_the_depositor_balance_between_targets_and_refuses_bad_steps() {
    let o = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
            .arg("chain")
            .args(args)
            .env_remove("RUST_LOG")
            .output()
            .unwrap();
        (
            o.status.code().unwrap(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let steps = [
        "--step",
        "demo-escrow-vulnerable:control-no-fee",
        "--step",
        "demo-escrow-corrected:fee-2pct-deposit",
    ];
    let (code, text, err) = o(&steps);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("2 links over 2 targets"));
    assert!(text.contains("from link 0 balance"));
    let mut j = steps.to_vec();
    j.extend(["--format", "json"]);
    let (_, a, _) = o(&j);
    let (_, b, _) = o(&j);
    assert_eq!(a, b, "deterministic");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&a).unwrap()["schema"],
        "tokenscope.stateful-chain"
    );
    let (code, _, err) = o(&["--step", "demo-escrow-vulnerable:no-such-scenario"]);
    assert_eq!(code, 2, "{err}");
    let (code, _, _) = o(&["--step", "nocolon"]);
    assert_eq!(code, 2);
    let dir = std::env::temp_dir().join(format!("ts-chain-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("chain.json");
    let mut w = steps.to_vec();
    w.extend(["--out", file.to_str().unwrap()]);
    assert_eq!(o(&w).0, 0);
    assert_eq!(o(&w).0, 2, "an existing file is not overwritten");
    let (code, text, err) = run(&["chain", file.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("2 links over 2 targets"));
    fs::remove_dir_all(dir).ok();
}

#[test]
fn an_edited_chain_document_is_refused() {
    let dir = std::env::temp_dir().join(format!("ts-chain-edit-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("chain.json");
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args([
            "chain",
            "--step",
            "demo-escrow-vulnerable:control-no-fee",
            "--format",
            "json",
            "--out",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    let text = fs::read_to_string(&file).unwrap();
    let edited = text.replacen("\"pass\"", "\"invariant_violation\"", 1);
    assert_ne!(text, edited);
    fs::write(&file, edited).unwrap();
    let (code, _, err) = run(&["chain", file.to_str().unwrap()]);
    assert_eq!(code, 2);
    assert!(err.contains("does not match its content"), "{err}");
    fs::remove_dir_all(dir).ok();
}

fn run_cmd(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("run")
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

fn campaign_text(dir: &std::path::Path) -> (String, String) {
    let id = fs::read_dir(dir).unwrap().next().unwrap().unwrap().path();
    (
        id.file_name().unwrap().to_string_lossy().into_owned(),
        fs::read_to_string(id.join("campaign.json")).unwrap(),
    )
}

#[test]
fn isolated_workers_give_the_same_campaign_resume_from_the_journal_and_refuse_bad_flags() {
    let dir = std::env::temp_dir().join(format!("ts-workers-cli-{}", std::process::id()));
    let base = ["--target", "demo-escrow-vulnerable", "--count", "0"];
    let (a, _, e) = run_cmd(&[&base[..], &["--out", dir.join("a").to_str().unwrap()]].concat());
    assert!(a == 0 || a == 1, "{e}");
    let journal = dir.join("j");
    let w = |out: &str| {
        run_cmd(
            &[
                &base[..],
                &[
                    "--workers",
                    "3",
                    "--journal",
                    journal.to_str().unwrap(),
                    "--out",
                    dir.join(out).to_str().unwrap(),
                ],
            ]
            .concat(),
        )
    };
    let (code, text, e) = w("b");
    assert_eq!(code, a, "{e}");
    assert!(
        text.contains("Isolated run: 14 of 14 scenarios completed"),
        "{text}"
    );
    assert_eq!(
        campaign_text(&dir.join("a")),
        campaign_text(&dir.join("b")),
        "the same campaign, id and bytes"
    );
    let (_, again, _) = w("c");
    assert!(
        again.contains("(resumed)"),
        "a second run reuses the journal: {again}"
    );
    for bad in [
        vec!["--workers", "0"],
        vec!["--workers", "17"],
        vec!["--workers", "2", "--attempts", "4"],
        vec!["--workers", "2", "--coverage-limit", "5"],
        vec!["--scenario-timeout", "5"],
        vec!["--journal", "x"],
        vec!["--coverage-limit", "0"],
    ] {
        let (code, _, err) = run_cmd(&[&base[..], &bad[..]].concat());
        assert_eq!(code, 2, "{bad:?}: {err}");
    }
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_coverage_limit_records_observed_locations_and_never_a_percentage() {
    let dir = std::env::temp_dir().join(format!("ts-cov-cli-{}", std::process::id()));
    let (code, _, e) = run_cmd(&[
        "--target",
        "demo-escrow-vulnerable",
        "--count",
        "0",
        "--coverage-limit",
        "100000",
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert!(code == 0 || code == 1, "{e}");
    let (id, _) = campaign_text(&dir);
    let file = dir.join(&id).join("campaign.json");
    let cov = json(&["coverage", file.to_str().unwrap()]);
    assert_eq!(cov["status"], "observed");
    assert!(
        cov["denominator"].to_string().contains("not established"),
        "{cov}"
    );
    let (code, _, _) = run_cmd(&["--target", "nope", "--coverage-limit", "5"]);
    assert_ne!(code, 0);
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_saved_worker_run_shows_each_failure_and_what_was_enforced() {
    let (code, text, err) = run(&["workers", &ex("worker-run.json")]);
    assert_eq!(code, 0, "{err}");
    assert!(
        text.contains("not_started") || text.contains("interrupted") || text.contains("completed"),
        "{text}"
    );
    let j = json(&["workers", &ex("worker-run.json")]);
    assert_eq!(j["schema"], "tokenscope.worker-run");
    // Counts that do not match the slots are refused, not shown.
    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(ex("worker-run.json")).unwrap()).unwrap();
    doc["completed"] = serde_json::json!(999);
    let dir = std::env::temp_dir().join(format!("ts-workers-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let edited = dir.join("worker-run.json");
    fs::write(&edited, doc.to_string()).unwrap();
    let (code, _, err) = run(&["workers", edited.to_str().unwrap()]);
    fs::remove_dir_all(&dir).ok();
    assert_eq!(code, 2, "{err}");
}

#[test]
fn a_session_chain_shows_whether_state_was_carried_and_refuses_an_edit() {
    let j = json(&["session", &ex("session-chain.json")]);
    assert_eq!(j["schema"], "tokenscope.session-chain");
    assert!(j["fully_carried"].is_boolean());
    let mut doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(ex("session-chain.json")).unwrap()).unwrap();
    doc["chain_id"] = serde_json::json!("sx_0000000000000000");
    let dir = std::env::temp_dir().join(format!("ts-session-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let edited = dir.join("s.json");
    fs::write(&edited, doc.to_string()).unwrap();
    let (code, _, err) = run(&["session", edited.to_str().unwrap()]);
    fs::remove_dir_all(&dir).ok();
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("does not match its content"), "{err}");
}

#[test]
fn a_worker_run_carries_requirement_evidence_and_an_escrow_session_shows_its_digests() {
    let j = json(&["workers", &ex("worker-run.json")]);
    assert!(j["property_requirements"].is_object(), "{j}");
    let slots = j["slots"].as_array().unwrap();
    assert!(
        slots.iter().any(|s| s.get("property_evidence").is_some()),
        "a slot states its evidence: {j}"
    );
    let j = json(&["session", &ex("escrow-session-chain.json")]);
    assert_eq!(j["schema"], "tokenscope.session-chain");
    let (code, text, err) = run(&["session", &ex("escrow-session-chain.json")]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("carried"), "{text}");
}

#[test]
fn worker_limit_flags_need_workers_and_refuse_zero() {
    let (code, _, err) = run_cmd(&["--workers", "2", "--worker-require", "memory"]);
    assert_eq!(code, 2, "a mandatory limit with no value is refused: {err}");
    let (code, _, err) = run_cmd(&[
        "--workers",
        "2",
        "--worker-memory-mb",
        "64",
        "--worker-require",
        "disk",
    ]);
    assert_eq!(code, 2, "{err}");
    let (code, _, err) = run_cmd(&["run", "--worker-memory-mb", "64"]);
    assert_ne!(code, 0, "{err}");
    let (code, _, err) = run_cmd(&["run", "--workers", "2", "--worker-cpu-seconds", "0"]);
    assert_ne!(code, 0, "{err}");
}

fn tokenscope(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_report_can_carry_the_read_only_analysis_and_a_view_shows_any_analysis_document() {
    let dir = std::env::temp_dir().join(format!("ts-analysis-{}", std::process::id()));
    let o = dir.to_str().unwrap();
    let (a, _, e) = run_cmd(&[
        "--target",
        "demo-escrow-vulnerable",
        "--count",
        "0",
        "--out",
        o,
    ]);
    assert!(a == 0 || a == 1, "{e}");
    let (id, _) = campaign_text(&dir);
    let (b, _, e) = run_cmd(&[
        "--target",
        "demo-escrow-corrected",
        "--count",
        "0",
        "--out",
        o,
    ]);
    assert!(b == 0 || b == 1, "{e}");
    let other = fs::read_dir(&dir)
        .unwrap()
        .map(|d| d.unwrap().file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with("cp_") && *n != id)
        .expect("two campaigns");

    // Plain `report` is unchanged: the analysis is opt-in.
    let (code, plain, err) = tokenscope(&["report", &id, "--format", "text", "--out", o]);
    assert_eq!(code, 0, "{err}");
    assert!(!plain.contains("Analysis (read-only"));

    let (code, text, err) = tokenscope(&[
        "report",
        &id,
        "--format",
        "text",
        "--out",
        o,
        "--analysis",
        "--against",
        &other,
        "--attach",
        &ex("stateful-chain.json"),
        "--attach",
        &ex("worker-run.json"),
        "--attach",
        &ex("runtime-comparison.json"),
        "--history",
        &ex("history.json"),
    ]);
    assert_eq!(code, 0, "{err}");
    for needle in [
        "Analysis (read-only",
        "Observed coverage",
        "Differential comparison",
        "Attached stateful-chain.json",
        "Attached worker-run.json",
        "Attached runtime-comparison.json",
        "Program upgrade history",
        "Worker records",
    ] {
        assert!(text.contains(needle), "missing `{needle}` in:\n{text}");
    }
    let (code, json, err) = tokenscope(&[
        "report",
        &id,
        "--format",
        "json",
        "--out",
        o,
        "--analysis",
        "--against",
        &other,
    ]);
    assert_eq!(code, 0, "{err}");
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(v["report"].is_object() && v["analysis"]["coverage"].is_object());
    assert!(v["analysis"]["differential"].is_object());

    // Refusals: the flags need --analysis; sarif cannot carry it; an unknown schema is not shown.
    assert_ne!(
        tokenscope(&["report", &id, "--out", o, "--against", &other]).0,
        0
    );
    assert_eq!(
        tokenscope(&["report", &id, "--out", o, "--format", "sarif", "--analysis"]).0,
        2
    );
    let (code, _, err) = tokenscope(&["view", &ex("signers.json"), "--kind", "analysis"]);
    assert_eq!(code, 2, "{err}");

    // `view --kind analysis` chooses the reader from the document's own schema.
    for (file, needle) in [
        ("invocation-graph.json", "Invocations:"),
        ("session-chain.json", "Session chain"),
        ("worker-run.json", "scenarios"),
    ] {
        let (code, text, err) = tokenscope(&["view", &ex(file), "--kind", "analysis"]);
        assert_eq!(code, 0, "{file}: {err}");
        assert!(text.contains(needle), "{file}: {text}");
    }
    fs::remove_dir_all(dir).ok();
}

/// A reviewed declaration sample from the bootstrapped Framework fixtures, if any are present.
fn declaration_sample() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/components/framework");
    fs::read_dir(root).ok()?.flatten().find_map(|e| {
        let p = e
            .path()
            .join("fixtures/declaration-identity/declaration-v1.json");
        p.is_file().then_some(p)
    })
}

#[test]
fn a_declared_run_gives_the_same_campaign_with_isolated_workers() {
    let Some(sample) = declaration_sample() else {
        eprintln!(
            "skipped: bootstrap the pinned Framework samples (scripts/bootstrap-components.py)"
        );
        return;
    };
    let dir = std::env::temp_dir().join(format!("ts-declared-workers-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // The sample's lock digest is synthetic; the build states the one it prepared, and the declaration is made to match.
    let declaration = dir.join("declaration.json");
    fs::copy(&sample, &declaration).unwrap();
    let try_run = |out: &str, extra: &[&str]| {
        let d = declaration.to_str().unwrap();
        let o = dir.join(out);
        run_cmd(
            &[
                &[
                    "--target",
                    "demo-escrow-corrected",
                    "--count",
                    "0",
                    "--declaration",
                    d,
                    "--out",
                    o.to_str().unwrap(),
                ][..],
                extra,
            ]
            .concat(),
        )
    };
    let (mut a, mut _o, mut e) = try_run("a", &[]);
    if a == 2 && e.contains("prepared `") {
        let prepared = e
            .split("prepared `")
            .nth(1)
            .unwrap()
            .split('`')
            .next()
            .unwrap()
            .to_owned();
        let mut doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&declaration).unwrap()).unwrap();
        doc["runtime"]["dependency_lock_sha256"] = serde_json::json!(prepared);
        fs::write(&declaration, doc.to_string()).unwrap();
        fs::remove_dir_all(dir.join("a")).ok();
        (a, _o, e) = try_run("a", &[]);
    }
    assert!(
        a == 0 || a == 1,
        "the declaration was refused by this build: {e}"
    );
    let (b, _, e) = try_run("b", &["--workers", "2"]);
    assert_eq!(a, b, "{e}");
    assert_eq!(
        campaign_text(&dir.join("a")),
        campaign_text(&dir.join("b")),
        "the declared campaign is the same with workers (the sample declaration applies to no built-in scenario, so it records no evidence; worker-run evidence is covered in Framework)"
    );
    fs::remove_dir_all(dir).ok();
}

#[test]
fn the_live_analysis_screen_shows_workers_and_the_campaign_is_the_in_process_one() {
    let (code, plain, err) = tokenscope(&["tui", "--count", "0", "--snapshot", "0"]);
    assert_eq!(code, 0, "{err}");
    let (code, live, err) = tokenscope(&[
        "tui",
        "--workers",
        "3",
        "--count",
        "0",
        "--worker-cpu-seconds",
        "30",
        "--snapshot",
        "0",
    ]);
    assert_eq!(code, 0, "{err}");
    for needle in [
        "Live workers",
        "14 completed",
        "0 failed",
        "resource limit cpu",
        "Live findings",
    ] {
        assert!(live.contains(needle), "missing `{needle}` in:\n{live}");
    }
    let id = |page: &str| {
        page.split("Observed coverage of ")
            .nth(1)
            .and_then(|r| r.split(':').next())
            .map(str::to_owned)
    };
    assert!(id(&plain).is_some());
    assert_eq!(
        id(&plain),
        id(&live),
        "the same campaign id with and without workers"
    );
    assert!(
        !plain.contains("Live workers"),
        "no worker section without workers"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn a_mandatory_memory_limit_is_refused_on_macos_unless_approximation_is_allowed() {
    let base = [
        "tui",
        "--workers",
        "2",
        "--count",
        "0",
        "--worker-memory-mb",
        "2048",
        "--worker-require",
        "memory",
        "--snapshot",
        "0",
    ];
    let (code, page, err) = tokenscope(&base);
    assert_eq!(code, 0, "{err}");
    assert!(page.contains("refused before any worker started"), "{page}");
    assert!(page.contains("incomplete"), "{page}");
    let (code, page, err) =
        tokenscope(&[&base[..], &["--worker-allow-approximate", "memory"]].concat());
    assert_eq!(code, 0, "{err}");
    assert!(page.contains("14 completed"), "{page}");
    assert!(page.contains("enforced_by_watchdog"), "{page}");
}

#[test]
fn approximation_can_only_be_allowed_for_a_mandatory_limit() {
    let (code, _, err) = tokenscope(&[
        "tui",
        "--workers",
        "2",
        "--count",
        "0",
        "--worker-memory-mb",
        "512",
        "--worker-allow-approximate",
        "memory",
        "--snapshot",
        "0",
    ]);
    assert_eq!(code, 2, "{err}");
    let (code, _, _) = tokenscope(&[
        "tui",
        "--worker-allow-approximate",
        "memory",
        "--snapshot",
        "0",
    ]);
    assert_ne!(code, 0);
}
