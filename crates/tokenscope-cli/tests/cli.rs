//! Black-box tests of the `tokenscope` binary: exit codes and output must reflect real execution.

use std::{fs, path::Path, process::Command};

use tokenscope_core::{Engine, corpus::Corpus};
use tokenscope_model::{
    Action, Campaign, CorpusCase, Expectation, Finding, MintSpec, OutcomeClass, SCHEMA_VERSION,
    Scenario,
};
use tokenscope_report::Report;
use tokenscope_scenarios::{builtin_suite, generate};

const VULN: &str = "demo-escrow-vulnerable";
const FIXED: &str = "demo-escrow-corrected";
fn share_ledger_spec() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/generic-sbf/share-ledger-corrected.json");
    fs::read_to_string(path).expect("bootstrap the pinned Framework example inputs")
}

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn tokenscope(args: &[&str]) -> Out {
    tokenscope_env(args, &[])
}

fn tokenscope_env(args: &[&str], env: &[(&str, &str)]) -> Out {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tokenscope"));
    cmd.args(args).env_remove("RUST_LOG");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let o = cmd.output().expect("spawn tokenscope");
    Out {
        code: o.status.code().expect("exit code"),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn only_dir(p: &Path) -> std::path::PathBuf {
    let mut it = fs::read_dir(p).unwrap().map(|e| e.unwrap().path());
    let d = it.next().expect("one directory");
    assert!(it.next().is_none());
    d
}

#[test]
fn parallel_runs_keep_runtime_logging_opt_in() {
    let dir = tempfile::tempdir().unwrap();
    let run = |name: &str, env: &[(&str, &str)]| {
        tokenscope_env(
            &[
                "run",
                "--target",
                FIXED,
                "--no-suite",
                "--seed",
                "7",
                "--count",
                "24",
                "--jobs",
                "4",
                "--out",
                s(&dir.path().join(name)),
            ],
            env,
        )
    };

    let default = run("quiet", &[]);
    assert_eq!(default.code, 0, "{}{}", default.stdout, default.stderr);
    assert!(default.stderr.is_empty(), "{}", default.stderr);

    let verbose = run(
        "verbose",
        &[(
            "RUST_LOG",
            "solana_runtime::message_processor::stable_log=debug",
        )],
    );
    assert_eq!(verbose.code, 0, "{}{}", verbose.stdout, verbose.stderr);
    assert!(verbose.stderr.contains("stable_log"), "{}", verbose.stderr);
}

#[test]
fn doctor_verifies_the_environment_with_real_execution() {
    let o = tokenscope(&["doctor"]);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert!(
        o.stdout.contains("delivered 980 with 20 withheld"),
        "{}",
        o.stdout
    );
    assert!(o.stdout.contains("doctor: environment OK"));
}

#[test]
fn doctor_fails_with_exit_3_when_programs_are_missing() {
    let o = tokenscope_env(
        &["doctor"],
        &[("TOKENSCOPE_PROGRAM_DIR", "/nonexistent-dir")],
    );
    assert_eq!(o.code, 3);
    assert!(o.stdout.contains("[FAIL]") && o.stdout.contains("build-programs.sh"));
}

#[test]
fn inspect_lists_targets_and_invariants() {
    let o = tokenscope(&["inspect"]);
    assert_eq!(o.code, 0);
    for needle in [
        VULN,
        FIXED,
        "INV-ACCT-001",
        "INV-SOLV-001",
        "fee-2pct-deposit",
    ] {
        assert!(o.stdout.contains(needle), "missing {needle}");
    }
    assert_eq!(tokenscope(&["inspect", "--target", "nope"]).code, 2);
}

#[test]
fn run_vulnerable_exits_1_and_matches_direct_engine_results() {
    let dir = tempfile::tempdir().unwrap();
    let o = tokenscope(&[
        "run",
        "--target",
        VULN,
        "--seed",
        "7",
        "--count",
        "5",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stderr.is_empty(), "no log noise: {}", o.stderr);

    let mut scenarios = builtin_suite(VULN);
    scenarios.extend(generate(7, 5, VULN));
    let mut expected = Engine::new().run_campaign(VULN, 7, &scenarios);
    let cdir = only_dir(dir.path());
    let stored =
        Campaign::from_json(&fs::read_to_string(cdir.join("campaign.json")).unwrap()).unwrap();
    for (actual, standalone) in stored.runs.iter().zip(&mut expected.runs) {
        let actual = actual.trace.as_ref().unwrap().provenance.as_ref().unwrap();
        let standalone = standalone
            .trace
            .as_mut()
            .unwrap()
            .provenance
            .as_mut()
            .unwrap();
        assert_eq!(
            actual.runtime_dependency_lock_sha256,
            env!("TOKENSCOPE_BUILD_LOCK_SHA256")
        );
        assert_eq!(standalone.runtime_dependency_lock_sha256, "unavailable");
        standalone
            .runtime_dependency_lock_sha256
            .clone_from(&actual.runtime_dependency_lock_sha256);
    }
    assert_eq!(stored, expected);
    assert_eq!(cdir.file_name().unwrap().to_str().unwrap(), expected.id);
    assert!(o.stdout.contains(&expected.id));

    // The JSON report is a view of the same campaign.
    let report: Report =
        serde_json::from_str(&fs::read_to_string(cdir.join("report.json")).unwrap()).unwrap();
    assert_eq!(report.totals, expected.totals());
    assert_eq!(
        report.findings,
        expected.findings().cloned().collect::<Vec<_>>()
    );
    assert!(report.totals.invariant_violations > 0 && report.totals.setup_errors == 0);
}

#[test]
fn run_corrected_exits_0() {
    let dir = tempfile::tempdir().unwrap();
    let o = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--seed",
        "7",
        "--count",
        "5",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("invariant violations 0"));
}

#[test]
fn run_demo_escrow_runs_both_flavors_and_reports_violations() {
    let dir = tempfile::tempdir().unwrap();
    let o = tokenscope(&[
        "run",
        "--target",
        "demo-escrow",
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(o.code, 1);
    assert!(
        o.stdout.contains(&format!("target: {VULN}"))
            && o.stdout.contains(&format!("target: {FIXED}"))
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn run_from_config_file() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("run.json");
    fs::write(&cfg, r#"{"schema_version":1,"target":"demo-escrow-corrected","seed":3,"generated":2,"builtin_suite":false}"#).unwrap();
    let out = dir.path().join("out");
    let o = tokenscope(&["run", "--config", s(&cfg), "--out", s(&out)]);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("executed 2 "), "{}", o.stdout);
}

#[test]
fn invalid_usage_and_input_exit_2() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(tokenscope(&["frobnicate"]).code, 2);
    assert_eq!(tokenscope(&["run"]).code, 2);
    assert_eq!(tokenscope(&["run", "--target", "nope"]).code, 2);
    assert_eq!(
        tokenscope(&["run", "--target", VULN, "--no-suite", "--count", "0"]).code,
        2
    );
    assert_eq!(
        tokenscope(&["run", "--target", VULN, "--count", "100000"]).code,
        2
    );
    let bad = dir.path().join("bad.json");
    fs::write(&bad, "{not json").unwrap();
    assert_eq!(tokenscope(&["run", "--config", s(&bad)]).code, 2);
    fs::write(&bad, r#"{"schema_version":9,"target":"demo-escrow"}"#).unwrap();
    assert_eq!(tokenscope(&["run", "--config", s(&bad)]).code, 2);
    fs::write(
        &bad,
        r#"{"schema_version":1,"target":"demo-escrow","surprise":1}"#,
    )
    .unwrap();
    assert_eq!(tokenscope(&["run", "--config", s(&bad)]).code, 2);
    assert_eq!(tokenscope(&["replay", "/no/such/file.json"]).code, 2);
    fs::write(&bad, "{not json").unwrap();
    assert_eq!(tokenscope(&["replay", s(&bad)]).code, 2);
    assert_eq!(tokenscope(&["minimize", s(&bad)]).code, 2);
    let o = tokenscope(&["--help"]);
    assert_eq!(o.code, 0);
    assert!(o.stdout.contains("doctor") && o.stdout.contains("corpus"));
}

#[test]
fn missing_programs_are_a_setup_error_not_a_violation() {
    let dir = tempfile::tempdir().unwrap();
    let o = tokenscope_env(
        &[
            "run",
            "--target",
            FIXED,
            "--no-suite",
            "--count",
            "1",
            "--out",
            s(dir.path()),
        ],
        &[("TOKENSCOPE_PROGRAM_DIR", "/nonexistent-dir")],
    );
    assert_eq!(o.code, 3, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("setup errors 1") && o.stdout.contains("findings 0"));
}

#[test]
fn replay_compares_saved_campaign_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let scenario = &builtin_suite(FIXED)[0];
    let scenario_path = dir.path().join("scenario.json");
    fs::write(&scenario_path, scenario.to_json()).unwrap();
    let executed = tokenscope(&["run", "--target", FIXED, "--count", "0", "--out", s(&out)]);
    assert_eq!(executed.code, 0, "{}{}", executed.stdout, executed.stderr);
    let campaign_path = only_dir(&out).join("campaign.json");
    let compare = |path: &Path| tokenscope(&["replay", s(&scenario_path), "--against", s(path)]);
    let matched = compare(&campaign_path);
    assert_eq!(matched.code, 0, "{}{}", matched.stdout, matched.stderr);
    assert!(matched.stdout.contains("replay evidence matches"));

    let mut campaign = Campaign::from_json(&fs::read_to_string(&campaign_path).unwrap()).unwrap();
    let baseline = campaign
        .runs
        .iter_mut()
        .find(|run| &run.scenario == scenario)
        .unwrap();
    let trace = baseline.trace.as_mut().unwrap();
    let provenance = trace.provenance.as_mut().unwrap();
    let lock = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
    assert_eq!(
        provenance.runtime_dependency_lock_sha256,
        tokenscope_executor::sha256_hex(&lock)
    );
    provenance.runtime_dependency_lock_sha256 = "0".repeat(64);
    let modified = dir.path().join("modified.json");
    fs::write(&modified, campaign.to_json()).unwrap();
    let mismatch = compare(&modified);
    assert_eq!(mismatch.code, 4, "{}{}", mismatch.stdout, mismatch.stderr);
    assert!(mismatch.stderr.contains("execution provenance differs"));

    let baseline = campaign
        .runs
        .iter_mut()
        .find(|run| &run.scenario == scenario)
        .unwrap();
    let trace = baseline.trace.as_mut().unwrap();
    trace
        .provenance
        .as_mut()
        .unwrap()
        .runtime_dependency_lock_sha256 = "unavailable".into();
    fs::write(&modified, campaign.to_json()).unwrap();
    let unavailable = compare(&modified);
    assert_eq!(
        unavailable.code, 4,
        "{}{}",
        unavailable.stdout, unavailable.stderr
    );
    assert!(
        unavailable
            .stderr
            .contains("execution provenance is unavailable")
    );
    let baseline = campaign
        .runs
        .iter_mut()
        .find(|run| &run.scenario == scenario)
        .unwrap();
    baseline.trace.as_mut().unwrap().provenance = None;
    fs::write(&modified, campaign.to_json()).unwrap();
    assert_eq!(compare(&modified).code, 4);
    assert_eq!(tokenscope(&["replay", s(&scenario_path)]).code, 0);
}

#[test]
fn replay_and_minimize_round_trip_through_artifacts() {
    let dir = tempfile::tempdir().unwrap();
    tokenscope(&[
        "run",
        "--target",
        VULN,
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    let cdir = only_dir(dir.path());

    // Replay a finding's scenario: violation on the vulnerable target...
    let scenario_file = fs::read_dir(cdir.join("scenarios"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(tokenscope(&["replay", s(&scenario_file)]).code, 1);
    // ...and the same scenario retargeted at the corrected escrow passes.
    let mut sc = Scenario::from_json(&fs::read_to_string(&scenario_file).unwrap()).unwrap();
    sc.target = FIXED.into();
    let fixed_file = dir.path().join("fixed.json");
    fs::write(&fixed_file, sc.to_json()).unwrap();
    assert_eq!(tokenscope(&["replay", s(&fixed_file)]).code, 0);

    // Minimize the finding of the large 'fee-2pct' style scenario.
    let finding_file = fs::read_dir(cdir.join("findings"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            let f = Finding::from_json(&fs::read_to_string(p).unwrap()).unwrap();
            f.invariant_id == "INV-ACCT-001"
                && f.reproduction.scenario.name == "two-deposits-accumulate"
        })
        .expect("finding for two-deposits-accumulate");
    let min_out = dir.path().join("min.json");
    let o = tokenscope(&["minimize", s(&finding_file), "--out", s(&min_out)]);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    let min = Finding::from_json(&fs::read_to_string(&min_out).unwrap()).unwrap();
    let m = min.minimized.expect("minimized scenario");
    assert_eq!(m.actions.len(), 1);
    assert!(m.actions.len() < min.reproduction.scenario.actions.len());
}

#[test]
fn minimizing_a_finding_that_does_not_reproduce_exits_4() {
    let dir = tempfile::tempdir().unwrap();
    tokenscope(&[
        "run",
        "--target",
        VULN,
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    let cdir = only_dir(dir.path());
    let fpath = fs::read_dir(cdir.join("findings"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut f = Finding::from_json(&fs::read_to_string(&fpath).unwrap()).unwrap();
    f.reproduction.scenario.target = FIXED.into();
    let altered = dir.path().join("altered.json");
    fs::write(&altered, f.to_json()).unwrap();
    assert_eq!(tokenscope(&["minimize", s(&altered)]).code, 4);
}

#[test]
fn report_prints_stored_campaigns_in_both_formats() {
    let dir = tempfile::tempdir().unwrap();
    tokenscope(&[
        "run",
        "--target",
        VULN,
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    let cdir = only_dir(dir.path());
    let id = cdir.file_name().unwrap().to_str().unwrap().to_string();
    let j = tokenscope(&["report", &id, "--format", "json", "--out", s(dir.path())]);
    assert_eq!(j.code, 0);
    assert_eq!(
        j.stdout,
        fs::read_to_string(cdir.join("report.json")).unwrap()
    );
    let t = tokenscope(&["report", &id, "--format", "text", "--out", s(dir.path())]);
    assert_eq!(t.code, 0);
    assert_eq!(
        t.stdout,
        fs::read_to_string(cdir.join("report.txt")).unwrap()
    );
    let m = tokenscope(&[
        "report",
        &id,
        "--format",
        "markdown",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(m.code, 0);
    assert_eq!(
        m.stdout,
        fs::read_to_string(cdir.join("report.md")).unwrap()
    );
    let sr = tokenscope(&["report", &id, "--format", "sarif", "--out", s(dir.path())]);
    assert_eq!(sr.code, 0);
    assert_eq!(
        sr.stdout,
        fs::read_to_string(cdir.join("report.sarif")).unwrap()
    );
    assert_eq!(
        tokenscope(&["report", "cp_0000000000000000", "--out", s(dir.path())]).code,
        2
    );
    assert_eq!(
        tokenscope(&["report", "../etc/passwd", "--out", s(dir.path())]).code,
        2
    );
}

#[test]
fn corpus_add_list_replay_and_regression_detection() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus");
    let c = s(&corpus);
    assert_eq!(
        tokenscope(&["corpus", "list", "--corpus", c]).stdout.trim(),
        "corpus is empty"
    );
    assert_eq!(
        tokenscope(&["corpus", "replay", "--all", "--corpus", c]).code,
        2
    );

    for (target, desc) in [(VULN, "bug demonstration"), (FIXED, "fixed regression")] {
        let sc = builtin_suite(target)[1].clone();
        let f = dir.path().join(format!("{target}.json"));
        fs::write(&f, sc.to_json()).unwrap();
        let o = tokenscope(&["corpus", "add", s(&f), "--description", desc, "--corpus", c]);
        assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    }
    let list = tokenscope(&["corpus", "list", "--corpus", c]);
    assert_eq!(list.code, 0);
    assert_eq!(list.stdout.lines().count(), 2);
    assert!(list.stdout.contains("InvariantViolation") && list.stdout.contains("Pass"));

    let ok = tokenscope(&["corpus", "replay", "--all", "--corpus", c]);
    assert_eq!(ok.code, 0, "{}", ok.stdout);
    assert!(ok.stdout.contains("2 case(s), 0 mismatch(es)"));

    // Tamper with an expectation: replay must detect the regression (exit 4).
    let case_file = fs::read_dir(&corpus)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            CorpusCase::from_json(&fs::read_to_string(p).unwrap())
                .unwrap()
                .scenario
                .target
                == VULN
        })
        .unwrap();
    let mut case = CorpusCase::from_json(&fs::read_to_string(&case_file).unwrap()).unwrap();
    case.expect.outcome = tokenscope_model::OutcomeClass::Pass;
    case.expect.violated.clear();
    fs::write(&case_file, case.to_json()).unwrap();
    let bad = tokenscope(&["corpus", "replay", &case.id, "--corpus", c]);
    assert_eq!(bad.code, 4, "{}", bad.stdout);
    assert!(bad.stdout.contains("FAIL"));
    assert_eq!(
        tokenscope(&["corpus", "replay", "rc_unknown", "--corpus", c]).code,
        2
    );
    assert_eq!(
        tokenscope(&["corpus", "replay", "../rc_0000000000000000", "--corpus", c]).code,
        2
    );
}

#[test]
fn tui_snapshot_shows_the_same_findings_as_the_cli_report() {
    let dir = tempfile::tempdir().unwrap();
    let run = tokenscope(&[
        "run",
        "--target",
        VULN,
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(run.code, 1);
    let cdir = only_dir(dir.path());
    let report: Report =
        serde_json::from_str(&fs::read_to_string(cdir.join("report.json")).unwrap()).unwrap();

    let dash = tokenscope(&["tui", "--snapshot", "dashboard", "--target", VULN]);
    assert_eq!(dash.code, 0, "{}{}", dash.stdout, dash.stderr);
    assert!(
        dash.stdout.contains(&report.campaign_id),
        "same campaign id in TUI and CLI"
    );
    assert!(
        dash.stdout
            .contains(&format!("findings: {}", report.totals.findings))
    );
    assert!(dash.stdout.contains(&format!(
        "invariant violations: {}",
        report.totals.invariant_violations
    )));

    let findings = tokenscope(&["tui", "--snapshot", "findings", "--target", VULN]);
    assert_eq!(findings.code, 0);
    // The findings list shows the first findings; each ID shown must be one the report contains,
    // and the first finding of the report must be listed.
    assert!(
        findings.stdout.contains(&report.findings[0].id),
        "{}",
        findings.stdout
    );
    assert!(
        findings
            .stdout
            .contains(&format!("Findings ({})", report.findings.len()))
    );
    for f in &report.findings {
        if findings.stdout.contains(&f.id) {
            assert!(report.findings.iter().any(|g| g.id == f.id));
        }
    }
}

#[test]
fn tui_snapshot_corrected_target_has_no_findings_and_inputs_are_validated() {
    let o = tokenscope(&["tui", "--snapshot", "findings", "--target", FIXED]);
    assert_eq!(o.code, 0);
    assert!(o.stdout.contains("Findings (0)") && o.stdout.contains("No findings."));
    assert_eq!(tokenscope(&["tui", "--snapshot", "nonsense"]).code, 2);
    assert_eq!(
        tokenscope(&["tui", "--target", "demo-escrow", "--snapshot", "help"]).code,
        2
    );
    assert_eq!(
        tokenscope(&["tui", "--target", "nope", "--snapshot", "help"]).code,
        2
    );
    assert_eq!(
        tokenscope(&["tui", "--no-suite", "--snapshot", "help"]).code,
        2
    );
    let help = tokenscope(&["tui", "--snapshot", "help"]);
    assert_eq!(help.code, 0);
    assert!(help.stdout.contains("Shortcuts"));
}

#[test]
fn suite_selection_extensions_and_all_and_validation() {
    let dir = tempfile::tempdir().unwrap();
    // The corrected escrow still has a custody finding with a permanent delegate (documented).
    let o = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--suite",
        "extensions",
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(
        o.stdout.contains("INV-CUST-001") && o.stdout.contains("executed 10 "),
        "{}",
        o.stdout
    );
    assert!(
        !o.stdout.contains("INV-ACCT-001"),
        "no fee-accounting finding on the corrected escrow"
    );

    let all = tokenscope(&[
        "run",
        "--target",
        VULN,
        "--suite",
        "all",
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(all.code, 1);
    assert!(all.stdout.contains("executed 24 "), "{}", all.stdout);

    assert_eq!(
        tokenscope(&["run", "--target", VULN, "--suite", "everything"]).code,
        2
    );
    let cfg = dir.path().join("c.json");
    fs::write(
        &cfg,
        r#"{"schema_version":1,"target":"demo-escrow-corrected","suite":"nope"}"#,
    )
    .unwrap();
    assert_eq!(tokenscope(&["run", "--config", s(&cfg)]).code, 2);
    fs::write(
        &cfg,
        r#"{"schema_version":1,"target":"demo-escrow-corrected","suite":"extensions"}"#,
    )
    .unwrap();
    let o = tokenscope(&["run", "--config", s(&cfg), "--out", s(dir.path())]);
    assert_eq!(o.code, 1);
    assert!(o.stdout.contains("executed 10 "));
    let inspect = tokenscope(&["inspect"]);
    assert!(
        inspect.stdout.contains("permanent-delegate-drains-vault")
            && inspect.stdout.contains("INV-CUST-001")
    );
}

fn strategy_args<'a>(strategy: &'a str, out: &'a str) -> Vec<&'a str> {
    vec![
        "run",
        "--target",
        VULN,
        "--no-suite",
        "--seed",
        "3",
        "--count",
        "8",
        "--strategy",
        strategy,
        "--out",
        out,
    ]
}

#[test]
fn strategies_extended_and_guided_run_deterministically_and_are_validated() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/corpus");
    let (o1, o2) = (dir.path().join("a"), dir.path().join("b"));

    let a = tokenscope(&strategy_args("extended", s(&o1)));
    let b = tokenscope(&strategy_args("extended", s(&o2)));
    assert!(a.code == 0 || a.code == 1, "{}{}", a.stdout, a.stderr);
    assert_eq!(a.code, b.code);
    assert!(a.stdout.contains("executed 8 "), "{}", a.stdout);
    assert_eq!(
        only_dir(&o1).file_name(),
        only_dir(&o2).file_name(),
        "same campaign id => deterministic"
    );

    let g = tokenscope(&[
        "run",
        "--target",
        VULN,
        "--no-suite",
        "--seed",
        "3",
        "--count",
        "10",
        "--strategy",
        "guided",
        "--corpus",
        s(&corpus),
        "--out",
        s(&dir.path().join("g")),
    ]);
    assert!(g.code == 0 || g.code == 1, "{}{}", g.stdout, g.stderr);
    assert!(
        g.stdout.contains("guided generation: selected") && g.stdout.contains("not code coverage"),
        "{}",
        g.stdout
    );

    let st = tokenscope(&[
        "run",
        "--target",
        VULN,
        "--no-suite",
        "--seed",
        "7",
        "--count",
        "3",
        "--strategy",
        "stateful",
        "--out",
        s(&dir.path().join("st")),
    ]);
    assert!(st.code == 0 || st.code == 1, "{}{}", st.stdout, st.stderr);
    assert!(st.stdout.contains("executed 3 "), "{}", st.stdout);

    assert_eq!(
        tokenscope(&["run", "--target", VULN, "--strategy", "magic"]).code,
        2
    );
    let cfg = dir.path().join("c.json");
    fs::write(&cfg, r#"{"schema_version":1,"target":"demo-escrow-vulnerable","suite":"none","generated":4,"strategy":"extended"}"#).unwrap();
    let c = tokenscope(&[
        "run",
        "--config",
        s(&cfg),
        "--out",
        s(&dir.path().join("c")),
    ]);
    assert!(c.code == 0 || c.code == 1, "{}{}", c.stdout, c.stderr);
    assert!(c.stdout.contains("executed 4 "));
    fs::write(
        &cfg,
        r#"{"schema_version":1,"target":"demo-escrow-vulnerable","strategy":"nope"}"#,
    )
    .unwrap();
    assert_eq!(tokenscope(&["run", "--config", s(&cfg)]).code, 2);
}

#[test]
fn guided_escrow_campaign_ignores_generic_corpus_cases() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = dir.path().join("corpus");
    let run_guided = |out: &Path| {
        let result = tokenscope(&[
            "run",
            "--target",
            FIXED,
            "--no-suite",
            "--seed",
            "3",
            "--count",
            "24",
            "--strategy",
            "guided",
            "--corpus",
            s(&corpus),
            "--out",
            s(out),
        ]);
        assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
        only_dir(out).file_name().unwrap().to_owned()
    };

    let baseline = run_guided(&dir.path().join("empty"));
    let generic = Scenario {
        schema_version: SCHEMA_VERSION,
        name: "generic-corpus-reconciliation".into(),
        seed: 7,
        target: "my-escrow-corrected".into(),
        mint: MintSpec {
            decimals: 6,
            transfer_fee: None,
        },
        initial_balance: 100_000,
        extensions: vec![],
        actions: vec![Action::generic(0)],
    };
    let case = CorpusCase::new(
        "generic target",
        generic,
        Expectation {
            outcome: OutcomeClass::Pass,
            violated: vec![],
        },
    );
    Corpus::open(&corpus).add(&case).unwrap();

    assert_eq!(baseline, run_guided(&dir.path().join("mixed")));
}

#[test]
fn oversized_inputs_and_limits_are_rejected_with_usage_errors() {
    let dir = tempfile::tempdir().unwrap();
    // A sparse file just over the 32 MiB document limit: rejected before parsing.
    let big = dir.path().join("big.json");
    let f = fs::File::create(&big).unwrap();
    f.set_len(tokenscope_core::MAX_DOCUMENT_BYTES + 1).unwrap();
    for cmd in [["replay", s(&big)], ["minimize", s(&big)]] {
        let o = tokenscope(&cmd);
        assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
        assert!(o.stderr.contains("document limit"), "{}", o.stderr);
    }
    let cfg = tokenscope(&["run", "--config", s(&big)]);
    assert_eq!(cfg.code, 2);
    assert!(cfg.stderr.contains("document limit"));

    // The limit also protects corpus loading.
    let corpus = dir.path().join("corpus");
    fs::create_dir_all(&corpus).unwrap();
    fs::File::create(corpus.join("huge.json"))
        .unwrap()
        .set_len(tokenscope_core::MAX_DOCUMENT_BYTES + 1)
        .unwrap();
    let o = tokenscope(&["corpus", "list", "--corpus", s(&corpus)]);
    assert_ne!(o.code, 0);
    assert!(o.stderr.contains("document limit"), "{}", o.stderr);

    // Work caps: generated scenarios and shrink attempts.
    assert_eq!(
        tokenscope(&["run", "--target", VULN, "--count", "10001"]).code,
        2
    );
    let small = dir.path().join("f.json");
    fs::write(&small, "{}").unwrap();
    let o = tokenscope(&["minimize", s(&small), "--max-attempts", "100001"]);
    assert_eq!(o.code, 2);
    assert!(o.stderr.contains("exceeds the limit"), "{}", o.stderr);
}

#[test]
fn completion_generates_valid_scripts_for_supported_shells() {
    for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
        let o = tokenscope(&["completion", shell]);
        assert_eq!(o.code, 0, "failed for shell {shell}: {}", o.stderr);
        assert!(!o.stdout.is_empty(), "empty output for shell {shell}");
        assert!(
            o.stdout.contains("tokenscope"),
            "completion script missing binary name"
        );
    }
}

#[test]
fn extended_invariants_and_profiles_suite_work_end_to_end() {
    let dir = tempfile::tempdir().unwrap();

    // Default `inspect` keeps the 6 core invariants; `--extended` reveals all 13.
    let ins_core = tokenscope(&["inspect"]);
    assert_eq!(ins_core.code, 0);
    assert!(!ins_core.stdout.contains("INV-ZERO-001"));
    assert!(ins_core.stdout.contains("profile-rwa-regulated-mint"));

    let ins_ext = tokenscope(&["inspect", "--extended"]);
    assert_eq!(ins_ext.code, 0);
    for id in [
        "INV-ZERO-001",
        "INV-DILUT-001",
        "INV-SYMM-001",
        "INV-PAUSE-001",
        "INV-FREEZE-001",
        "INV-CPI-001",
        "INV-HOOK-001",
    ] {
        assert!(
            ins_ext.stdout.contains(id),
            "inspect --extended missing {id}"
        );
    }

    // Core suite on demo-escrow-corrected passes without --extended,
    // while --extended flags INV-ZERO-001 (100% fee truncation).
    let dir_core = dir.path().join("core");
    let run_core = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--count",
        "0",
        "--out",
        s(&dir_core),
    ]);
    assert_eq!(run_core.code, 0, "{}{}", run_core.stdout, run_core.stderr);

    let dir_ext = dir.path().join("ext");
    let run_ext = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--count",
        "0",
        "--extended",
        "--out",
        s(&dir_ext),
    ]);
    assert_eq!(run_ext.code, 1, "{}{}", run_ext.stdout, run_ext.stderr);
    assert!(
        run_ext.stdout.contains("INV-ZERO-001"),
        "{}",
        run_ext.stdout
    );

    // Combined mint profiles suite (`--suite profiles`, 5 scenarios) runs cleanly.
    let dir_prof = dir.path().join("prof");
    let run_prof = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--suite",
        "profiles",
        "--count",
        "0",
        "--extended",
        "--out",
        s(&dir_prof),
    ]);
    assert_eq!(run_prof.code, 1, "{}{}", run_prof.stdout, run_prof.stderr);
    assert!(
        run_prof.stdout.contains("executed 5 "),
        "{}",
        run_prof.stdout
    );
    assert!(
        run_prof.stdout.contains("INV-CUST-001"),
        "{}",
        run_prof.stdout
    );
    assert!(
        run_prof.stdout.contains("INV-ZERO-001"),
        "{}",
        run_prof.stdout
    );
    assert!(
        !run_prof.stdout.contains("INV-PAUSE-001"),
        "{}",
        run_prof.stdout
    );
    assert!(
        !run_prof.stdout.contains("INV-FREEZE-001"),
        "{}",
        run_prof.stdout
    );
    assert!(
        !run_prof.stdout.contains("INV-CPI-001"),
        "{}",
        run_prof.stdout
    );

    // Full suite (`--suite full`) combines core + extensions + profiles = 29 scenarios.
    let dir_full = dir.path().join("full");
    let run_full = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--suite",
        "full",
        "--count",
        "0",
        "--extended",
        "--out",
        s(&dir_full),
    ]);
    assert_eq!(run_full.code, 1, "{}{}", run_full.stdout, run_full.stderr);
    assert!(
        run_full.stdout.contains("executed 29 "),
        "{}",
        run_full.stdout
    );

    // `--config` accepts `"extended": true`.
    let cfg = dir.path().join("ext.json");
    fs::write(
        &cfg,
        r#"{"schema_version":1,"target":"demo-escrow-corrected","suite":"profiles","extended":true}"#,
    )
    .unwrap();
    let cfg_dir = dir.path().join("cfg");
    let run_cfg = tokenscope(&["run", "--config", s(&cfg), "--out", s(&cfg_dir)]);
    assert_eq!(run_cfg.code, 1, "{}{}", run_cfg.stdout, run_cfg.stderr);
    assert!(run_cfg.stdout.contains("executed 5 "), "{}", run_cfg.stdout);

    // Replay & minimize with `--extended` on an INV-ZERO-001 finding work cleanly.
    let cdir = only_dir(&dir_prof);
    let report: Report =
        serde_json::from_str(&fs::read_to_string(cdir.join("report.json")).unwrap()).unwrap();
    let zero_finding = report
        .findings
        .iter()
        .find(|f| f.invariant_id == "INV-ZERO-001")
        .expect("INV-ZERO-001 finding saved in report");
    let sc_path = dir.path().join("sc.json");
    fs::write(&sc_path, zero_finding.reproduction.scenario.to_json()).unwrap();
    let rep = tokenscope(&["replay", s(&sc_path), "--extended"]);
    assert_eq!(rep.code, 1, "{}{}", rep.stdout, rep.stderr);
    assert!(rep.stdout.contains("INV-ZERO-001"));

    let finding_path = dir.path().join("f.json");
    fs::write(&finding_path, zero_finding.to_json()).unwrap();
    let min_out = dir.path().join("f.min.json");
    let min = tokenscope(&[
        "minimize",
        s(&finding_path),
        "--out",
        s(&min_out),
        "--max-attempts",
        "40",
        "--extended",
    ]);
    assert_eq!(min.code, 0, "{}{}", min.stdout, min.stderr);
    let minimized = Finding::from_json(&fs::read_to_string(&min_out).unwrap()).unwrap();
    assert!(minimized.minimized.is_some());

    // TUI snapshots support `--suite profiles` and `--extended` (13 invariants).
    let tui_inv = tokenscope(&[
        "tui",
        "--target",
        FIXED,
        "--suite",
        "profiles",
        "--extended",
        "--snapshot",
        "invariants",
    ]);
    assert_eq!(tui_inv.code, 0, "{}{}", tui_inv.stdout, tui_inv.stderr);
    assert!(
        tui_inv.stdout.contains("Invariants (13 extended)")
            && tui_inv.stdout.contains("INV-ZERO-001")
            && tui_inv.stdout.contains("INV-HOOK-001"),
        "{}",
        tui_inv.stdout
    );

    let tui_findings = tokenscope(&[
        "tui",
        "--target",
        FIXED,
        "--suite",
        "profiles",
        "--extended",
        "--snapshot",
        "findings",
    ]);
    assert_eq!(
        tui_findings.code, 0,
        "{}{}",
        tui_findings.stdout, tui_findings.stderr
    );
    assert!(
        tui_findings.stdout.contains("INV-ZERO-001"),
        "{}",
        tui_findings.stdout
    );
}

/// Run the binary from the workspace root, where generic SBF example specs resolve `elf_path`.
fn tokenscope_at_root(args: &[&str]) -> Out {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let o = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(args)
        .current_dir(root)
        .env_remove("RUST_LOG")
        .output()
        .expect("spawn tokenscope");
    Out {
        code: o.status.code().expect("exit code"),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

#[test]
fn generic_guided_campaign_explores_declared_prefixes_deterministically() {
    let dir = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut batch: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("examples/generic-sbf/escrow-corrected.json")).unwrap(),
    )
    .unwrap();
    let target = batch["config"]["target_id"].as_str().unwrap().to_string();
    let scenario = Scenario {
        schema_version: SCHEMA_VERSION,
        name: "generic-guided".into(),
        seed: 0,
        target: target.clone(),
        mint: MintSpec {
            decimals: 6,
            transfer_fee: None,
        },
        initial_balance: 100_000,
        extensions: vec![],
        actions: vec![Action::generic(0); 3],
    };
    batch["scenario"] = serde_json::to_value(&scenario).unwrap();
    let spec = dir.path().join("spec.json");
    fs::write(&spec, serde_json::to_vec(&batch).unwrap()).unwrap();

    let corpus = dir.path().join("corpus");
    let run_guided = |name: &str| {
        let out = dir.path().join(name);
        let result = tokenscope_at_root(&[
            "run",
            "--target",
            &target,
            "--spec",
            s(&spec),
            "--strategy",
            "guided",
            "--seed",
            "7",
            "--count",
            "1",
            "--corpus",
            s(&corpus),
            "--out",
            s(&out),
        ]);
        assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
        let campaign =
            Campaign::from_json(&fs::read_to_string(only_dir(&out).join("campaign.json")).unwrap())
                .unwrap();
        assert_eq!(campaign.runs.len(), 2);
        assert_eq!(campaign.runs[0].scenario.actions.len(), 3);
        assert!(matches!(campaign.runs[1].scenario.actions.len(), 1 | 2));
        campaign
    };
    let baseline = run_guided("first");
    assert_eq!(baseline.id, run_guided("second").id);

    let mut stale = scenario.clone();
    stale.actions = vec![Action::generic_with_amount(0, 7)];
    let mut compatible = scenario;
    compatible.name = "generic-corpus-seed".into();
    compatible.actions.truncate(1);
    let storage = Corpus::open(&corpus);
    let add_case = |description, seed| {
        let case = CorpusCase::new(
            description,
            seed,
            Expectation {
                outcome: OutcomeClass::Pass,
                violated: vec![],
            },
        );
        storage.add(&case).unwrap();
    };
    add_case("stale generic case", stale);
    assert_eq!(baseline.id, run_guided("stale-corpus").id);
    add_case("compatible generic case", compatible.clone());
    let seeded = run_guided("from-corpus");
    assert_eq!(seeded.runs[1].scenario, compatible);
}

#[test]
fn sbf_run_evaluates_spec_checks_with_exit_codes_and_sarif() {
    let dir = tempfile::tempdir().unwrap();
    let sarif = dir.path().join("out.sarif");
    let o = tokenscope_at_root(&[
        "sbf-run",
        "--spec",
        "examples/generic-sbf/escrow-vulnerable.json",
        "--format",
        "text",
        "--sarif",
        s(&sarif),
    ]);
    assert_eq!(o.code, 1, "{}{}", o.stdout, o.stderr);
    assert!(o.stdout.contains("INV-ACCT-001 [error]"), "{}", o.stdout);
    assert!(o.stdout.contains("observed 1000 vs 980"), "{}", o.stdout);
    let log: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&sarif).unwrap()).unwrap();
    assert_eq!(log["runs"][0]["results"][0]["ruleId"], "INV-ACCT-001");

    let o = tokenscope_at_root(&[
        "sbf-run",
        "--spec",
        "examples/generic-sbf/escrow-corrected.json",
    ]);
    assert_eq!(o.code, 0, "{}{}", o.stdout, o.stderr);
    let out: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert_eq!(out["findings"].as_array().map(Vec::len), Some(0));

    let o = tokenscope_at_root(&[
        "sbf-run",
        "--spec",
        "examples/generic-sbf/escrow-corrected.json",
        "--format",
        "xml",
    ]);
    assert_eq!(o.code, 2, "{}{}", o.stdout, o.stderr);
}

#[test]
fn sbf_run_reports_configured_checks_and_preserves_note_exit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("local-share-checks.json");
    let mut spec: serde_json::Value = serde_json::from_str(&share_ledger_spec()).unwrap();
    spec["checks"][0]["step"] = "unused".into();
    let run = |spec: &serde_json::Value| {
        fs::write(&path, spec.to_string()).unwrap();
        tokenscope_at_root(&["sbf-run", "--spec", s(&path), "--format", "text"])
    };
    let unchecked = run(&spec);
    assert_eq!(
        unchecked.code, 0,
        "{}{}",
        unchecked.stdout, unchecked.stderr
    );
    assert!(
        unchecked
            .stdout
            .contains("configured checks 1 | findings 0")
    );
    assert!(
        unchecked
            .stdout
            .contains("per-check applicability is unavailable")
    );

    spec["checks"][0]["step"] = "record_adjusted".into();
    spec["checks"][0]["severity"] = "note".into();
    spec["checks"][0]["left"]["measure"] = "after".into();
    let note = run(&spec);
    assert_eq!(note.code, 1, "{}{}", note.stdout, note.stderr);
    assert!(note.stdout.contains("SHARE-REPORT-001 [note]"));
}

#[test]
fn generic_share_ledger_replays_with_relocated_spec_and_corpus() {
    let dir = tempfile::tempdir().unwrap();
    let spec = dir.path().join("share-ledger.json");
    let doc: serde_json::Value = serde_json::from_str(&share_ledger_spec()).unwrap();
    let scenario = Scenario::from_json(&doc["scenario"].to_string()).unwrap();
    let scenario_path = dir.path().join("scenario.json");
    fs::write(&spec, share_ledger_spec()).unwrap();
    fs::write(&scenario_path, scenario.to_json()).unwrap();

    let batch = tokenscope_at_root(&["sbf-run", "--spec", s(&spec)]);
    assert_eq!(batch.code, 0, "{}{}", batch.stdout, batch.stderr);
    let batch: tokenscope_adapter::GenericBatchOutput =
        serde_json::from_str(&batch.stdout).unwrap();
    assert_eq!(batch.target_id, scenario.target);
    assert!(batch.findings.is_empty());
    assert_eq!(batch.steps.len(), 2);
    for step in &batch.steps {
        assert_eq!(step.status, "ok");
        for label in ["issued_shares", "reported_shares"] {
            let flow = step
                .value_flows
                .iter()
                .find(|flow| flow.account == label && flow.kind == "shares")
                .unwrap();
            assert_eq!(flow.delta, 7);
        }
    }

    let corpus = dir.path().join("corpus");
    let out = dir.path().join("runs");
    let run = tokenscope_at_root(&[
        "run",
        "--target",
        &scenario.target,
        "--spec",
        s(&spec),
        "--strategy",
        "guided",
        "--seed",
        "29",
        "--count",
        "1",
        "--corpus",
        s(&corpus),
        "--out",
        s(&out),
    ]);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let artifacts = only_dir(&out);
    let campaign_path = artifacts.join("campaign.json");
    let campaign = Campaign::from_json(&fs::read_to_string(&campaign_path).unwrap()).unwrap();
    assert_eq!(campaign.schema_version, 1);
    assert_eq!(campaign.runs.len(), 2);
    assert_eq!(campaign.runs[0].scenario, scenario);
    assert_eq!(campaign.runs[1].scenario.actions, scenario.actions[..1]);

    let report =
        tokenscope_at_root(&["report", &campaign.id, "--format", "json", "--out", s(&out)]);
    assert_eq!(report.code, 0, "{}{}", report.stdout, report.stderr);
    assert_eq!(
        report.stdout,
        fs::read_to_string(artifacts.join("report.json")).unwrap()
    );
    let report = Report::from_json(&report.stdout).unwrap();
    assert_eq!(report.schema_version, 1);
    assert_eq!(report.runs.len(), 2);
    for run in &report.runs {
        assert_eq!(run.outcome, OutcomeClass::Pass);
        assert_eq!(run.has_applicable_verdicts, Some(false));
        assert!(run.provenance.is_some());
    }

    let added = tokenscope_at_root(&[
        "corpus",
        "add",
        s(&scenario_path),
        "--description",
        "synthetic share-ledger control",
        "--corpus",
        s(&corpus),
        "--spec",
        s(&spec),
    ]);
    assert_eq!(added.code, 0, "{}{}", added.stdout, added.stderr);
    let case_id = CorpusCase::id_for(&scenario);
    let stored = Corpus::open(&corpus).get(&case_id).unwrap();
    assert_eq!(
        stored.target_spec.as_deref(),
        spec.canonicalize().unwrap().to_str()
    );
    assert_eq!(stored.expect.outcome, OutcomeClass::Pass);

    let relocated = dir.path().join("relocated");
    fs::create_dir(&relocated).unwrap();
    let relocated_spec = relocated.join("share-ledger.json");
    fs::rename(&spec, &relocated_spec).unwrap();

    let missing =
        tokenscope_at_root(&["replay", s(&scenario_path), "--against", s(&campaign_path)]);
    assert_eq!(missing.code, 3, "{}{}", missing.stdout, missing.stderr);
    let replay = tokenscope_at_root(&[
        "replay",
        s(&scenario_path),
        "--against",
        s(&campaign_path),
        "--spec",
        s(&relocated_spec),
    ]);
    assert_eq!(replay.code, 0, "{}{}", replay.stdout, replay.stderr);
    assert!(replay.stdout.contains("replay evidence matches"));

    let unavailable = tokenscope_at_root(&["corpus", "replay", &case_id, "--corpus", s(&corpus)]);
    assert_eq!(
        unavailable.code, 2,
        "{}{}",
        unavailable.stdout, unavailable.stderr
    );
    let overridden = tokenscope_at_root(&[
        "corpus",
        "replay",
        &case_id,
        "--corpus",
        s(&corpus),
        "--spec",
        s(&relocated_spec),
    ]);
    assert_eq!(
        overridden.code, 0,
        "{}{}",
        overridden.stdout, overridden.stderr
    );
    assert!(overridden.stdout.contains("1 case(s), 0 mismatch(es)"));
    assert_eq!(Corpus::open(&corpus).get(&case_id).unwrap(), stored);
}

#[test]
fn scan_and_serve_cli_surface_and_input_validation() {
    let h = tokenscope(&["--help"]);
    assert_eq!(h.code, 0);
    assert!(
        h.stdout.contains("scan") && h.stdout.contains("serve"),
        "{}",
        h.stdout
    );

    // Offline validation exits 2 before making any RPC calls.
    let bad_id = tokenscope(&["scan", "not-a-solana-address"]);
    assert_eq!(bad_id.code, 2, "{}{}", bad_id.stdout, bad_id.stderr);
    assert!(bad_id.stdout.contains("INVALID INPUT"), "{}", bad_id.stdout);

    let bad_fmt = tokenscope(&[
        "scan",
        "11111111111111111111111111111111",
        "--format",
        "xml",
    ]);
    assert_eq!(bad_fmt.code, 2, "{}{}", bad_fmt.stdout, bad_fmt.stderr);

    let bad_cluster = tokenscope(&[
        "scan",
        "11111111111111111111111111111111",
        "--cluster",
        "mars",
    ]);
    assert_eq!(
        bad_cluster.code, 2,
        "{}{}",
        bad_cluster.stdout, bad_cluster.stderr
    );

    let sh = tokenscope(&["serve", "--help"]);
    assert_eq!(sh.code, 0);
    assert!(sh.stdout.contains("--bind"), "{}", sh.stdout);
}

/// SHA-256 of the Framework VIEW-1 sample manifest recorded in COMPOSE-1.
const SAVED_EVIDENCE_MANIFEST_SHA256: &str =
    "37f9a8d5a5adf3492dd6b53cb6a7089c9821e0043d0b5c69fcc33a9c0bc22733";

fn framework_fixtures() -> std::path::PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let components = fs::read_to_string(root.join("integration/components.toml")).unwrap();
    let revision = components
        .split("[framework]")
        .nth(1)
        .and_then(|section| {
            section
                .lines()
                .find_map(|line| line.strip_prefix("rev = \""))
        })
        .and_then(|line| line.strip_suffix('"'))
        .expect("framework revision in the integration manifest");
    root.join("target/components/framework")
        .join(revision)
        .join("fixtures")
}

/// Read one reviewed saved-evidence sample from the pinned Framework checkout, after
/// checking the manifest digest and the sample's own digest.
fn saved_evidence_sample(name: &str) -> String {
    let dir = framework_fixtures().join("saved-evidence");
    let manifest =
        fs::read(dir.join("manifest.json")).expect("bootstrap the pinned Framework samples");
    assert_eq!(
        tokenscope_executor::sha256_hex(&manifest),
        SAVED_EVIDENCE_MANIFEST_SHA256
    );
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    let expected = manifest["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sample| sample["path"] == name)
        .unwrap_or_else(|| panic!("{name} is not in the sample manifest"))["sha256"]
        .as_str()
        .unwrap()
        .to_string();
    let bytes = fs::read(dir.join(name)).unwrap();
    assert_eq!(tokenscope_executor::sha256_hex(&bytes), expected);
    String::from_utf8(bytes).unwrap()
}

/// Store a saved campaign where `report` looks for it and return its ID.
fn store_saved_campaign(out: &Path, json: &str) -> String {
    let id = serde_json::from_str::<serde_json::Value>(json).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    fs::create_dir_all(out.join(&id)).unwrap();
    fs::write(out.join(&id).join("campaign.json"), json).unwrap();
    id
}

#[test]
fn reports_read_saved_campaigns_with_and_without_adopted_optional_evidence() {
    let dir = tempfile::tempdir().unwrap();
    // (sample, run count, `has_applicable_verdicts` of each run in the report)
    let cases: [(&str, &[Option<bool>]); 3] = [
        // PROPERTY-1 `required_property_evidence`, execution provenance and the flag.
        ("campaign-v1.json", &[Some(true)]),
        // An archived v1 campaign whose runs carry none of them: applicability stays unknown.
        ("legacy.json", &[None, None, None]),
        // Generic observations that record zero applicable verdicts: false, not unknown.
        ("exact-amounts.json", &[Some(false)]),
    ];
    for (name, flags) in cases {
        let json = saved_evidence_sample(name);
        let out = dir.path().join(name.trim_end_matches(".json"));
        let id = store_saved_campaign(&out, &json);
        let report = tokenscope(&["report", &id, "--format", "json", "--out", s(&out)]);
        assert_eq!(report.code, 0, "{name}: {}{}", report.stdout, report.stderr);
        let report: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
        assert_eq!(report["schema_version"], 1, "{name}");
        assert_eq!(report["campaign_id"], id, "{name}");
        let runs = report["runs"].as_array().unwrap();
        assert_eq!(runs.len(), flags.len(), "{name}");
        for (run, flag) in runs.iter().zip(flags) {
            assert_eq!(
                run.get("has_applicable_verdicts").and_then(|v| v.as_bool()),
                *flag,
                "{name}: an absent flag must stay unknown"
            );
        }
        for format in ["text", "markdown", "sarif", "junit"] {
            let other = tokenscope(&["report", &id, "--format", format, "--out", s(&out)]);
            assert_eq!(other.code, 0, "{name} {format}: {}", other.stderr);
        }
        // Reading never rewrites the saved bytes and creates no artifact.
        assert_eq!(
            fs::read_to_string(out.join(&id).join("campaign.json")).unwrap(),
            json,
            "{name}"
        );
        assert_eq!(fs::read_dir(&out).unwrap().count(), 1, "{name}");
        assert_eq!(fs::read_dir(out.join(&id)).unwrap().count(), 1, "{name}");
    }
}

#[test]
fn saved_campaign_readers_reject_unknown_versions_and_other_artifact_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let campaign = saved_evidence_sample("campaign-v1.json");
    let mut value: serde_json::Value = serde_json::from_str(&campaign).unwrap();
    let id = value["id"].as_str().unwrap().to_string();
    let attempt = |name: &str, json: &str| {
        let out = dir.path().join(name);
        store_saved_campaign(&out, json);
        tokenscope(&["report", &id, "--out", s(&out)])
    };

    value["schema_version"] = 2.into();
    let newer = attempt("newer", &value.to_string());
    assert_eq!(newer.code, 2, "{}{}", newer.stdout, newer.stderr);
    assert!(newer.stdout.is_empty());

    value.as_object_mut().unwrap().remove("schema_version");
    assert_eq!(attempt("unversioned", &value.to_string()).code, 2);

    // A Framework redacted report is a different artifact kind, not a campaign.
    let mut redacted: serde_json::Value =
        serde_json::from_str(&saved_evidence_sample("missing.json")).unwrap();
    redacted["id"] = id.clone().into();
    let wrong_kind = attempt("redacted", &redacted.to_string());
    assert_eq!(
        wrong_kind.code, 2,
        "{}{}",
        wrong_kind.stdout, wrong_kind.stderr
    );
    assert!(wrong_kind.stdout.is_empty());
}

/// Reviewed Framework samples and the kind each one is viewed as.
const VIEW_SAMPLES: [(&str, &str); 6] = [
    ("campaign-v1.json", "campaign"),
    ("legacy.json", "campaign"),
    ("exact-amounts.json", "campaign"),
    ("report-v1.json", "report"),
    ("batch-v1.json", "batch"),
    ("missing.json", "redacted-report"),
];

fn view(path: &Path, kind: &str, format: &str) -> Out {
    tokenscope(&["view", s(path), "--kind", kind, "--format", format])
}

#[test]
fn view_shows_every_saved_evidence_kind_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let out_dir = dir.path().join("out");
    fs::create_dir(&out_dir).unwrap();
    for (name, kind) in VIEW_SAMPLES {
        let json = saved_evidence_sample(name);
        let path = work.join(name);
        fs::write(&path, &json).unwrap();
        let text = tokenscope_env(
            &["view", s(&path), "--kind", kind],
            &[("TOKENSCOPE_OUT", s(&out_dir))],
        );
        assert_eq!(text.code, 0, "{name}: {}", text.stderr);
        // Columns are aligned with spaces, so compare words.
        let shown = &text.stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        match name {
            // A held required property, with the position it covers.
            "campaign-v1.json" => {
                assert!(shown.contains("run 0 held"), "{shown}");
                assert!(shown.contains("property 0 at step 0 held"), "{shown}");
            }
            // An archived campaign: applicability and required history stay unknown.
            "legacy.json" => {
                assert!(shown.contains("run 0 unavailable"), "{shown}");
                assert!(shown.contains("verdicts unknown"), "{shown}");
                assert!(shown.contains("required properties unknown"), "{shown}");
            }
            // Zero applicable verdicts is untested, and amounts stay exact past 2^53 and 2^127.
            "exact-amounts.json" => {
                assert!(shown.contains("run 0 untested"), "{shown}");
                assert!(shown.contains("170141183460469231731687303715884105727"));
                assert!(shown.contains("9007199254740993"), "{shown}");
            }
            // A report names its run but carries no trace: unavailable, never zero.
            "report-v1.json" => {
                assert!(shown.contains("compute units unavailable"), "{shown}");
                assert!(shown.contains("execution unavailable"), "{shown}");
            }
            "batch-v1.json" => {
                for expected in [
                    "step 1 rejected",
                    "step 2 unsupported",
                    "step 3 untested",
                    "step 5 unavailable",
                    "observation missing",
                    "seed absent",
                ] {
                    assert!(shown.contains(expected), "{expected}: {shown}");
                }
            }
            "missing.json" => {
                for expected in [
                    "target redacted",
                    "compute units redacted",
                    "property 0 at step 1 missing",
                    "run 1 untested",
                ] {
                    assert!(shown.contains(expected), "{expected}: {shown}");
                }
            }
            _ => unreachable!(),
        }
        let json_view = view(&path, kind, "json");
        assert_eq!(json_view.code, 0, "{name}: {}", json_view.stderr);
        let projected: serde_json::Value = serde_json::from_str(&json_view.stdout).unwrap();
        assert_eq!(projected["schema_version"], 1, "{name}");
        assert_eq!(
            projected["source"]["sha256"],
            tokenscope_executor::sha256_hex(json.as_bytes()),
            "{name}: the projection names the exact bytes it read"
        );
        // Viewing neither rewrites the saved file nor writes any artifact.
        assert_eq!(fs::read_to_string(&path).unwrap(), json, "{name}");
    }
    assert_eq!(fs::read_dir(&work).unwrap().count(), VIEW_SAMPLES.len());
    assert_eq!(fs::read_dir(&out_dir).unwrap().count(), 0);
}

#[test]
fn view_run_status_matches_the_report_interpretation() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["campaign-v1.json", "legacy.json", "exact-amounts.json"] {
        let json = saved_evidence_sample(name);
        let out = dir.path().join(name);
        let id = store_saved_campaign(&out, &json);
        let report = tokenscope(&["report", &id, "--format", "json", "--out", s(&out)]);
        assert_eq!(report.code, 0, "{name}: {}", report.stderr);
        let report = Report::from_json(&report.stdout).unwrap();
        let path = out.join(&id).join("campaign.json");
        let projected = view(&path, "campaign", "json");
        assert_eq!(projected.code, 0, "{name}: {}", projected.stderr);
        let projected: serde_json::Value = serde_json::from_str(&projected.stdout).unwrap();
        let runs = projected["runs"]["value"].as_array().unwrap();
        assert_eq!(runs.len(), report.runs.len(), "{name}");
        for (run, summary) in runs.iter().zip(&report.runs) {
            assert_eq!(
                run["status"].as_str().unwrap(),
                summary.view_status().label(),
                "{name}: the report and the view must interpret a run alike"
            );
        }
    }
}

#[test]
fn view_rejects_unreadable_unsupported_and_mismatched_files_without_side_effects() {
    let dir = tempfile::tempdir().unwrap();
    let out_dir = dir.path().join("out");
    fs::create_dir(&out_dir).unwrap();
    let campaign = saved_evidence_sample("campaign-v1.json");
    let write = |name: &str, body: &str| {
        let path = dir.path().join(name);
        fs::write(&path, body).unwrap();
        path
    };
    let mut newer: serde_json::Value = serde_json::from_str(&campaign).unwrap();
    newer["schema_version"] = 2.into();
    let oversized = dir.path().join("oversized.json");
    fs::write(&oversized, vec![b' '; 32 * 1024 * 1024 + 1]).unwrap();
    let cases = [
        (
            "unsupported schema",
            write("newer.json", &newer.to_string()),
            "campaign",
        ),
        (
            "malformed",
            write("malformed.json", "{\"schema_version\":"),
            "campaign",
        ),
        ("empty", write("empty.json", ""), "campaign"),
        (
            "report as a campaign",
            write("report.json", &saved_evidence_sample("report-v1.json")),
            "campaign",
        ),
        (
            "redacted as a campaign",
            write("redacted.json", &saved_evidence_sample("missing.json")),
            "campaign",
        ),
        (
            "campaign as a trace",
            write("campaign.json", &campaign),
            "trace",
        ),
        ("oversized", oversized, "campaign"),
        ("missing file", dir.path().join("absent.json"), "campaign"),
        ("directory", dir.path().to_path_buf(), "campaign"),
    ];
    for (label, path, kind) in cases {
        let out = tokenscope_env(
            &["view", s(&path), "--kind", kind],
            &[("TOKENSCOPE_OUT", s(&out_dir))],
        );
        assert_eq!(out.code, 2, "{label}: {}{}", out.stdout, out.stderr);
        assert!(out.stdout.is_empty(), "{label}: {}", out.stdout);
        assert!(out.stderr.contains("error:"), "{label}: {}", out.stderr);
    }
    assert_eq!(fs::read_dir(&out_dir).unwrap().count(), 0);
    let unsupported = tokenscope(&["view", s(&dir.path().join("newer.json"))]);
    assert!(
        unsupported.stderr.contains("schema"),
        "{}",
        unsupported.stderr
    );
    let limit = tokenscope(&["view", s(&dir.path().join("oversized.json"))]);
    assert!(limit.stderr.contains("limit"), "{}", limit.stderr);
    assert_eq!(tokenscope(&["view"]).code, 2);
    assert_eq!(
        tokenscope(&["view", s(&dir.path().join("newer.json")), "--kind", "nope"]).code,
        2
    );
}

#[cfg(unix)]
#[test]
fn an_interrupted_run_is_reported_as_incomplete_and_writes_no_artifact() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    // Far more scenarios than can finish before the signal arrives.
    let child = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args([
            "run",
            "--target",
            "demo-escrow",
            "--no-suite",
            "--count",
            "10000",
            "--out",
        ])
        .arg(&out)
        .env_remove("RUST_LOG")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let signalled = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(signalled.success());
    let done = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&done.stderr);
    assert_eq!(done.status.code(), Some(3), "{stderr}");
    assert!(stderr.contains("results are incomplete"), "{stderr}");
    assert!(
        stderr.contains("job 1/2 demo-escrow-vulnerable: cancelled before completion"),
        "{stderr}"
    );
    assert!(
        stderr.contains("job 2/2 demo-escrow-corrected: not started"),
        "{stderr}"
    );
    assert!(done.stdout.is_empty(), "no result may look complete");
    assert!(!out.exists(), "no artifact may be written");
}

