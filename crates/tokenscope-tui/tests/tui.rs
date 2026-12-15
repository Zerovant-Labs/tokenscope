//! TUI tests: key handling on the pure state machine, rendering of every screen from real engine
//! results (via ratatui's TestBackend), and consistency with the engine and report outputs.

use std::path::{Path, PathBuf};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokenscope_core::Engine;
use tokenscope_model::OutcomeClass;
use tokenscope_report::{Report, render_json};
use tokenscope_tui::{
    App, Command, Options, Screen,
    driver::{execute, load_corpus},
    render_to_string,
    runner::{RunEvent, build_scenarios, spawn},
};

const VULN: &str = "demo-escrow-vulnerable";
const FIXED: &str = "demo-escrow-corrected";

fn opts(target: &str, out: PathBuf) -> Options {
    Options {
        target: target.into(),
        seed: 0,
        count: 0,
        suite: tokenscope_scenarios::SuiteSelection::Core,
        extended: false,
        out_dir: out,
        corpus_dir: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/corpus"),
        program_dir: None,
    }
}

fn finish(app: &mut App, rx: std::sync::mpsc::Receiver<RunEvent>) {
    while app.running {
        app.apply(rx.recv().expect("runner event"));
    }
}

fn finished_app(target: &str, out: PathBuf) -> App {
    let mut app = App::new(opts(target, out));
    load_corpus(&mut app);
    let rx = spawn(
        app.opts.target.clone(),
        0,
        0,
        tokenscope_scenarios::SuiteSelection::Core,
        false,
        None,
    );
    finish(&mut app, rx);
    app
}

fn key(c: KeyCode) -> KeyEvent {
    KeyEvent::new(c, KeyModifiers::NONE)
}

fn press(app: &mut App, code: KeyCode) {
    app.handle_key(key(code));
}

fn fresh() -> App {
    App::new(opts(VULN, PathBuf::from("unused")))
}

#[test]
fn digits_tab_and_backtab_switch_screens() {
    let mut app = fresh();
    for (i, s) in Screen::ALL.iter().enumerate() {
        press(
            &mut app,
            KeyCode::Char(char::from_digit(i as u32 + 1, 10).unwrap()),
        );
        assert_eq!(app.screen, *s);
    }
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.screen, Screen::Dashboard, "tab wraps around");
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.screen, Screen::Help, "backtab wraps around");
    press(&mut app, KeyCode::Char('2'));
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.screen, Screen::Help);
    assert_eq!(Screen::parse("findings"), Some(Screen::Findings));
    assert_eq!(Screen::parse("7"), Some(Screen::Corpus));
    assert_eq!(Screen::parse("nope"), None);
}

#[test]
fn quit_keys() {
    let mut a = fresh();
    press(&mut a, KeyCode::Char('q'));
    assert!(a.should_quit);
    let mut b = fresh();
    b.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(b.should_quit);
}

#[test]
fn filter_mode_captures_text_and_does_not_quit() {
    let mut app = fresh();
    press(&mut app, KeyCode::Char('2'));
    press(&mut app, KeyCode::Char('/'));
    assert!(app.filtering);
    for c in "q2fee".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    assert_eq!(app.filter, "q2fee");
    assert!(!app.should_quit && app.screen == Screen::Scenarios);
    press(&mut app, KeyCode::Backspace);
    assert_eq!(app.filter, "q2fe");
    press(&mut app, KeyCode::Enter);
    assert!(
        !app.filtering && app.filter == "q2fe",
        "enter keeps the filter"
    );
    press(&mut app, KeyCode::Char('/'));
    press(&mut app, KeyCode::Esc);
    assert!(
        !app.filtering && app.filter.is_empty(),
        "esc clears the filter"
    );
    // Ctrl-C quits even while filtering.
    press(&mut app, KeyCode::Char('/'));
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.should_quit);
}