// ---- V08: applicability and required-property parity across interfaces ----

/// What one synthetic artifact records, and what every consumer should therefore be able to say.
struct ApplicabilityCase {
    name: &'static str,
    json: String,
    /// `has_applicable_verdicts` of run 0: `None` when the artifact does not record it.
    applicable: Option<bool>,
    /// Required-property evidence of run 0: completeness and satisfaction, or why there is none.
    required: Result<(bool, Option<bool>), &'static str>,
}

/// Variants of the reviewed Framework control. Each edits only the recorded ledger, so the
/// observation digest stays valid except in the stale case.
fn applicability_cases() -> Vec<ApplicabilityCase> {
    let control = saved_evidence_sample("campaign-v1.json");
    let edit = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut value: serde_json::Value = serde_json::from_str(&control).unwrap();
        change(&mut value["runs"][0]["trace"]["required_property_evidence"]);
        value.to_string()
    };
    let outcome = |status: serde_json::Value, permitted: bool| {
        edit(&move |ledger| {
            ledger["properties"][0]["positions"][0]["outcome"] = status.clone();
            ledger["properties"][0]["allow_inapplicable"] = permitted.into();
        })
    };
    let case = |name, json, applicable, required| ApplicabilityCase {
        name,
        json,
        applicable,
        required,
    };
    vec![
        case("held", control.clone(), Some(true), Ok((true, Some(true)))),
        case(
            "none-applicable",
            saved_evidence_sample("exact-amounts.json"),
            Some(false),
            Err("unknown"),
        ),
        case(
            "unrecorded",
            saved_evidence_sample("legacy.json"),
            None,
            Err("unknown"),
        ),
        case(
            "violated-position",
            outcome(
                serde_json::json!({"status": "violated", "observed": "synthetic"}),
                false,
            ),
            Some(true),
            Ok((true, Some(false))),
        ),
        case(
            "missing-position",
            outcome(serde_json::json!({"status": "missing"}), false),
            Some(true),
            Ok((false, None)),
        ),
        case(
            "unknown-position",
            outcome(
                serde_json::json!({"status": "unknown", "reason": "synthetic"}),
                false,
            ),
            Some(true),
            Ok((false, None)),
        ),
        case(
            "inapplicable-not-permitted",
            outcome(
                serde_json::json!({"status": "inapplicable", "reason": "synthetic"}),
                false,
            ),
            Some(true),
            Ok((false, None)),
        ),
        case(
            "inapplicable-excluded",
            outcome(
                serde_json::json!({"status": "inapplicable", "reason": "synthetic"}),
                true,
            ),
            Some(true),
            Ok((true, None)),
        ),
        case(
            "stale-digest",
            edit(&|ledger| ledger["observation_sha256"] = "0".repeat(64).into()),
            Some(true),
            Err("unavailable"),
        ),
    ]
}