#[test]
fn target_toggle_and_rerun_request_side_effects_without_executing() {
    let mut app = fresh();
    press(&mut app, KeyCode::Char('t'));
    assert_eq!(app.opts.target, FIXED);
    assert_eq!(app.pending, Some(Command::Rerun));
    app.pending = None;
    press(&mut app, KeyCode::Char('t'));
    assert_eq!(app.opts.target, VULN);
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(app.pending, Some(Command::Rerun));
}

#[test]
fn export_is_refused_until_the_campaign_finishes() {
    let mut app = fresh();
    press(&mut app, KeyCode::Char('e'));
    assert_eq!(app.pending, None);
    assert!(app.status.contains("still running"));
}

#[test]
fn selection_is_clamped_and_empty_lists_are_safe() {
    let mut app = fresh();
    press(&mut app, KeyCode::Char('2'));
    for _ in 0..5 {
        press(&mut app, KeyCode::Down);
    }
    assert_eq!(app.selected, 0, "no rows yet");
    assert!(app.selected_run().is_none() && app.selected_finding().is_none());
    // Every screen renders safely with no data at all, at awkward sizes too.
    for s in Screen::ALL {
        app.screen = s;
        for (w, h) in [(1, 1), (10, 3), (40, 10), (80, 24), (200, 60)] {
            let _ = render_to_string(&app, w, h);
        }
    }
}

#[test]
fn live_state_matches_engine_and_report_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let app = finished_app(VULN, dir.path().to_path_buf());
    let campaign = app.campaign.clone().expect("finished");

    // The TUI shows exactly what the engine produces for the same scenarios.
    let expected = Engine::new().run_campaign(
        VULN,
        0,
        &build_scenarios(VULN, 0, 0, tokenscope_scenarios::SuiteSelection::Core),
    );
    assert_eq!(campaign, expected);
    assert_eq!(app.runs, expected.runs);

    // Findings in the TUI equal findings in the JSON report.
    let report: Report = serde_json::from_str(&render_json(&campaign)).unwrap();
    let tui: Vec<_> = app.findings().into_iter().cloned().collect();
    assert_eq!(tui, report.findings);
    assert!(!tui.is_empty());
}

fn text(app: &App, screen: Screen) -> String {
    let mut a = App::new(app.opts.clone());
    a.runs = app.runs.clone();
    a.total = app.total;
    a.campaign = app.campaign.clone();
    a.running = false;
    a.corpus_cases = app.corpus_cases.clone();
    a.filter = app.filter.clone();
    a.selected = app.selected;
    a.screen = screen;
    render_to_string(&a, 160, 60)
}

#[test]
fn every_screen_renders_real_results() {
    let dir = tempfile::tempdir().unwrap();
    let app = finished_app(VULN, dir.path().to_path_buf());
    let campaign = app.campaign.clone().unwrap();
    let t = campaign.totals();

    let d = text(&app, Screen::Dashboard);
    assert!(d.contains(&campaign.id) && d.contains(VULN));
    assert!(d.contains(&format!("invariant violations: {}", t.invariant_violations)));
    assert!(d.contains(&format!("findings: {}", t.findings)));
    assert!(d.contains(&format!("{0}/{0} scenarios (finished)", app.runs.len())));

    let s = text(&app, Screen::Scenarios);
    for r in &app.runs {
        assert!(s.contains(&r.scenario.name), "missing {}", r.scenario.name);
    }
    assert!(
        s.contains("invariant-violation") && s.contains("pass") && s.contains("execution-failure")
    );

    // Execution inspector for the first scenario with a fee deposit.
    let e = text(&app.with_state("fee-2pct-deposit", 0), Screen::Execution);
    assert!(
        e.contains("fee-2pct-deposit") && e.contains("step 0: Deposit { amount: 1000 }"),
        "{e}"
    );
    assert!(e.contains("vault=980 withheld=20 recorded=1000"), "{e}");
    assert!(
        e.contains("Program log: Instruction: TransferChecked") || e.contains("log:"),
        "{e}"
    );

    let f = text(&app, Screen::Findings);
    assert!(f.contains("INV-ACCT-001") && f.contains("INV-SOLV-001"));
    let first = campaign.findings().next().unwrap();
    assert!(f.contains(&first.id));

    let tk = text(&app.with_state("fee-2pct-deposit", 0), Screen::TokenConfig);
    assert!(
        tk.contains("TransferFeeConfig: 200 bp") && tk.contains("vault owner: escrow PDA"),
        "{tk}"
    );

    let iv = text(&app.with_state("fee-2pct-deposit", 0), Screen::Invariants);
    assert!(
        iv.contains("INV-ACCT-001") && iv.contains("preconditions"),
        "{iv}"
    );

    let c = text(&app, Screen::Corpus);
    assert!(
        c.contains("Regression corpus (2)") && c.contains("rc_"),
        "{c}"
    );

    let r = text(&app, Screen::Reports);
    assert!(r.contains(&campaign.id) && r.contains("Press e to export"));

    let h = text(&app, Screen::Help);
    assert!(
        h.contains("Shortcuts")
            && h.contains("Limitations")
            && h.contains("not proof of exploitability")
    );
}