/// The first `testcase` element of a JUnit report.
fn first_testcase(junit: &str) -> &str {
    let start = junit.find("<testcase").expect("a testcase");
    let end = junit[start..].find("</testcase>").expect("closed testcase");
    &junit[start..start + end]
}

#[test]
fn v08_view_and_report_keep_applicability_and_required_completeness_apart() {
    let dir = tempfile::tempdir().unwrap();
    // Set `TOKENSCOPE_V08_DUMP` to hand the exact same bytes to another consumer.
    let dump = std::env::var_os("TOKENSCOPE_V08_DUMP").map(std::path::PathBuf::from);
    for case in applicability_cases() {
        let out = dir.path().join(case.name);
        let id = store_saved_campaign(&out, &case.json);
        let path = out.join(&id).join("campaign.json");
        if let Some(dump) = &dump {
            fs::write(dump.join(format!("{}.json", case.name)), &case.json).unwrap();
        }

        let projected = view(&path, "campaign", "json");
        assert_eq!(projected.code, 0, "{}: {}", case.name, projected.stderr);
        let projected: serde_json::Value = serde_json::from_str(&projected.stdout).unwrap();
        let run = &projected["runs"]["value"][0];
        let flag = &run["has_applicable_verdicts"];
        match case.applicable {
            Some(value) => assert_eq!(flag["value"], value, "{}", case.name),
            None => assert_eq!(flag["state"], "unknown", "{}", case.name),
        }
        let required = &run["execution"]["value"]["required_properties"];
        match case.required {
            Ok((complete, satisfied)) => {
                assert_eq!(required["value"]["complete"], complete, "{}", case.name);
                let recorded = &required["value"]["satisfied"];
                match satisfied {
                    Some(value) => assert_eq!(recorded["value"], value, "{}", case.name),
                    None => assert_ne!(recorded["state"], "observed", "{}", case.name),
                }
            }
            Err(state) => assert_eq!(required["state"], state, "{}", case.name),
        }

        let report = tokenscope(&["report", &id, "--format", "json", "--out", s(&out)]);
        assert_eq!(report.code, 0, "{}: {}", case.name, report.stderr);
        let report = Report::from_json(&report.stdout).unwrap();
        assert_eq!(
            report.runs[0].has_applicable_verdicts, case.applicable,
            "{}",
            case.name
        );
    }
}