trait WithState {
    fn with_state(&self, filter: &str, selected: usize) -> App;
}

impl WithState for App {
    fn with_state(&self, filter: &str, selected: usize) -> App {
        let mut a = App::new(self.opts.clone());
        a.runs = self.runs.clone();
        a.campaign = self.campaign.clone();
        a.running = false;
        a.filter = filter.into();
        a.selected = selected;
        a
    }
}

#[test]
fn filter_narrows_the_scenario_list() {
    let dir = tempfile::tempdir().unwrap();
    let base = finished_app(FIXED, dir.path().to_path_buf());
    let mut app = base.with_state("zero-amount", 0);
    app.screen = Screen::Scenarios;
    let out = render_to_string(&app, 140, 30);
    assert!(
        out.contains("zero-amount-deposit") && !out.contains("large-amount"),
        "{out}"
    );
    assert_eq!(app.visible_runs().len(), 1);
    app.filter = "pass".into(); // matches on outcome label too
    assert!(app.visible_runs().len() >= 5);
}

#[test]
fn export_and_corpus_replay_perform_real_work() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = finished_app(VULN, dir.path().join("out"));
    press(&mut app, KeyCode::Char('e'));
    assert_eq!(app.pending, Some(Command::Export));
    let cmd = app.pending.take().unwrap();
    assert!(execute(&mut app, cmd).is_none());
    let a = app.artifacts.clone().expect("artifacts");
    assert!(a.campaign.exists() && a.report_json.exists() && !a.findings.is_empty());
    assert!(app.status.starts_with("exported to"));
    app.screen = Screen::Reports;
    assert!(render_to_string(&app, 160, 40).contains(&a.report_json.display().to_string()));

    app.screen = Screen::Corpus;
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    let Some(Command::ReplayCase(id)) = app.pending.take() else {
        panic!("expected replay request")
    };
    execute(&mut app, Command::ReplayCase(id.clone()));
    assert!(app.corpus_results[&id].ok, "{:?}", app.corpus_results[&id]);
    assert!(render_to_string(&app, 160, 40).contains("PASS"));
}

#[test]
fn rerun_with_toggled_target_produces_the_corrected_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = finished_app(VULN, dir.path().to_path_buf());
    assert!(app.campaign.as_ref().unwrap().totals().invariant_violations > 0);
    press(&mut app, KeyCode::Char('t'));
    let cmd = app.pending.take().unwrap();
    let rx = execute(&mut app, cmd).expect("new runner");
    assert!(app.running && app.runs.is_empty() && app.campaign.is_none());
    finish(&mut app, rx);
    let c = app.campaign.unwrap();
    assert_eq!(c.target, FIXED);
    assert_eq!(c.totals().invariant_violations, 0);
    assert!(c.runs.iter().any(|r| r.outcome == OutcomeClass::Pass));
}

#[test]
fn extended_mode_and_profiles_suite_render_13_invariants_and_extensions() {
    let dir = tempfile::tempdir().unwrap();
    let mut o = opts(FIXED, dir.path().join("out"));
    o.suite = tokenscope_scenarios::SuiteSelection::Profiles;
    o.extended = true;

    let mut app = App::new(o.clone());
    load_corpus(&mut app);
    let rx = spawn(
        o.target.clone(),
        o.seed,
        o.count,
        o.suite,
        o.extended,
        o.program_dir.clone(),
    );
    finish(&mut app, rx);

    // Dashboard displays suite & extended invariant count.
    let dash = text(&app, Screen::Dashboard);
    assert!(
        dash.contains("suite: Profiles") && dash.contains("invariants: extended (13)"),
        "{dash}"
    );

    // Scenarios list displays mint extensions for profile scenarios.
    let sc = text(&app, Screen::Scenarios);
    assert!(
        sc.contains("profile-rwa-regulated-mint")
            && sc.contains("[pausable,default_account_state,permanent_delegate]"),
        "{sc}"
    );

    // TokenConfig displays all configured extensions for the RWA regulated mint profile.
    let tk = text(
        &app.with_state("profile-rwa-regulated-mint", 0),
        Screen::TokenConfig,
    );
    assert!(
        tk.contains("DefaultAccountState: frozen=true")
            && tk.contains("Pausable")
            && tk.contains("PermanentDelegate"),
        "{tk}"
    );

    // Findings include extended invariants (INV-ZERO-001 alongside INV-CUST-001).
    let fd = text(&app, Screen::Findings);
    assert!(
        fd.contains("INV-ZERO-001") && fd.contains("INV-CUST-001"),
        "{fd}"
    );

    // Invariants screen lists all 13 invariants and evaluates extended verdicts on traces.
    let mut inv_app = app.with_state("profile-micro-fee-dust-truncation", 0);
    inv_app.screen = Screen::Invariants;
    inv_app.invariant_sel = 6; // ZERO_001 (index 6 in extended_catalog)
    let iv = render_to_string(&inv_app, 160, 60);
    assert!(
        iv.contains("Invariants (13 extended)")
            && iv.contains("INV-ZERO-001")
            && iv.contains("INV-HOOK-001")
            && iv.contains("VIOLATED - observed:"),
        "{iv}"
    );

    // Help displays extended settings, all 13 invariant IDs, and the `x` shortcut.
    let hp = text(&app, Screen::Help);
    assert!(
        hp.contains("invariants: extended (13)")
            && hp.contains("INV-HOOK-001")
            && hp.contains("toggle 6/13 invariants"),
        "{hp}"
    );

    // Reports show Markdown & SARIF exports alongside JSON/text.
    press(&mut app, KeyCode::Char('e'));
    let cmd = app.pending.take().unwrap();
    assert!(execute(&mut app, cmd).is_none());
    app.screen = Screen::Reports;
    let rp = render_to_string(&app, 160, 40);
    assert!(rp.contains("MD report:") && rp.contains("SARIF:"), "{rp}");

    // Toggling `x` switches back to core (6) and clamps invariant_sel safely.
    inv_app.invariant_sel = 12;
    press(&mut inv_app, KeyCode::Char('x'));
    assert!(!inv_app.opts.extended);
    assert!(inv_app.invariant_sel < 6);
    assert_eq!(inv_app.pending, Some(Command::Rerun));
}