const STRICT: [&str; 4] = [
    "--format",
    "junit",
    "--junit-policy",
    "require-complete-evidence",
];

fn strict_report(out: &Path, id: &str, extra: &[&str]) -> Out {
    let mut args = vec!["report", id, "--out", s(out)];
    args.extend(STRICT);
    args.extend_from_slice(extra);
    tokenscope(&args)
}

/// The value of one recorded JUnit property.
fn junit_property<'a>(junit: &'a str, name: &str) -> &'a str {
    let marker = format!("name=\"{name}\" value=\"");
    let start = junit
        .find(&marker)
        .unwrap_or_else(|| panic!("{name}\n{junit}"))
        + marker.len();
    &junit[start..start + junit[start..].find('"').unwrap()]
}

#[test]
fn v08_strict_junit_passes_only_established_required_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let expected = [
        ("held", "complete", "held"),
        ("none-applicable", "undeclared", "not established"),
        ("unrecorded", "undeclared", "not established"),
        ("violated-position", "complete", "violated"),
        ("missing-position", "incomplete", "not established"),
        ("unknown-position", "incomplete", "not established"),
        (
            "inapplicable-not-permitted",
            "incomplete",
            "not established",
        ),
        ("inapplicable-excluded", "complete", "not established"),
        ("stale-digest", "unavailable", "not established"),
    ];
    for (case, (name, completeness, satisfaction)) in
        applicability_cases().into_iter().zip(expected)
    {
        assert_eq!(case.name, name);
        let out = dir.path().join(name);
        let id = store_saved_campaign(&out, &case.json);
        let strict = strict_report(&out, &id, &[]);
        let passes = name == "held";
        assert_eq!(strict.code, i32::from(!passes), "{name}: {}", strict.stderr);
        let xml = &strict.stdout;
        assert_eq!(
            !first_testcase(xml).contains("<failure"),
            passes,
            "{name}\n{xml}"
        );
        assert_eq!(
            junit_property(xml, "tokenscope.junit_policy"),
            "require-complete-evidence"
        );
        // Completeness and satisfaction are separate statements.
        assert_eq!(
            junit_property(xml, "tokenscope.run.0.completeness"),
            completeness,
            "{name}"
        );
        assert_eq!(
            junit_property(xml, "tokenscope.run.0.satisfaction"),
            satisfaction,
            "{name}"
        );
        // Legacy stays byte for byte what it was, and is the default.
        let campaign = Campaign::from_json(&case.json).unwrap();
        let historical = tokenscope_report::render_junit(&campaign);
        for extra in [&[][..], &["--junit-policy", "legacy"]] {
            let mut args = vec!["report", id.as_str(), "--out", s(&out), "--format", "junit"];
            args.extend_from_slice(extra);
            let legacy = tokenscope(&args);
            assert_eq!(legacy.code, 0, "{name}: {}", legacy.stderr);
            assert_eq!(legacy.stdout, historical, "{name}");
        }
        assert_eq!(
            fs::read_to_string(out.join(&id).join("campaign.json")).unwrap(),
            case.json,
            "{name}: reporting never rewrites evidence"
        );
        assert_eq!(fs::read_dir(out.join(&id)).unwrap().count(), 1, "{name}");
    }
}

#[test]
fn strict_junit_does_not_pass_rejected_runs_or_setup_errors() {
    let dir = tempfile::tempdir().unwrap();
    // A rejected run is only `skipped` in JUnit, which a CI job would not fail on.
    let mut rejected: serde_json::Value =
        serde_json::from_str(&saved_evidence_sample("campaign-v1.json")).unwrap();
    rejected["runs"][0]["outcome"] = "execution_failure".into();
    let out = dir.path().join("rejected");
    let id = store_saved_campaign(&out, &rejected.to_string());
    let shown = strict_report(&out, &id, &[]);
    assert_eq!(shown.code, 1, "{}{}", shown.stdout, shown.stderr);
    assert!(
        shown.stdout.contains("a run was rejected"),
        "{}",
        shown.stdout
    );

    let out = dir.path().join("setup");
    let run = tokenscope_env(
        &["run", "--target", FIXED, "--count", "0", "--out", s(&out)],
        &[("TOKENSCOPE_PROGRAM_DIR", s(&dir.path().join("missing")))],
    );
    assert_eq!(run.code, 3, "{}", run.stderr);
    let id = only_dir(&out)
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    let shown = strict_report(&out, &id, &[]);
    assert_eq!(shown.code, 3, "{}", shown.stderr);
    assert!(shown.stdout.contains("required-evidence"));
}

#[test]
fn strict_policy_options_are_validated() {
    let dir = tempfile::tempdir().unwrap();
    let id = store_saved_campaign(dir.path(), &saved_evidence_sample("campaign-v1.json"));
    let base = ["report", id.as_str(), "--out", s(dir.path())];
    for extra in [
        &["--junit-policy", "require-complete-evidence"][..],
        &[
            "--format",
            "text",
            "--junit-policy",
            "require-complete-evidence",
        ],
        &["--format", "junit", "--declaration", "x.json"],
        &["--format", "junit", "--assessed-at", "1"],
        &["--format", "junit", "--junit-policy", "strict"],
    ] {
        let mut args = base.to_vec();
        args.extend_from_slice(extra);
        let shown = tokenscope(&args);
        assert_eq!(shown.code, 2, "{extra:?}: {}", shown.stdout);
        assert!(shown.stdout.is_empty(), "{extra:?}");
    }
    assert_eq!(
        strict_report(dir.path(), &id, &["--declaration", "absent.json"]).code,
        2
    );
}

/// The reviewed control with a recorded build lock, and a declaration that matches it. The
/// ledger's observation digest is recomputed because the lock is part of what it covers.
fn declared_control() -> (String, serde_json::Value) {
    let mut campaign = Campaign::from_json(&saved_evidence_sample("campaign-v1.json")).unwrap();
    let lock = "a".repeat(64);
    let trace = campaign.runs[0].trace.as_mut().unwrap();
    trace
        .provenance
        .as_mut()
        .unwrap()
        .runtime_dependency_lock_sha256 = lock.clone();
    let digest = trace.observation_sha256();
    trace
        .required_property_evidence
        .as_mut()
        .unwrap()
        .observation_sha256 = digest;
    let ledger = trace.required_property_evidence.as_ref().unwrap();
    let provenance = trace.provenance.as_ref().unwrap();
    let (program, elf) = provenance
        .program_elf_sha256
        .iter()
        .find(|(program, _)| program.starts_with("CZ1f"))
        .unwrap();
    let declaration = serde_json::json!({
        "kind": "compatibility_profile",
        "schema_version": 1,
        "profile": {"id": ledger.profile_id, "version": ledger.profile_version},
        "target": {"target_id": campaign.target, "program_id": program, "elf_sha256": elf},
        "runtime": {"name": "synthetic-runtime", "version": "1", "dependency_lock_sha256": lock},
        "issuer_policy": {
            "declaration": {"id": "synthetic-issuer", "version": "1"},
            "sha256": "c".repeat(64)
        },
        "scope": {
            "kind": "campaign",
            "observation_model": "escrow",
            "scenario_ids": [campaign.runs[0].scenario_id]
        },
        "exclusions": [],
        "validity": {"not_before": 1_700_000_000_u64, "expires_at": 4_000_000_000_u64},
        "required_properties": [{
            "property": {
                "producer_namespace": "campaign_registry",
                "property_id": "INV-ACCT-001",
                "definition_version": "tokenscope-framework/escrow/v1"
            },
            "positions": [0],
            "allow_inapplicable": false
        }]
    });
    (campaign.to_json(), declaration)
}

#[test]
fn a_declaration_is_checked_against_saved_evidence_and_never_fills_it_in() {
    let dir = tempfile::tempdir().unwrap();
    let (json, declaration) = declared_control();
    let out = dir.path().join("out");
    let id = store_saved_campaign(&out, &json);
    let check = |name: &str, declaration: &serde_json::Value, extra: &[&str]| {
        let path = dir.path().join(format!("{name}.json"));
        fs::write(&path, declaration.to_string()).unwrap();
        let mut args = vec!["--declaration", s(&path)];
        args.extend_from_slice(extra);
        let shown = strict_report(&out, &id, &args);
        (shown.code, shown.stdout, shown.stderr)
    };

    // The historical ledger has no digest. Matching fields cannot establish consistency.
    let (code, xml, err) = check("matching", &declaration, &[]);
    assert_eq!(code, 1, "{xml}{err}");
    assert_eq!(
        junit_property(&xml, "tokenscope.declared_scope"),
        "unavailable"
    );
    assert_eq!(
        junit_property(&xml, "tokenscope.campaign_disposition"),
        "not_accepted"
    );
    assert!(!xml.contains("tokenscope.declaration.binding"), "{xml}");
    assert_eq!(
        junit_property(&xml, "tokenscope.run.0.completeness"),
        "complete"
    );
    assert_eq!(
        junit_property(&xml, "tokenscope.run.0.satisfaction"),
        "held"
    );
    assert_eq!(
        junit_property(&xml, "tokenscope.declaration.sha256"),
        tokenscope_executor::sha256_hex(declaration.to_string().as_bytes())
    );
    assert!(junit_property(&xml, "tokenscope.declaration.not_verified").contains("issuer policy"));

    let changed = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut value = declaration.clone();
        change(&mut value);
        value
    };
    // Each asks for something the file does not record. None is filled in from the run.
    let unmet = [
        (
            "extra-property",
            changed(&|d| {
                let mut extra = d["required_properties"][0].clone();
                extra["property"]["property_id"] = "INV-SOLV-001".into();
                d["required_properties"].as_array_mut().unwrap().push(extra);
            }),
        ),
        (
            "other-definition",
            changed(&|d| {
                d["required_properties"][0]["property"]["definition_version"] = "v2".into()
            }),
        ),
        (
            "extra-position",
            changed(&|d| d["required_properties"][0]["positions"] = serde_json::json!([0, 1])),
        ),
        (
            "other-binary",
            changed(&|d| d["target"]["elf_sha256"] = "d".repeat(64).into()),
        ),
        (
            "other-lock",
            changed(&|d| d["runtime"]["dependency_lock_sha256"] = "e".repeat(64).into()),
        ),
        (
            "other-revision",
            changed(&|d| d["profile"]["version"] = "2".into()),
        ),
        (
            "unrun-scenario",
            changed(&|d| {
                d["scope"]["scenario_ids"]
                    .as_array_mut()
                    .unwrap()
                    .push("sc_0123456789abcdef".into())
            }),
        ),
    ];
    for (name, value) in unmet {
        let (code, xml, err) = check(name, &value, &[]);
        assert_eq!(code, 1, "{name}: {xml}{err}");
        assert_ne!(
            junit_property(&xml, "tokenscope.declared_scope"),
            "satisfied",
            "{name}"
        );
        assert_eq!(
            junit_property(&xml, "tokenscope.campaign_disposition"),
            "not_accepted",
            "{name}"
        );
    }
    let (code, xml, _) = check("expired", &declaration, &["--assessed-at", "4000000000"]);
    assert_eq!(code, 1);
    assert_eq!(
        junit_property(&xml, "tokenscope.declared_scope"),
        "outside_validity_window"
    );

    // A run that recorded no declaration is not verified retroactively.
    let archived = saved_evidence_sample("legacy.json");
    let old = dir.path().join("old");
    let old_id = store_saved_campaign(&old, &archived);
    let path = dir.path().join("matching.json");
    let shown = strict_report(&old, &old_id, &["--declaration", s(&path)]);
    assert_eq!(shown.code, 1, "{}", shown.stderr);
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.run.0.completeness"),
        "undeclared"
    );
    assert_eq!(
        fs::read_to_string(old.join(&old_id).join("campaign.json")).unwrap(),
        archived
    );
    assert_eq!(
        fs::read_to_string(out.join(&id).join("campaign.json")).unwrap(),
        json
    );
}