#[test]
fn help_documents_mode_trust_runtime_cancellation_limits_and_schema() {
    // Needs no fixtures: the help screen renders from options alone.
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(opts(VULN, dir.path().to_path_buf()));
    app.screen = Screen::Help;
    let h = render_to_string(&app, 170, 120);
    for needle in [
        "program dir: default (TOKENSCOPE_PROGRAM_DIR, else target/sbf-programs)",
        "Mode and trust boundary",
        "Live mode starts a campaign",
        "--snapshot <screen>",
        "no network requests and opens no listener",
        "Opening saved campaigns or reports is not implemented",
        "Runtime and features",
        "pinned Mollusk SVM",
        "fault injection (test-only): off",
        "There is no cancel key",
        "A scenario in progress is not interrupted",
        "Export is refused until the campaign finishes",
        "at most 10,000",
        "sets no wall-clock, memory or output limit",
        "Schema compatibility",
        "stay unknown",
    ] {
        assert!(h.contains(needle), "missing {needle:?}\n{h}");
    }
    assert!(
        h.contains(&format!(
            "schema_version {}",
            tokenscope_model::SCHEMA_VERSION
        )),
        "{h}"
    );
    // The documented shortcuts and limitations are still present.
    assert!(h.contains("Shortcuts") && h.contains("not proof of exploitability"));
}

#[test]
fn help_sections_are_reachable_by_scrolling_a_small_terminal() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(opts(VULN, dir.path().to_path_buf()));
    app.screen = Screen::Help;
    let top = render_to_string(&app, 140, 30);
    assert!(
        top.contains("Settings") && !top.contains("Schema compatibility"),
        "{top}"
    );
    app.scroll = 40;
    let bottom = render_to_string(&app, 140, 30);
    assert!(bottom.contains("Schema compatibility"), "{bottom}");
}

#[test]
fn documented_absence_of_a_cancel_key_matches_key_handling() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(opts(VULN, dir.path().to_path_buf()));
    for c in ['c', 'a', 'C'] {
        press(&mut app, KeyCode::Char(c));
        assert!(!app.should_quit, "{c} must not quit");
        assert!(app.pending.is_none(), "{c} must not request a side effect");
    }
}

// ---- Read-only import of saved campaigns (TUI10) ----

use tokenscope_model::{
    ModelError,
    evidence_view::{EvidenceKind, ImportedEvidence},
    trace::evidence_sha256,
};
use tokenscope_report::import_evidence;

/// SHA-256 of the Framework VIEW-1 sample manifest recorded in COMPOSE-1.
const SAVED_EVIDENCE_MANIFEST_SHA256: &str =
    "37f9a8d5a5adf3492dd6b53cb6a7089c9821e0043d0b5c69fcc33a9c0bc22733";

/// One reviewed sample from the pinned Framework checkout, after checking the manifest digest
/// and the sample's own digest.
fn saved_sample(name: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let components = std::fs::read_to_string(root.join("integration/components.toml")).unwrap();
    let revision = components
        .split("[framework]")
        .nth(1)
        .and_then(|section| section.lines().find_map(|l| l.strip_prefix("rev = \"")))
        .and_then(|line| line.strip_suffix('"'))
        .expect("framework revision in the integration manifest");
    let dir = root
        .join("target/components/framework")
        .join(revision)
        .join("fixtures/saved-evidence");
    let manifest =
        std::fs::read(dir.join("manifest.json")).expect("bootstrap the pinned Framework samples");
    assert_eq!(evidence_sha256(&manifest), SAVED_EVIDENCE_MANIFEST_SHA256);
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
    let bytes = std::fs::read(dir.join(name)).unwrap();
    assert_eq!(evidence_sha256(&bytes), expected);
    String::from_utf8(bytes).unwrap()
}

fn saved_app(name: &str) -> App {
    let imported = import_evidence(EvidenceKind::Campaign, &saved_sample(name)).unwrap();
    App::from_saved(imported).unwrap()
}

#[test]
fn saved_campaigns_import_and_render_every_screen_without_running() {
    // An escrow control with a held property, an archived v1 campaign and generic observations.
    for (name, runs) in [
        ("campaign-v1.json", 1),
        ("legacy.json", 3),
        ("exact-amounts.json", 1),
    ] {
        let mut app = saved_app(name);
        assert!(app.is_read_only(), "{name}");
        assert!(!app.running, "{name}");
        assert_eq!(app.runs.len(), runs, "{name}");
        assert_eq!(app.total, runs, "{name}");
        assert!(app.pending.is_none(), "{name}");
        let id = app.campaign.as_ref().unwrap().id.clone();
        assert!(app.status.contains("read-only"), "{name}: {}", app.status);
        for screen in Screen::ALL {
            app.screen = screen;
            let shown = render_to_string(&app, 140, 40);
            assert!(shown.contains(screen.title()), "{name} {screen:?}");
        }
        app.screen = Screen::Dashboard;
        assert!(render_to_string(&app, 140, 40).contains(&id), "{name}");
    }
    let legacy = saved_app("legacy.json");
    assert_eq!(legacy.findings().len(), 4);
}

#[test]
fn a_saved_view_never_requests_a_run_export_or_replay() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = saved_app("legacy.json");
    app.opts.out_dir = dir.path().to_path_buf();
    let (target, runs, extended) = (app.opts.target.clone(), app.runs.len(), app.opts.extended);
    for screen in Screen::ALL {
        app.screen = screen;
        for code in ['r', 't', 'x', 'e', 'p'] {
            press(&mut app, KeyCode::Char(code));
            assert!(app.pending.is_none(), "{screen:?} {code}");
            assert!(app.status.contains("read-only") || code == 'p', "{code}");
        }
        press(&mut app, KeyCode::Enter);
        assert!(app.pending.is_none(), "{screen:?} enter");
    }
    assert_eq!(app.opts.target, target, "t must not switch the target");
    assert_eq!(app.opts.extended, extended, "x must not change the mode");
    assert_eq!(app.runs.len(), runs);
    assert!(!app.running);

    // Even a command queued by other code is refused, and nothing is written.
    for cmd in [
        Command::Rerun,
        Command::Export,
        Command::ReplayCase("anything".into()),
    ] {
        assert!(execute(&mut app, cmd).is_none());
        assert!(app.status.contains("read-only"));
    }
    assert!(app.artifacts.is_none());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);

    // Navigation and quitting still work.
    app.screen = Screen::Scenarios;
    press(&mut app, KeyCode::Down);
    assert_eq!(app.selected, 1);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.should_quit);
}

#[test]
fn saved_import_rejects_unsupported_malformed_oversized_and_other_kinds() {
    let campaign = saved_sample("campaign-v1.json");
    let mut newer: serde_json::Value = serde_json::from_str(&campaign).unwrap();
    newer["schema_version"] = 2.into();
    let error = |input: &str| import_evidence(EvidenceKind::Campaign, input).unwrap_err();
    assert!(matches!(
        error(&newer.to_string()),
        ModelError::UnsupportedSchema { found: 2, .. }
    ));
    assert!(matches!(
        error("{\"schema_version\":"),
        ModelError::Malformed(_)
    ));
    assert!(matches!(error(""), ModelError::Malformed(_)));
    let oversized = " ".repeat(32 * 1024 * 1024 + 1);
    assert!(error(&oversized).to_string().contains("32 MiB"));
    // A redacted report is not a campaign, and a report cannot be shown as one either.
    assert!(import_evidence(EvidenceKind::Campaign, &saved_sample("missing.json")).is_err());

    let report: ImportedEvidence =
        import_evidence(EvidenceKind::Report, &saved_sample("report-v1.json")).unwrap();
    assert!(App::from_saved(report).is_err());
    let batch = import_evidence(EvidenceKind::Batch, &saved_sample("batch-v1.json")).unwrap();
    assert!(App::from_saved(batch).is_err());
}

#[test]
fn saved_snapshot_renders_without_a_corpus_or_programs() {
    let app = saved_app("exact-amounts.json");
    assert!(app.corpus_cases.is_empty());
    let shown = tokenscope_tui::snapshot_saved(app, Screen::Findings, 120, 30);
    assert!(shown.contains("Findings"));
}