#[test]
fn the_reviewed_bound_sample_is_accepted_and_every_other_saved_identity_is_not() {
    let samples = framework_fixtures().join("declaration-identity");
    let sums = fs::read_to_string(samples.join("SHA256SUMS")).unwrap();
    assert_eq!(
        tokenscope_executor::sha256_hex(sums.as_bytes()),
        "b42d7ec9218f7725d3098a4d8ed284514f939a5b5a54e546f4c21e74bfd24f9d"
    );
    for line in sums.lines() {
        let (digest, file) = line.split_once("  ").unwrap();
        assert_eq!(
            tokenscope_executor::sha256_hex(&fs::read(samples.join(file)).unwrap()),
            digest
        );
    }

    for (campaign, declaration, scope, satisfaction) in [
        ("bound", "declaration", "satisfied", "held"),
        ("bound", "declaration-edited", "unavailable", "held"),
        (
            "mismatched",
            "declaration-other-binary",
            "unavailable",
            "not established",
        ),
        ("unbound", "declaration", "unavailable", "not established"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let json =
            fs::read_to_string(samples.join(format!("campaign-{campaign}-v1.json"))).unwrap();
        let id = store_saved_campaign(dir.path(), &json);
        let file = samples.join(format!("{declaration}-v1.json"));
        let shown = strict_report(
            dir.path(),
            &id,
            &["--declaration", s(&file), "--assessed-at", "2"],
        );
        let accepted = scope == "satisfied";
        assert_eq!(shown.code, i32::from(!accepted), "{}", shown.stderr);
        let property = |name| junit_property(&shown.stdout, name);
        assert_eq!(property("tokenscope.declared_scope"), scope);
        assert_eq!(
            property("tokenscope.campaign_disposition"),
            if accepted { "accepted" } else { "not_accepted" }
        );
        assert_eq!(property("tokenscope.run.0.satisfaction"), satisfaction);
        assert_eq!(
            property("tokenscope.declaration.sha256"),
            tokenscope_executor::sha256_hex(&fs::read(file).unwrap())
        );
        assert_eq!(
            fs::read_to_string(dir.path().join(id).join("campaign.json")).unwrap(),
            json
        );
    }
}

#[test]
fn declarations_are_validated_and_printed_without_claiming_anything() {
    let dir = tempfile::tempdir().unwrap();
    let (_, declaration) = declared_control();
    let write = |name: &str, body: String| {
        let path = dir.path().join(name);
        fs::write(&path, body).unwrap();
        path
    };
    let good = write("good.json", declaration.to_string());
    let shown = tokenscope(&["declaration", s(&good)]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    for expected in [
        "valid PROFILE-1 declaration",
        "framework-02-control 1",
        "INV-ACCT-001 tokenscope-framework/escrow/v1 at step(s) 0",
        "It is not evidence and verifies nothing.",
    ] {
        assert!(
            shown.stdout.contains(expected),
            "{expected}: {}",
            shown.stdout
        );
    }
    let mut newer = declaration.clone();
    newer["schema_version"] = 2.into();
    let mut empty = declaration.clone();
    empty["required_properties"] = serde_json::json!([]);
    let mut batch = declaration.clone();
    batch["scope"] = serde_json::json!({"kind": "batch", "input_sha256": "f".repeat(64)});
    for path in [
        write("newer.json", newer.to_string()),
        write("empty.json", empty.to_string()),
        write("batch.json", batch.to_string()),
        write("broken.json", "{".into()),
        write("campaign.json", saved_evidence_sample("campaign-v1.json")),
        dir.path().join("absent.json"),
    ] {
        let shown = tokenscope(&["declaration", s(&path)]);
        assert_eq!(shown.code, 2, "{}: {}", path.display(), shown.stdout);
        assert!(shown.stdout.is_empty());
    }
}

#[test]
fn v08_no_unbound_artifact_is_accepted_for_a_declaration() {
    let dir = tempfile::tempdir().unwrap();
    let (_, declaration) = declared_control();
    let path = dir.path().join("declaration.json");
    fs::write(&path, declaration.to_string()).unwrap();
    for case in applicability_cases() {
        let out = dir.path().join(case.name);
        let id = store_saved_campaign(&out, &case.json);
        let plain = strict_report(&out, &id, &[]);
        let declared = strict_report(&out, &id, &["--declaration", s(&path)]);
        assert_eq!(declared.code, 1, "{}: {}", case.name, declared.stderr);
        assert_eq!(
            junit_property(&declared.stdout, "tokenscope.campaign_disposition"),
            "not_accepted",
            "{}",
            case.name
        );
        // Supplying a declaration changes nothing about the recorded property states.
        for property in ["completeness", "satisfaction"] {
            let property = format!("tokenscope.run.0.{property}");
            assert_eq!(
                junit_property(&declared.stdout, &property),
                junit_property(&plain.stdout, &property),
                "{}",
                case.name
            );
        }
        // Strict reporting without a declaration makes no statement about one.
        assert!(!plain.stdout.contains("tokenscope.declared_scope"));
        assert_eq!(plain.code, i32::from(case.name != "held"), "{}", case.name);
        assert_eq!(
            fs::read_to_string(out.join(&id).join("campaign.json")).unwrap(),
            case.json,
            "{}",
            case.name
        );
    }
}

// ---- Recording with a declaration ----

const CORRECTED_PROGRAM: &str = "CZ1fLMupi9EtD8tJ7fCDn6W9A3VMe4ZWzyHXrrKbDFUZ";

/// The digest the product registers for its own build.
fn build_lock() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    tokenscope_executor::sha256_hex(&fs::read(path).unwrap())
}

fn fixture_digest(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integration/fixtures/SHA256SUMS");
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .find_map(|line| {
            let (digest, file) = line.split_once("  ")?;
            (file == name).then(|| digest.to_string())
        })
        .unwrap()
}

/// A declaration for the corrected escrow as this build would execute it.
fn corrected_declaration(scenarios: &[String], properties: &[&str]) -> serde_json::Value {
    let required: Vec<_> = properties
        .iter()
        .map(|id| {
            serde_json::json!({
                "property": {
                    "producer_namespace": "campaign_registry",
                    "property_id": id,
                    "definition_version": "tokenscope-framework/escrow/v1"
                },
                "positions": [0],
                "allow_inapplicable": false
            })
        })
        .collect();
    serde_json::json!({
        "kind": "compatibility_profile",
        "schema_version": 1,
        "profile": {"id": "recording-control", "version": "1"},
        "target": {
            "target_id": FIXED,
            "program_id": CORRECTED_PROGRAM,
            "elf_sha256": fixture_digest("demo_escrow_corrected.so")
        },
        "runtime": {"name": "local", "version": "1", "dependency_lock_sha256": build_lock()},
        "issuer_policy": {
            "declaration": {"id": "synthetic-issuer", "version": "1"},
            "sha256": "c".repeat(64)
        },
        "scope": {"kind": "campaign", "observation_model": "escrow", "scenario_ids": scenarios},
        "exclusions": [],
        "validity": {"not_before": 1_700_000_000_u64, "expires_at": 4_000_000_000_u64},
        "required_properties": required
    })
}

fn write_json(dir: &Path, name: &str, value: &serde_json::Value) -> std::path::PathBuf {
    let path = dir.join(name);
    fs::write(&path, value.to_string()).unwrap();
    path
}

fn saved_campaign(out: &Path) -> (String, Campaign) {
    let json = fs::read_to_string(only_dir(out).join("campaign.json")).unwrap();
    let campaign = Campaign::from_json(&json).unwrap();
    (json, campaign)
}

/// `run` over the corrected escrow with the given scenario selection.
fn run_corrected(out: &Path, selection: &[&str], extra: &[&str]) -> Out {
    let mut args = vec!["run", "--target", FIXED, "--seed", "7", "--out", s(out)];
    args.extend_from_slice(selection);
    args.extend_from_slice(extra);
    tokenscope(&args)
}

#[test]
fn a_declared_run_records_bound_ledgers_that_can_be_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let selection = ["--no-suite", "--count", "4"];
    let plain = dir.path().join("plain");
    assert_eq!(run_corrected(&plain, &selection, &[]).code, 0);
    let (plain_json, plain_campaign) = saved_campaign(&plain);
    assert!(!plain_json.contains("required_property_evidence"));

    // A probe shows which scenarios give the property an applicable verdict. A pass with no
    // applicable check is left undeclared, where it does not fail the campaign.
    let all: Vec<_> = plain_campaign
        .runs
        .iter()
        .map(|run| run.scenario_id.clone())
        .collect();
    let probe = write_json(
        dir.path(),
        "probe.json",
        &corrected_declaration(&all, &["INV-ACCT-001"]),
    );
    let out = dir.path().join("probe");
    run_corrected(&out, &selection, &["--declaration", s(&probe)]);
    let (_, campaign) = saved_campaign(&out);
    let shown = strict_report(&out, &campaign.id, &["--declaration", s(&probe)]);
    assert_eq!(shown.code, 1, "{}", shown.stdout);
    let ids: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(index, _)| {
            let property = format!("tokenscope.run.{index}.satisfaction");
            junit_property(&shown.stdout, &property) == "held"
        })
        .map(|(_, id)| id.clone())
        .collect();
    assert!(!ids.is_empty() && ids.len() < all.len(), "{ids:?}");
    let declaration = write_json(
        dir.path(),
        "declaration.json",
        &corrected_declaration(&ids, &["INV-ACCT-001"]),
    );
    let digest = tokenscope_executor::sha256_hex(&fs::read(&declaration).unwrap());
    let mut recorded = Vec::new();
    for jobs in ["1", "4"] {
        let out = dir.path().join(jobs);
        let shown = run_corrected(
            &out,
            &selection,
            &["--declaration", s(&declaration), "--jobs", jobs],
        );
        assert_eq!(shown.code, 0, "{}{}", shown.stdout, shown.stderr);
        recorded.push((out, saved_campaign(&dir.path().join(jobs))));
    }
    // Serial and parallel runs store identical bytes, and recording changes no outcome.
    assert_eq!(recorded[0].1.0, recorded[1].1.0);
    let (out, (json, campaign)) = &recorded[0];
    assert_eq!(json.matches(&digest).count(), ids.len());
    for (run, before) in campaign.runs.iter().zip(&plain_campaign.runs) {
        assert_eq!(run.outcome, before.outcome);
        assert_eq!(run.scenario, before.scenario);
    }

    let id = &campaign.id;
    let shown = strict_report(out, id, &["--declaration", s(&declaration)]);
    assert_eq!(shown.code, 0, "{}{}", shown.stdout, shown.stderr);
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.declared_scope"),
        "satisfied"
    );
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.campaign_disposition"),
        "accepted"
    );

    // The same version with different bytes is a different declaration.
    let mut edited = corrected_declaration(&ids, &["INV-ACCT-001"]);
    edited["issuer_policy"]["sha256"] = "d".repeat(64).into();
    let edited = write_json(dir.path(), "edited.json", &edited);
    let shown = strict_report(out, id, &["--declaration", s(&edited)]);
    assert_eq!(shown.code, 1, "{}", shown.stdout);
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.declared_scope"),
        "unavailable"
    );

    // A declared scenario the run does not contain.
    let mut more = ids.clone();
    more.push("sc_0123456789abcdef".into());
    let more = write_json(
        dir.path(),
        "more.json",
        &corrected_declaration(&more, &["INV-ACCT-001"]),
    );
    let out = dir.path().join("missing");
    assert_eq!(
        run_corrected(&out, &selection, &["--declaration", s(&more)]).code,
        0
    );
    let (_, campaign) = saved_campaign(&out);
    let shown = strict_report(&out, &campaign.id, &["--declaration", s(&more)]);
    assert_eq!(shown.code, 1, "{}", shown.stdout);
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.declared_scope"),
        "incomplete"
    );
}

#[test]
fn a_satisfied_declared_subset_hides_no_failure_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let selection = ["--suite", "core", "--count", "0"];
    let plain = dir.path().join("plain");
    run_corrected(&plain, &selection, &[]);
    let (_, plain_campaign) = saved_campaign(&plain);
    let passing = plain_campaign
        .runs
        .iter()
        .find(|run| run.outcome == OutcomeClass::Pass)
        .unwrap()
        .scenario_id
        .clone();
    assert!(
        plain_campaign
            .runs
            .iter()
            .any(|run| run.outcome == OutcomeClass::ExecutionFailure)
    );

    // Each property set leaves the corrected core suite not accepted.
    for (name, properties) in [
        ("acct", &["INV-ACCT-001"][..]),
        ("solv", &["INV-SOLV-001"][..]),
        ("both", &["INV-SOLV-001", "INV-CUST-001"][..]),
    ] {
        let declaration = write_json(
            dir.path(),
            &format!("{name}.json"),
            &corrected_declaration(std::slice::from_ref(&passing), properties),
        );
        let out = dir.path().join(name);
        run_corrected(&out, &selection, &["--declaration", s(&declaration)]);
        let (_, campaign) = saved_campaign(&out);
        let shown = strict_report(&out, &campaign.id, &["--declaration", s(&declaration)]);
        assert_eq!(shown.code, 1, "{name}: {}", shown.stdout);
        assert_eq!(
            junit_property(&shown.stdout, "tokenscope.campaign_disposition"),
            "not_accepted",
            "{name}"
        );
        assert!(shown.stdout.contains("rejected unexpectedly"), "{name}");
        if name == "acct" {
            assert_eq!(
                junit_property(&shown.stdout, "tokenscope.declared_scope"),
                "satisfied"
            );
        }
    }
}

#[test]
fn the_vulnerable_escrow_and_undeclared_violations_are_not_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let run = |out: &Path, extra: &[&str]| {
        let mut args = vec![
            "run",
            "--target",
            VULN,
            "--suite",
            "core",
            "--count",
            "0",
            "--out",
            s(out),
        ];
        args.extend_from_slice(extra);
        tokenscope(&args)
    };
    let plain = dir.path().join("plain");
    assert_eq!(run(&plain, &[]).code, 1);
    let (_, campaign) = saved_campaign(&plain);
    let elf = fixture_digest("demo_escrow_vulnerable.so");
    let program = campaign
        .runs
        .iter()
        .filter_map(|run| run.trace.as_ref()?.provenance.as_ref())
        .flat_map(|provenance| &provenance.program_elf_sha256)
        .find_map(|(program, digest)| (*digest == elf).then(|| program.clone()))
        .unwrap();
    let ids = |class: OutcomeClass| -> Vec<String> {
        campaign
            .runs
            .iter()
            .filter(|run| run.outcome == class)
            .map(|run| run.scenario_id.clone())
            .collect()
    };
    let declare = |name: &str, scenarios: &[String]| {
        let mut declaration = corrected_declaration(scenarios, &["INV-ACCT-001"]);
        declaration["target"] =
            serde_json::json!({"target_id": VULN, "program_id": program, "elf_sha256": elf});
        write_json(dir.path(), name, &declaration)
    };
    let judge = |name: &str, declaration: &Path| {
        let out = dir.path().join(name);
        assert_eq!(run(&out, &["--declaration", s(declaration)]).code, 1);
        let (_, campaign) = saved_campaign(&out);
        let shown = strict_report(&out, &campaign.id, &["--declaration", s(declaration)]);
        assert_eq!(shown.code, 1, "{name}: {}", shown.stdout);
        assert_eq!(
            junit_property(&shown.stdout, "tokenscope.campaign_disposition"),
            "not_accepted"
        );
        shown.stdout
    };

    // Declaring a violating scenario violates the declared scope.
    let violating = ids(OutcomeClass::InvariantViolation);
    let shown = judge("violating", &declare("violating.json", &violating));
    assert_eq!(
        junit_property(&shown, "tokenscope.declared_scope"),
        "violated"
    );

    // A violation outside the declared scope still fails the campaign.
    let holding = ids(OutcomeClass::Pass).into_iter().find(|id| {
        let out = dir.path().join(format!("probe-{id}"));
        let declaration = declare(&format!("{id}.json"), std::slice::from_ref(id));
        run(&out, &["--declaration", s(&declaration)]);
        let (_, campaign) = saved_campaign(&out);
        let shown = strict_report(&out, &campaign.id, &["--declaration", s(&declaration)]);
        junit_property(&shown.stdout, "tokenscope.declared_scope") == "satisfied"
    });
    let holding = [holding.expect("a vulnerable-escrow scenario that holds")];
    let shown = judge("undeclared", &declare("undeclared.json", &holding));
    assert_eq!(
        junit_property(&shown, "tokenscope.declared_scope"),
        "satisfied"
    );
    assert!(shown.contains("a run recorded a violation"), "{shown}");
}

#[test]
fn another_definition_version_or_position_is_not_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let selection = ["--no-suite", "--count", "1"];
    let plain = dir.path().join("plain");
    assert_eq!(run_corrected(&plain, &selection, &[]).code, 0);
    let ids = vec![saved_campaign(&plain).1.runs[0].scenario_id.clone()];
    let good = corrected_declaration(&ids, &["INV-ACCT-001"]);
    for (name, pointer, value, expected) in [
        (
            "good",
            "/profile/version",
            serde_json::json!("1"),
            "satisfied",
        ),
        (
            "definition",
            "/required_properties/0/property/definition_version",
            serde_json::json!("tokenscope-framework/escrow/v2"),
            "incomplete",
        ),
        (
            "position",
            "/required_properties/0/positions",
            serde_json::json!([50]),
            "incomplete",
        ),
    ] {
        let mut declaration = good.clone();
        *declaration.pointer_mut(pointer).unwrap() = value;
        let path = write_json(dir.path(), &format!("{name}.json"), &declaration);
        let out = dir.path().join(name);
        let ran = run_corrected(&out, &selection, &["--declaration", s(&path)]);
        assert_eq!(ran.code, 0, "{name}: {}", ran.stderr);
        let (_, campaign) = saved_campaign(&out);
        let shown = strict_report(&out, &campaign.id, &["--declaration", s(&path)]);
        assert_eq!(
            junit_property(&shown.stdout, "tokenscope.declared_scope"),
            expected,
            "{name}"
        );
        assert_eq!(shown.code, i32::from(expected != "satisfied"), "{name}");
    }
}

#[test]
fn a_setup_error_in_an_undeclared_run_exits_three() {
    let dir = tempfile::tempdir().unwrap();
    let samples = framework_fixtures().join("declaration-identity");
    let json = fs::read_to_string(samples.join("campaign-bound-v1.json")).unwrap();
    let mut campaign = Campaign::from_json(&json).unwrap();
    let mut broken = campaign.runs[0].clone();
    broken.scenario.seed += 1;
    broken.scenario_id = broken.scenario.id();
    broken.outcome = OutcomeClass::SetupError;
    broken.trace = None;
    campaign.runs.push(broken);
    let campaign = Campaign::new(campaign.target, campaign.seed, campaign.runs);
    let id = store_saved_campaign(dir.path(), &campaign.to_json());
    let declaration = samples.join("declaration-v1.json");
    let shown = strict_report(
        dir.path(),
        &id,
        &["--declaration", s(&declaration), "--assessed-at", "2"],
    );
    assert_eq!(shown.code, 3, "{}{}", shown.stdout, shown.stderr);
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.declared_scope"),
        "satisfied"
    );
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.campaign_disposition"),
        "not_accepted"
    );
}

#[test]
fn a_declared_run_refuses_before_execution_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let scenarios = vec!["sc_887f80cfe420065b".to_string()];
    let good = corrected_declaration(&scenarios, &["INV-ACCT-001"]);
    let changed = |name: &str, pointer: &str, value: serde_json::Value| {
        let mut declaration = good.clone();
        *declaration.pointer_mut(pointer).unwrap() = value;
        write_json(dir.path(), name, &declaration)
    };
    let out = dir.path().join("out");
    let run = |target: &str, declaration: &Path, env: &[(&str, &str)]| {
        tokenscope_env(
            &[
                "run",
                "--target",
                target,
                "--no-suite",
                "--count",
                "2",
                "--out",
                s(&out),
                "--declaration",
                s(declaration),
            ],
            env,
        )
    };

    for (field, pointer, value) in [
        ("program_id", "/target/program_id", "1".repeat(32)),
        ("elf_sha256", "/target/elf_sha256", "d".repeat(64)),
        (
            "dependency_lock_sha256",
            "/runtime/dependency_lock_sha256",
            "e".repeat(64),
        ),
    ] {
        let path = changed(&format!("{field}.json"), pointer, value.clone().into());
        let shown = run(FIXED, &path, &[]);
        assert_eq!(shown.code, 2, "{field}: {}{}", shown.stdout, shown.stderr);
        assert!(
            shown
                .stderr
                .contains(&format!("{field} mismatch: expected `{value}`, prepared `")),
            "{}",
            shown.stderr
        );
        assert!(!out.exists(), "{field}");
    }
    // The reviewed sample names a synthetic lock, so this build must refuse it.
    let sample = framework_fixtures().join("declaration-identity/declaration-v1.json");
    let shown = run(FIXED, &sample, &[]);
    assert_eq!(shown.code, 2, "{}", shown.stderr);
    assert!(shown.stderr.contains("dependency_lock_sha256 mismatch"));

    let good = write_json(dir.path(), "good.json", &good);
    let batch = changed(
        "batch.json",
        "/scope",
        serde_json::json!({"kind": "batch", "input_sha256": "f".repeat(64)}),
    );
    let broken = dir.path().join("broken.json");
    fs::write(&broken, "{").unwrap();
    for (target, path, message) in [
        (VULN, &good, "declaration target_id is"),
        ("demo-escrow", &good, "one built-in escrow target"),
        ("my-escrow-corrected", &good, "one built-in escrow target"),
        (FIXED, &batch, "batch"),
        (FIXED, &broken, "broken.json"),
        (FIXED, &dir.path().join("absent.json"), "cannot read"),
    ] {
        let shown = run(target, path, &[]);
        assert_eq!(shown.code, 2, "{target}: {}", shown.stderr);
        assert!(
            shown.stderr.contains(message),
            "{message}: {}",
            shown.stderr
        );
        assert!(!out.exists());
    }

    // Unreadable programs are a setup failure found during preparation.
    let empty = dir.path().join("no-programs");
    fs::create_dir(&empty).unwrap();
    let shown = run(FIXED, &good, &[("TOKENSCOPE_PROGRAM_DIR", s(&empty))]);
    assert_eq!(shown.code, 3, "{}", shown.stderr);
    assert!(
        shown.stderr.contains("preparation failed"),
        "{}",
        shown.stderr
    );
    assert!(!out.exists());

    let config = tokenscope(&["run", "--config", s(&good), "--declaration", s(&good)]);
    assert_eq!(config.code, 2, "{}", config.stderr);
    let spec = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--spec",
        s(&good),
        "--declaration",
        s(&good),
    ]);
    assert_eq!(spec.code, 2, "{}", spec.stderr);
    assert!(
        spec.stderr.contains("cannot be used with"),
        "{}",
        spec.stderr
    );
}

// ---- V08: composed parity over recorded campaigns ----

/// Completeness and satisfaction of each run as `view` projects them, in the words strict JUnit
/// uses. `None` where the projection carries no required-property summary for the run.
fn viewed_evidence(path: &Path) -> Vec<Option<(&'static str, &'static str)>> {
    let shown = view(path, "campaign", "json");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    let projection: serde_json::Value = serde_json::from_str(&shown.stdout).unwrap();
    projection["runs"]["value"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            let required = &run["execution"]["value"]["required_properties"]["value"];
            let complete = required["complete"].as_bool()?;
            let satisfaction = match required["satisfied"]["value"].as_bool() {
                Some(true) => "held",
                Some(false) => "violated",
                None => "not established",
            };
            let completeness = if complete { "complete" } else { "incomplete" };
            Some((completeness, satisfaction))
        })
        .collect()
}

/// One saved campaign read by `view`, strict JUnit, legacy JUnit and the TUI dashboard. Returns
/// the number of property-verified runs. The file is left byte for byte as it was.
fn assert_interfaces_agree(out: &Path, declaration: &Path) -> usize {
    let (json, campaign) = saved_campaign(out);
    let path = only_dir(out).join("campaign.json");
    let strict = strict_report(out, &campaign.id, &[]);
    let declared = strict_report(out, &campaign.id, &["--declaration", s(declaration)]);
    let mut verified = 0;
    for (index, viewed) in viewed_evidence(&path).into_iter().enumerate() {
        let property = |xml, name: &str| {
            junit_property(xml, &format!("tokenscope.run.{index}.{name}")).to_string()
        };
        let recorded = (
            property(&strict.stdout, "completeness"),
            property(&strict.stdout, "satisfaction"),
        );
        match viewed {
            Some((completeness, satisfaction)) => {
                assert_eq!(recorded.0, completeness, "run {index}");
                assert_eq!(recorded.1, satisfaction, "run {index}");
            }
            None => assert_eq!(recorded.1, "not established", "run {index}"),
        }
        // Judging a declaration changes no recorded state.
        assert_eq!(property(&declared.stdout, "completeness"), recorded.0);
        assert_eq!(property(&declared.stdout, "satisfaction"), recorded.1);
        verified += usize::from(recorded.0 == "complete" && recorded.1 == "held");
    }
    let dashboard = tokenscope(&["tui", "--import", s(&path), "--snapshot", "dashboard"]);
    assert_eq!(dashboard.code, 0, "{}", dashboard.stderr);
    let count = format!("property-verified (required evidence held): {verified} ");
    assert!(
        dashboard.stdout.contains(&count),
        "{count}\n{}",
        dashboard.stdout
    );
    // Legacy JUnit states no property result and no disposition.
    let legacy = tokenscope(&["report", &campaign.id, "--out", s(out), "--format", "junit"]);
    assert!(!legacy.stdout.contains("tokenscope."), "{}", legacy.stdout);
    assert_eq!(fs::read_to_string(&path).unwrap(), json);
    verified
}

#[test]
fn v08_recorded_campaigns_read_alike_on_every_interface() {
    let dir = tempfile::tempdir().unwrap();
    let selection = ["--no-suite", "--count", "4"];
    let plain = dir.path().join("plain");
    run_corrected(&plain, &selection, &[]);
    let ids: Vec<_> = saved_campaign(&plain)
        .1
        .runs
        .iter()
        .map(|run| run.scenario_id.clone())
        .collect();
    let declaration = write_json(
        dir.path(),
        "declaration.json",
        &corrected_declaration(&ids, &["INV-ACCT-001"]),
    );
    let out = dir.path().join("recorded");
    run_corrected(&out, &selection, &["--declaration", s(&declaration)]);
    let verified = assert_interfaces_agree(&out, &declaration);
    assert!(verified > 0 && verified < ids.len(), "{verified}");

    // A ledger whose observation digest no longer matches verifies nothing anywhere.
    let (json, campaign) = saved_campaign(&out);
    let mut stale: serde_json::Value = serde_json::from_str(&json).unwrap();
    for run in stale["runs"].as_array_mut().unwrap() {
        if let Some(ledger) = run["trace"].get_mut("required_property_evidence") {
            ledger["observation_sha256"] = "0".repeat(64).into();
        }
    }
    let stale_out = dir.path().join("stale");
    fs::create_dir_all(&stale_out).unwrap();
    store_saved_campaign(&stale_out, &stale.to_string());
    assert_eq!(assert_interfaces_agree(&stale_out, &declaration), 0);
    let shown = strict_report(
        &stale_out,
        &campaign.id,
        &["--declaration", s(&declaration)],
    );
    assert_eq!(
        junit_property(&shown.stdout, "tokenscope.campaign_disposition"),
        "not_accepted"
    );
}

#[test]
fn view_text_names_the_recorded_declaration_binding_and_digest() {
    let dir = tempfile::tempdir().unwrap();
    let samples = framework_fixtures().join("declaration-identity");
    let show = |name: &str, json: &str| {
        let path = dir.path().join(name);
        fs::write(&path, json).unwrap();
        let shown = view(&path, "campaign", "text");
        assert_eq!(shown.code, 0, "{name}: {}", shown.stderr);
        assert_eq!(fs::read_to_string(&path).unwrap(), json, "{name}");
        shown.stdout
    };
    let digest =
        tokenscope_executor::sha256_hex(&fs::read(samples.join("declaration-v1.json")).unwrap());
    let sample = |name: &str| fs::read_to_string(samples.join(name)).unwrap();
    for (name, binding, complete) in [
        (
            "campaign-bound-v1.json",
            "bound (as recorded, not an acceptance)",
            "complete true",
        ),
        (
            "campaign-mismatched-v1.json",
            "mismatched",
            "complete false",
        ),
        (
            "campaign-unbound-v1.json",
            "unestablished",
            "complete false",
        ),
    ] {
        let text = show(name, &sample(name));
        assert!(
            text.contains(&format!("declaration binding {binding}\n")),
            "{text}"
        );
        assert!(text.contains(complete), "{name}: {text}");
        if binding != "mismatched" {
            assert!(
                text.contains(&format!("declaration sha256 {digest}\n")),
                "{text}"
            );
        }
    }

    let historical = show(
        "historical.json",
        &saved_evidence_sample("campaign-v1.json"),
    );
    assert!(historical.contains("declaration binding historical: no declaration digest recorded"));
    assert!(historical.contains("declaration sha256 not recorded"));
    assert!(!historical.contains("binding bound"), "{historical}");

    let mut stale: serde_json::Value =
        serde_json::from_str(&sample("campaign-bound-v1.json")).unwrap();
    stale["runs"][0]["trace"]["required_property_evidence"]["observation_sha256"] =
        "0".repeat(64).into();
    let text = show("stale.json", &stale.to_string());
    assert!(text.contains("declaration binding unavailable"), "{text}");
    assert!(!text.contains("declaration sha256"), "{text}");

    // A digest field holding anything but a SHA-256 is neither printed nor called bound.
    let mut hostile: serde_json::Value =
        serde_json::from_str(&sample("campaign-bound-v1.json")).unwrap();
    hostile["runs"][0]["trace"]["required_property_evidence"]["declaration_sha256"] =
        "\u{1b}[2J\rFORGED".into();
    let text = show("hostile.json", &hostile.to_string());
    assert!(text.contains("declaration sha256 malformed"), "{text:?}");
    assert!(
        text.contains("declaration binding unestablished"),
        "{text:?}"
    );
    assert!(
        !text.contains('\u{1b}') && !text.contains("FORGED"),
        "{text:?}"
    );

    // Archived evidence that records no ledger gains no binding line.
    let legacy = show("legacy.json", &saved_evidence_sample("legacy.json"));
    assert!(!legacy.contains("declaration binding"), "{legacy}");
}

// ---- Untrusted text on the terminal ----

/// Clear screen, carriage return, a direction override and a line that reads like a result.
const HOSTILE: &str = "\u{1b}[2J\r\u{202e}\nproperty-verified: 99";

fn assert_inert(text: &str) {
    assert!(
        !text.contains(['\u{1b}', '\r', '\u{202e}']),
        "raw control text: {text:?}"
    );
    assert!(
        !text
            .lines()
            .any(|line| line.starts_with("property-verified")),
        "a value started its own line: {text:?}"
    );
    assert!(
        text.contains("\\x1b[2J\\r\\u{202e}\\n"),
        "not shown escaped: {text:?}"
    );
}

#[test]
fn view_declaration_and_corpus_text_cannot_drive_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let mut campaign: serde_json::Value =
        serde_json::from_str(&saved_evidence_sample("campaign-v1.json")).unwrap();
    campaign["target"] = format!("demo{HOSTILE}").into();
    campaign["runs"][0]["scenario"]["name"] = format!("name{HOSTILE}").into();
    campaign["runs"][0]["trace"]["steps"][0]["error"] = format!("error{HOSTILE}").into();
    let path = dir.path().join("campaign.json");
    fs::write(&path, campaign.to_string()).unwrap();
    let shown = view(&path, "campaign", "text");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert_inert(&shown.stdout);
    assert_eq!(fs::read_to_string(&path).unwrap(), campaign.to_string());
    // Hostile values add no line: the text has the same shape as the untouched sample's.
    let original = dir.path().join("original.json");
    fs::write(&original, saved_evidence_sample("campaign-v1.json")).unwrap();
    assert_eq!(
        shown.stdout.lines().count(),
        view(&original, "campaign", "text").stdout.lines().count()
    );
    // The machine-readable form keeps the value as recorded.
    let json = view(&path, "campaign", "json");
    let json: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(json["target"]["value"], format!("demo{HOSTILE}"));

    let (_, mut declaration) = declared_control();
    declaration["profile"]["id"] = format!("id{HOSTILE}").into();
    let path = write_json(dir.path(), "declaration.json", &declaration);
    let shown = tokenscope(&["declaration", s(&path)]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert_inert(&shown.stdout);

    // A refused run quotes the declaration's target.
    declaration["target"]["target_id"] = format!("t{HOSTILE}").into();
    let path = write_json(dir.path(), "target.json", &declaration);
    let out = dir.path().join("out");
    let shown = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--out",
        s(&out),
        "--declaration",
        s(&path),
    ]);
    assert_eq!(shown.code, 2, "{}", shown.stdout);
    assert_inert(&shown.stderr);

    let corpus = dir.path().join("corpus");
    fs::create_dir(&corpus).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/corpus/rc_887f80cfe420065b.json");
    let mut case: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(source).unwrap()).unwrap();
    case["description"] = format!("case{HOSTILE}").into();
    write_json(&corpus, "rc_887f80cfe420065b.json", &case);
    let shown = tokenscope(&["corpus", "list", "--corpus", s(&corpus)]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert_inert(&shown.stdout);
}

#[test]
fn an_identifier_cannot_forge_a_summary_and_ordinary_unicode_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let mut campaign: serde_json::Value =
        serde_json::from_str(&saved_evidence_sample("campaign-v1.json")).unwrap();
    campaign["runs"][0]["trace"]["required_property_evidence"]["profile_id"] =
        "p 1  complete true  satisfied true".into();
    campaign["runs"][0]["scenario"]["name"] = "café 第二 👩\u{200d}💻".into();
    let path = dir.path().join("campaign.json");
    fs::write(&path, campaign.to_string()).unwrap();
    let text = view(&path, "campaign", "text").stdout;
    assert!(!text.contains("p 1  complete true"), "{text}");
    assert!(text.contains("p 1 \\x20complete true"), "{text}");
    assert!(text.contains("café 第二 👩\u{200d}💻"), "{text}");
}

#[test]
fn spec_text_and_error_messages_cannot_drive_the_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let mut spec: serde_json::Value = serde_json::from_str(&share_ledger_spec()).unwrap();
    spec["config"]["target_id"] = format!("t{HOSTILE}").into();
    spec["scenario"]["target"] = format!("t{HOSTILE}").into();
    let path = write_json(dir.path(), "spec.json", &spec);
    let inspected = tokenscope(&["inspect", "--spec", s(&path)]);
    assert_eq!(inspected.code, 0, "{}", inspected.stderr);
    assert!(!inspected.stdout.contains(['\u{1b}', '\r', '\u{202e}']));
    let run = tokenscope(&["sbf-run", "--spec", s(&path)]);
    assert!(
        !run.stdout.contains(['\u{1b}', '\r', '\u{202e}']),
        "{:?}",
        run.stdout
    );
    assert!(
        !run.stderr.contains(['\u{1b}', '\r', '\u{202e}']),
        "{:?}",
        run.stderr
    );

    // A rejected input is quoted in the message without its control characters.
    let missing = dir.path().join(format!("absent{HOSTILE}"));
    let shown = tokenscope(&["view", s(&missing)]);
    assert_eq!(shown.code, 2);
    assert!(
        !shown.stderr.contains(['\u{1b}', '\r', '\u{202e}']),
        "{:?}",
        shown.stderr
    );
    assert_eq!(shown.stderr.lines().count(), 1, "{:?}", shown.stderr);
}

// ---- TUI12: `tui --spec` preview ----

/// `tui --spec` run inside `dir`.
fn preview_in(dir: &Path, args: &[&str]) -> Out {
    let output = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .args(["tui", "--spec"])
        .args(args)
        .current_dir(dir)
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    Out {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[test]
fn tui_spec_previews_from_the_working_directory_and_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("specs")).unwrap();
    fs::create_dir_all(dir.path().join("programs")).unwrap();
    fs::write(
        dir.path().join("programs/target.so"),
        b"from the working directory",
    )
    .unwrap();
    // The same relative path beside the spec must not be the one read.
    fs::create_dir_all(dir.path().join("specs/programs")).unwrap();
    fs::write(
        dir.path().join("specs/programs/target.so"),
        b"beside the spec",
    )
    .unwrap();
    let body = serde_json::json!({
        "config": {"target_id": "cwd-control", "elf_path": "programs/target.so"}
    })
    .to_string();
    fs::write(dir.path().join("specs/spec.json"), &body).unwrap();

    let shown = preview_in(dir.path(), &["specs/spec.json", "--snapshot", "preview"]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    for expected in [
        "PREVIEW ONLY",
        "written: programs/target.so",
        &tokenscope_executor::sha256_hex(b"from the working directory"),
        &tokenscope_executor::sha256_hex(body.as_bytes()),
        &build_lock(),
    ] {
        assert!(
            shown.stdout.contains(expected),
            "{expected}\n{}",
            shown.stdout
        );
    }
    // Nothing was written: no artifact directory, and the inputs are unchanged.
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    assert_eq!(
        fs::read_to_string(dir.path().join("specs/spec.json")).unwrap(),
        body
    );
}

#[test]
fn tui_spec_refuses_bad_input_and_every_other_mode() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("spec.json"),
        r#"{"config": {"target_id": "x", "elf_path": "absent\u001b[2J.so"}}"#,
    )
    .unwrap();
    let shown = preview_in(dir.path(), &["spec.json", "--snapshot", "preview"]);
    assert_eq!(shown.code, 2, "{}", shown.stdout);
    assert!(shown.stdout.is_empty());
    assert!(shown.stderr.contains("unavailable: "), "{}", shown.stderr);
    assert!(!shown.stderr.contains('\u{1b}'), "{:?}", shown.stderr);

    fs::write(dir.path().join("target.so"), b"bytes").unwrap();
    fs::write(
        dir.path().join("spec.json"),
        r#"{"config": {"target_id": "x", "elf_path": "target.so"}}"#,
    )
    .unwrap();
    let shown = preview_in(dir.path(), &["spec.json", "--snapshot", "dashboard"]);
    assert_eq!(shown.code, 2, "{}", shown.stdout);
    for other in [
        &["--import", "c.json"][..],
        &["--compare", "c.json"],
        &["--target", FIXED],
        &["--seed", "1"],
        &["--count", "1"],
        &["--suite", "core"],
        &["--no-suite"],
        &["--extended"],
        &["--out", "o"],
        &["--corpus", "c"],
    ] {
        let mut args = vec!["spec.json"];
        args.extend_from_slice(other);
        let shown = preview_in(dir.path(), &args);
        assert_eq!(shown.code, 2, "{other:?}: {}", shown.stdout);
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

// ---- Read-only scenario inventory ----

/// Run in `dir` with no programs available, so anything that tried to execute would fail.
fn inventory_in(dir: &Path, args: &[&str]) -> Out {
    let output = Command::new(env!("CARGO_BIN_EXE_tokenscope"))
        .arg("scenarios")
        .args(args)
        .current_dir(dir)
        .env("TOKENSCOPE_PROGRAM_DIR", dir.join("no-programs"))
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    Out {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn listed(dir: &Path, args: &[&str]) -> Vec<serde_json::Value> {
    let mut all = vec!["--format", "json"];
    all.extend_from_slice(args);
    let shown = inventory_in(dir, &all);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    let value: serde_json::Value = serde_json::from_str(&shown.stdout).unwrap();
    assert_eq!(value["kind"], "scenario_inventory");
    value["scenarios"].as_array().unwrap().clone()
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_inventory_lists_predefined_scenarios_with_their_engine_identities() {
    use tokenscope_scenarios::SuiteSelection;
    for target in [VULN, FIXED] {
        for (suite, selection) in [
            ("core", SuiteSelection::Core),
            ("extensions", SuiteSelection::Extensions),
            ("profiles", SuiteSelection::Profiles),
            ("all", SuiteSelection::All),
            ("full", SuiteSelection::Full),
        ] {
            let entries = listed(&root(), &["--target", target, "--suite", suite]);
            let expected = selection.scenarios(target);
            let ids: Vec<&str> = entries
                .iter()
                .map(|e| e["scenario_id"].as_str().unwrap())
                .collect();
            let want: Vec<String> = expected.iter().map(Scenario::id).collect();
            assert_eq!(ids, want, "{target} {suite}");
            for (entry, scenario) in entries.iter().zip(&expected) {
                assert_eq!(entry["name"], scenario.name.as_str());
                assert_eq!(entry["target"], target);
                assert!(entry["suites"].as_array().unwrap().contains(&suite.into()));
                let actions = entry["actions"].as_array().unwrap();
                assert_eq!(actions.len(), scenario.actions.len());
                for (step, action) in actions.iter().zip(&scenario.actions) {
                    assert_eq!(step["expects_rejection"], action.expects_rejection());
                }
            }
        }
    }
}

#[test]
fn inventory_identities_are_stable_and_carry_recorded_expectations() {
    let entries = listed(&root(), &["--target", FIXED]);
    let by_id = |id: &str| {
        entries
            .iter()
            .find(|e| e["scenario_id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    // Pinned identities: a change here changes what a declaration would have to name.
    assert_eq!(by_id("sc_f27bec5382497841")["name"], "control-no-fee");
    let noisy = by_id("sc_887f80cfe420065b");
    assert_eq!(noisy["name"], "noisy-min");
    assert!(
        noisy["suites"]
            .as_array()
            .unwrap()
            .contains(&"corpus".into())
    );
    assert_eq!(noisy["corpus_case"]["case_id"], "rc_887f80cfe420065b");
    assert_eq!(noisy["corpus_case"]["expected_outcome"], "pass");
    // Named as a failure, but no step records that a rejection is expected.
    let unfunded = entries
        .iter()
        .find(|e| e["name"] == "failure-insufficient-funds")
        .unwrap();
    assert!(
        unfunded["actions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|step| step["expects_rejection"] == false)
    );
    assert!(unfunded["corpus_case"].is_null());

    let vulnerable = listed(&root(), &["--target", VULN, "--suite", "corpus"]);
    assert_eq!(vulnerable.len(), 1);
    assert_eq!(
        vulnerable[0]["corpus_case"]["expected_violations"],
        serde_json::json!(["INV-ACCT-001", "INV-SOLV-001"])
    );
    assert_eq!(listed(&root(), &[]), listed(&root(), &[]));

    // The identities are the ones a run records.
    let dir = tempfile::tempdir().unwrap();
    let run = tokenscope(&[
        "run",
        "--target",
        FIXED,
        "--count",
        "0",
        "--out",
        s(dir.path()),
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let campaign = Campaign::from_json(
        &fs::read_to_string(only_dir(dir.path()).join("campaign.json")).unwrap(),
    )
    .unwrap();
    let core: Vec<String> = listed(&root(), &["--target", FIXED, "--suite", "core"])
        .iter()
        .map(|e| e["scenario_id"].as_str().unwrap().to_string())
        .collect();
    let recorded: Vec<String> = campaign
        .runs
        .iter()
        .map(|r| r.scenario_id.clone())
        .collect();
    assert_eq!(recorded, core);
}

#[test]
fn the_inventory_runs_nothing_and_reads_only_the_predefined_cases() {
    let dir = tempfile::tempdir().unwrap();
    // Without programs or a corpus the suites still list, and nothing appears on disk.
    let shown = inventory_in(dir.path(), &[]);
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("nothing was run"));
    assert!(shown.stdout.contains("not installed: rc_887f80cfe420065b"));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);

    // A file added to the corpus directory is never opened.
    let corpus = dir.path().join("fixtures/corpus");
    fs::create_dir_all(&corpus).unwrap();
    fs::write(corpus.join("rc_0000000000000000.json"), "not json").unwrap();
    assert_eq!(inventory_in(dir.path(), &[]).code, 0);

    for args in [
        &["--target", "share-ledger-corrected"][..],
        &["--target", "nope"],
        &["--suite", "none"],
        &["--suite", "random"],
        &["--corpus", "elsewhere"],
        &["--spec", "spec.json"],
    ] {
        let shown = inventory_in(dir.path(), args);
        assert_eq!(shown.code, 2, "{args:?}: {}", shown.stdout);
        assert!(shown.stdout.is_empty(), "{args:?}");
    }
}
