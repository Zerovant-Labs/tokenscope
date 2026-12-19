//! TUI tests: key handling on the pure state machine, rendering of every screen from real engine
//! results (via ratatui's TestBackend), and consistency with the engine and report outputs.

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokenscope_core::Engine;
use tokenscope_model::OutcomeClass;
use tokenscope_report::{Report, render_json};
use tokenscope_tui::{
    App, Command, Options, Screen,
    driver::{execute, load_corpus, load_preview},
    render_to_string,
    runner::{RunEvent, build_scenarios, spawn, spawn_cancellable},
    snapshot_saved,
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
        workers: None,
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
            KeyCode::Char(char::from_digit((i as u32 + 1) % 10, 10).unwrap()),
        );
        assert_eq!(app.screen, *s);
    }
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.screen, Screen::Dashboard, "tab wraps around");
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.screen, Screen::Analysis, "backtab wraps around");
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
        "A saved campaign opens read-only with `tokenscope tui --import`",
        "Runtime and features",
        "pinned Mollusk SVM",
        "fault injection (test-only): off",
        "c cancels the running campaign",
        "A scenario in progress is not interrupted",
        "Export is refused until the campaign finishes",
        "at most 10,000",
        "sets no wall-clock, memory or output limit",
        "Schema compatibility",
        "stay unknown",
        "`--compare <second>`",
        "`--spec <spec.json>` previews a generic spec. It executes nothing",
        "Live runs record no declaration evidence",
        "16 MiB per program and 64 MiB in total",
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
    app.scroll = 44;
    let bottom = render_to_string(&app, 140, 30);
    assert!(bottom.contains("Schema compatibility"), "{bottom}");
}

#[test]
fn the_cancel_key_acts_only_on_a_running_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = App::new(opts(VULN, dir.path().to_path_buf()));
    for c in ['a', 'C'] {
        press(&mut app, KeyCode::Char(c));
        assert!(!app.should_quit && app.pending.is_none(), "{c}");
    }
    press(&mut app, KeyCode::Char('c'));
    assert_eq!(app.pending.take(), Some(Command::Cancel));
    app.running = false;
    press(&mut app, KeyCode::Char('c'));
    assert!(app.pending.is_none() && !app.should_quit);
}

#[test]
fn a_cancelled_campaign_is_never_labelled_finished() {
    let mut app = fresh();
    app.apply(RunEvent::Started { total: 3 });
    app.apply(RunEvent::Cancelled {
        completed: 0,
        total: 3,
    });
    let dashboard = render_to_string(&app, 140, 40);
    assert!(dashboard.contains("(cancelled, incomplete)"), "{dashboard}");
    assert!(!dashboard.contains("(finished)"), "{dashboard}");
    app.screen = Screen::Reports;
    let reports = render_to_string(&app, 140, 40);
    assert!(reports.contains("nothing to export"), "{reports}");
    assert!(!reports.contains("still running"), "{reports}");
}

// ---- Read-only import of saved campaigns (TUI10) ----

use tokenscope_model::{
    Campaign, CorpusCase, ModelError,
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
        for code in ['r', 't', 'x', 'e', 'p', 'c'] {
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

// ---- Shared evidence rendering of a saved campaign (TUI11) ----

fn saved_screen(app: &mut App, screen: Screen) -> String {
    app.screen = screen;
    // Wide enough that an exact integer is never split across lines.
    render_to_string(app, 220, 70)
}

#[test]
fn saved_scenarios_use_the_status_the_report_assigns_each_run() {
    for name in ["campaign-v1.json", "legacy.json", "exact-amounts.json"] {
        let mut app = saved_app(name);
        let campaign = app.campaign.clone().unwrap();
        let report = Report::from_json(&render_json(&campaign)).unwrap();
        let screen = saved_screen(&mut app, Screen::Scenarios);
        assert_eq!(report.runs.len(), app.runs.len(), "{name}");
        for summary in &report.runs {
            let label = summary.view_status().label();
            assert!(
                screen
                    .lines()
                    .any(|line| line.contains(&summary.name) && line.contains(label)),
                "{name}: run {} should read `{label}`\n{screen}",
                summary.name
            );
        }
    }
}

#[test]
fn saved_dashboard_separates_recorded_totals_from_the_shared_status() {
    let mut app = saved_app("legacy.json");
    let screen = saved_screen(&mut app, Screen::Dashboard);
    // The file records one passing run, but no applicability: it is unavailable, not held.
    assert!(screen.contains("passed: 1"), "{screen}");
    assert!(
        screen.contains("inconclusive: 1 (untested 0, unknown 1"),
        "{screen}"
    );
    assert!(screen.contains("failed: 2"), "{screen}");
    assert!(
        screen.contains("property-verified (required evidence held): 0"),
        "{screen}"
    );
    assert!(screen.contains(&app.saved_view().unwrap().source.sha256));
    // Live-run wording does not leak into a saved view.
    for live in ["suite:", "duration", "scenarios (finished)"] {
        assert!(!screen.contains(live), "{live}\n{screen}");
    }
    let mut control = saved_app("exact-amounts.json");
    let screen = saved_screen(&mut control, Screen::Dashboard);
    assert!(screen.contains("inconclusive: 1 (untested 1"), "{screen}");
}

#[test]
fn saved_execution_shows_exact_amounts_and_unresolved_evidence() {
    let mut app = saved_app("exact-amounts.json");
    let screen = saved_screen(&mut app, Screen::Execution);
    // Above 2^53 and at i128::MAX, with units, and nothing rounded or abbreviated.
    for exact in [
        "170141183460469231731687303715884105727 synthetic-share",
        "-170141183460469231731687303715884105727 synthetic-share",
        "9007199254740993 synthetic-token",
        "18446744073709551615 lamports",
    ] {
        assert!(screen.contains(exact), "{exact}\n{screen}");
    }
    assert!(screen.contains("untested"), "{screen}");

    // An archived escrow run: no observation model, no applicability, no required history.
    let mut legacy = saved_app("legacy.json");
    let screen = saved_screen(&mut legacy, Screen::Execution);
    assert!(screen.contains("verdicts applied: unknown"), "{screen}");
    assert!(screen.contains("observation: absent"), "{screen}");
}

#[test]
fn saved_properties_report_what_the_file_records_without_re_evaluating() {
    let mut held = saved_app("campaign-v1.json");
    let screen = saved_screen(&mut held, Screen::Invariants);
    for expected in [
        "framework-02-control",
        "complete: true",
        "satisfied: true",
        "property 0 at step 0: held",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }

    let mut legacy = saved_app("legacy.json");
    let screen = saved_screen(&mut legacy, Screen::Invariants);
    assert!(screen.contains("required properties: unknown"), "{screen}");
    assert!(screen.contains("supports no coverage or completeness claim"));
    // Registered checks are named for reference only; no verdict is derived from them.
    assert!(screen.contains("registered checks outside the declaration, not evaluated here"));
    assert!(screen.contains("recorded violations in this run: none (not a pass)"));
    for verdict in ["VIOLATED", "not applicable", ": held"] {
        assert!(!screen.contains(verdict), "{verdict}\n{screen}");
    }
}

#[test]
fn saved_findings_come_from_the_shared_projection() {
    let mut app = saved_app("legacy.json");
    let ids: Vec<String> = app.findings().iter().map(|f| f.id.clone()).collect();
    assert_eq!(ids.len(), 4);
    let screen = saved_screen(&mut app, Screen::Findings);
    for id in &ids {
        assert!(screen.contains(id), "{id}\n{screen}");
    }
    assert!(screen.contains("Findings (4)"), "{screen}");
    assert!(screen.contains("(advisory)"), "{screen}");
    let mut clean = saved_app("campaign-v1.json");
    assert!(saved_screen(&mut clean, Screen::Findings).contains("No findings recorded."));
}

#[test]
fn saved_view_states_its_limits_and_disables_execution_screens() {
    let mut app = saved_app("legacy.json");
    assert!(saved_screen(&mut app, Screen::Corpus).contains("not available for saved evidence"));
    assert!(saved_screen(&mut app, Screen::Reports).contains("Export is disabled"));
    let help = saved_screen(&mut app, Screen::Help);
    for expected in [
        "Read-only view of a saved campaign",
        "never executed",
        "32 MiB",
        "r, t, x, e and p are disabled",
    ] {
        assert!(help.contains(expected), "{expected}\n{help}");
    }
    let footer = saved_screen(&mut app, Screen::Dashboard);
    assert!(footer.contains("(read-only)"), "{footer}");
    assert!(!footer.contains("r rerun"), "{footer}");
}

#[test]
fn saved_selection_moves_over_runs_and_required_definitions() {
    let mut app = saved_app("legacy.json");
    app.screen = Screen::Scenarios;
    press(&mut app, KeyCode::Down);
    let second = saved_screen(&mut app, Screen::Execution);
    assert!(second.contains("fee-2pct-deposit"), "{second}");
    // Properties follow the selected run and stay within the declared definitions.
    app.screen = Screen::Invariants;
    press(&mut app, KeyCode::Down);
    assert_eq!(
        app.invariant_sel, 0,
        "no definitions to select in a legacy run"
    );
    let mut held = saved_app("campaign-v1.json");
    held.screen = Screen::Invariants;
    for _ in 0..5 {
        press(&mut held, KeyCode::Down);
    }
    assert!(held.invariant_sel < held.saved_required_definitions().len().max(1));
}

// ---- Ordered progress and cooperative cancellation (TUI13) ----

fn cancellable(count: usize, flag: &Arc<AtomicBool>) -> std::sync::mpsc::Receiver<RunEvent> {
    spawn_cancellable(
        FIXED.into(),
        0,
        count,
        tokenscope_scenarios::SuiteSelection::None,
        false,
        None,
        Arc::clone(flag),
    )
}

#[test]
fn events_arrive_in_scenario_order_with_one_terminal_event() {
    let flag = Arc::new(AtomicBool::new(false));
    let events: Vec<RunEvent> = cancellable(5, &flag).iter().collect();
    let expected = build_scenarios(FIXED, 0, 5, tokenscope_scenarios::SuiteSelection::None);
    assert!(matches!(
        events.first(),
        Some(RunEvent::Started { total: 5 })
    ));
    assert!(matches!(events.last(), Some(RunEvent::Finished(_))));
    let order: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            RunEvent::Run(record) => Some(record.scenario.name.as_str()),
            _ => None,
        })
        .collect();
    let names: Vec<&str> = expected.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(order, names);
    assert_eq!(events.len(), 7);
}

#[test]
fn a_flag_set_before_the_start_runs_nothing() {
    let flag = Arc::new(AtomicBool::new(true));
    let events: Vec<RunEvent> = cancellable(5, &flag).iter().collect();
    assert!(matches!(
        events.as_slice(),
        [
            RunEvent::Started { total: 5 },
            RunEvent::Cancelled {
                completed: 0,
                total: 5
            }
        ]
    ));
}

#[test]
fn cancelling_mid_campaign_ends_without_a_campaign() {
    let flag = Arc::new(AtomicBool::new(false));
    let events = cancellable(5_000, &flag);
    let mut app = App::new(opts(FIXED, PathBuf::from("unused")));
    app.apply(events.recv().unwrap());
    app.apply(events.recv().unwrap());
    assert!(app.activity.last().unwrap().starts_with("1/5000 "));
    press(&mut app, KeyCode::Char('c'));
    assert_eq!(app.pending, Some(Command::Cancel));
    app.cancel = Arc::clone(&flag);
    let command = app.pending.take().unwrap();
    assert!(execute(&mut app, command).is_none());
    for event in events.iter() {
        assert!(
            !matches!(event, RunEvent::Finished(_)),
            "no complete result"
        );
        app.apply(event);
    }
    assert!(!app.running && app.cancelled);
    assert!(app.campaign.is_none());
    assert!(!app.runs.is_empty() && app.runs.len() < 5_000);
    assert!(app.status.contains("cancelled") && app.status.contains("incomplete"));
    assert!(
        app.status.contains(&format!("{} of 5000", app.runs.len())),
        "{}",
        app.status
    );
    // Nothing to export from an incomplete campaign, and nothing left to cancel.
    press(&mut app, KeyCode::Char('e'));
    assert!(app.pending.is_none());
    assert!(app.status.contains("nothing to export"), "{}", app.status);
    press(&mut app, KeyCode::Char('c'));
    assert!(app.pending.is_none());
    assert!(app.status.contains("nothing to cancel"), "{}", app.status);
}

#[test]
fn a_rerun_stops_the_old_campaign_and_clears_the_cancelled_state() {
    let mut app = fresh();
    app.apply(RunEvent::Cancelled {
        completed: 0,
        total: 3,
    });
    let old = Arc::clone(&app.cancel);
    app.reset_run();
    assert!(old.load(Ordering::Relaxed), "the replaced campaign stops");
    assert!(!app.cancel.load(Ordering::Relaxed), "the new one does not");
    assert!(!app.cancelled && app.running);
}

// ---- Dashboard status separation, scope and provenance (TUI01) ----

fn row(screen: &str, label: &str) -> String {
    screen
        .lines()
        .find_map(|line| line.split(label).nth(1))
        .unwrap_or_else(|| panic!("no row {label}\n{screen}"))
        .split(['│', '('])
        .next()
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn live_dashboard_separates_every_status_and_states_scope_and_provenance() {
    let dir = tempfile::tempdir().unwrap();
    let app = finished_app(VULN, dir.path().to_path_buf());
    let screen = render_to_string(&app, 160, 50);
    assert!(screen.contains("Scope and provenance"), "{screen}");
    assert!(screen.contains("local SVM run of demo-escrow-vulnerable"));
    assert!(screen.contains("A held check is not a safety claim"));
    assert!(screen.contains("Provenance: build lock "), "{screen}");
    let campaign = app.campaign.clone().unwrap();
    let report = Report::from_json(&render_json(&campaign)).unwrap();
    let count = |label: &str| {
        report
            .runs
            .iter()
            .filter(|run| run.view_status().label() == label)
            .count()
            .to_string()
    };
    // Product runs declare no required properties, so held checks are never "verified".
    assert_eq!(
        row(&screen, "property-verified (required evidence held): "),
        "0"
    );
    assert_eq!(
        row(&screen, "check held, nothing required: "),
        count("held")
    );
    assert_eq!(row(&screen, "  failed: "), count("failed"));
    assert_eq!(row(&screen, "  rejected: "), count("rejected"));
    assert_eq!(row(&screen, "  setup-error: "), "0");
    assert_eq!(row(&screen, "  cancelled, not run: "), "0");
    assert_eq!(row(&screen, "  executed: "), app.runs.len().to_string());
}

#[test]
fn cancelled_and_setup_errors_are_counted_apart() {
    let mut app = fresh();
    app.apply(RunEvent::Started { total: 5 });
    app.apply(RunEvent::Cancelled {
        completed: 0,
        total: 5,
    });
    let screen = render_to_string(&app, 160, 50);
    assert_eq!(row(&screen, "  cancelled, not run: "), "5");
    assert_eq!(row(&screen, "  executed: "), "0");
    assert!(screen.contains("Provenance: unknown"), "{screen}");

    let dir = tempfile::tempdir().unwrap();
    let mut options = opts(VULN, dir.path().to_path_buf());
    options.program_dir = Some(dir.path().to_path_buf());
    let mut app = App::new(options);
    finish(
        &mut app,
        spawn(
            VULN.into(),
            0,
            0,
            tokenscope_scenarios::SuiteSelection::Core,
            false,
            Some(dir.path().to_path_buf()),
        ),
    );
    let screen = render_to_string(&app, 160, 50);
    assert_eq!(row(&screen, "  setup-error: "), app.runs.len().to_string());
    assert_eq!(row(&screen, "  executed: "), "0");
    assert_eq!(
        row(&screen, "property-verified (required evidence held): "),
        "0"
    );
}

#[test]
fn saved_dashboard_states_provenance_only_as_recorded() {
    let mut held = saved_app("campaign-v1.json");
    let screen = saved_screen(&mut held, Screen::Dashboard);
    assert!(screen.contains("Provenance: build lock "), "{screen}");
    assert!(screen.contains("cancelled, not run: not recorded in a saved file"));
    let mut legacy = saved_app("legacy.json");
    let screen = saved_screen(&mut legacy, Screen::Dashboard);
    assert!(
        screen.contains("Provenance: unknown, no run records it."),
        "{screen}"
    );
}

// ---- Execution inspector (TUI03) ----

/// An app holding one run whose trace is the generic observation sample.
fn generic_live_app() -> App {
    let campaign = Campaign::from_json(&saved_sample("exact-amounts.json")).unwrap();
    let mut app = fresh();
    app.apply(RunEvent::Started { total: 1 });
    app.apply(RunEvent::Run(Box::new(campaign.runs[0].clone())));
    app.screen = Screen::Execution;
    app
}

#[test]
fn a_live_generic_trace_shows_observations_and_no_escrow_placeholders() {
    let app = generic_live_app();
    let screen = render_to_string(&app, 220, 90);
    for expected in [
        "model: generic",
        "170141183460469231731687303715884105727 synthetic-share",
        "9007199254740992 synthetic-token -> 9007199254740993 synthetic-token",
        "raw before: total 18446744073709551615 lamports",
        "status: untested",
        "invocations",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }
    for placeholder in ["vault=", "withheld=", "recorded=", "depositor="] {
        assert!(!screen.contains(placeholder), "{placeholder}\n{screen}");
    }
}

#[test]
fn the_invocation_tree_lists_only_observed_calls_by_depth() {
    // Edit the text: the sample holds 128-bit integers that a JSON value tree cannot keep.
    let sample = saved_sample("exact-amounts.json");
    let marker = "\"observation\": {";
    assert_eq!(sample.matches(marker).count(), 1);
    let calls = r#""invocations": [
        {"program_id": "Outer111", "program_label": "outer", "depth": 1, "succeeded": true},
        {"program_id": "Inner222", "program_label": "inner", "depth": 2, "succeeded": false}
    ],"#;
    let campaign = sample.replacen(marker, &format!("{marker}{calls}"), 1);
    let imported = import_evidence(EvidenceKind::Campaign, &campaign).unwrap();
    let mut app = App::from_saved(imported).unwrap();
    let screen = saved_screen(&mut app, Screen::Execution);
    let column = |name: &str| {
        let line = screen
            .lines()
            .find(|line| line.contains(name))
            .unwrap_or_else(|| panic!("{name}\n{screen}"));
        line.find(name).unwrap()
    };
    assert_eq!(column("inner Inner222"), column("outer Outer111") + 2);
    assert!(screen.contains("inner Inner222 failed"), "{screen}");
}

#[test]
fn a_live_escrow_trace_keeps_its_snapshots_and_adds_recorded_raw_accounts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = finished_app(VULN, dir.path().to_path_buf());
    app.screen = Screen::Execution;
    let screen = render_to_string(&app, 200, 120);
    assert!(screen.contains("vault="), "{screen}");
    assert!(screen.contains("status: "), "{screen}");
    let raw = app.selected_run().unwrap().trace.as_ref().unwrap().steps[0]
        .raw_before
        .is_some();
    assert_eq!(screen.contains("raw accounts"), raw, "{screen}");
}

// ---- Layout, accessibility and safe rendering (TUI16) ----

/// A saved campaign whose strings carry terminal escapes, direction overrides and wide text.
fn hostile_app() -> App {
    let sample = saved_sample("exact-amounts.json");
    let hostile = "evil\\u001b[31m\\u202etxt\\u0007 \\u7b2c\\u4e8c e\\u0301 ";
    let long = "n".repeat(300);
    let marker = "\"name\": \"exact-amounts\"";
    assert_eq!(sample.matches(marker).count(), 1);
    let campaign = sample.replacen(marker, &format!("\"name\": \"{hostile}{long}\""), 1);
    let logs = "\"logs\": [";
    assert!(campaign.contains(logs));
    let campaign = campaign.replacen(logs, &format!("{logs}\"log {hostile}\\n{long}\","), 1);
    // An empty array followed by nothing would leave a trailing comma.
    let campaign = campaign.replace(",]", "]");
    let imported = import_evidence(EvidenceKind::Campaign, &campaign).unwrap();
    App::from_saved(imported).unwrap()
}

#[test]
fn file_text_cannot_drive_the_terminal_and_stays_visible() {
    let mut app = hostile_app();
    for screen in [Screen::Scenarios, Screen::Execution] {
        let shown = saved_screen(&mut app, screen);
        assert!(
            !shown
                .chars()
                .any(|c| c != '\n' && (c.is_control() || c == '\u{202e}')),
            "{screen:?}\n{shown}"
        );
        assert!(
            shown.contains("evil\\x1b[31m\\u{202e}txt\\x07"),
            "{screen:?}\n{shown}"
        );
    }
}

#[test]
fn every_screen_renders_at_small_and_large_sizes() {
    let mut apps = vec![hostile_app(), saved_app("legacy.json"), fresh()];
    for app in &mut apps {
        for screen in Screen::ALL {
            app.screen = screen;
            for (width, height) in [(1, 1), (10, 3), (40, 12), (80, 24), (111, 30), (300, 100)] {
                let shown = render_to_string(app, width, height);
                assert_eq!(shown.lines().count(), usize::from(height), "{screen:?}");
            }
        }
    }
}

#[test]
fn the_current_screen_is_marked_without_color_at_every_width() {
    let mut app = saved_app("legacy.json");
    for screen in Screen::ALL {
        app.screen = screen;
        for width in [60, 80, 160] {
            let shown = render_to_string(&app, width, 24);
            let tab = format!("[{} {}]", screen_number(screen), screen.title());
            assert!(shown.contains(&tab), "{width} {tab}\n{shown}");
        }
        let narrow = render_to_string(&app, 60, 24);
        assert!(narrow.contains("? help  q quit"), "{narrow}");
    }
}

fn screen_number(screen: Screen) -> usize {
    Screen::ALL.iter().position(|s| *s == screen).unwrap() + 1
}

#[test]
fn long_names_wrap_in_detail_views_and_selection_stays_on_screen() {
    let mut app = hostile_app();
    app.screen = Screen::Execution;
    let shown = render_to_string(&app, 80, 60);
    assert!(
        shown.lines().filter(|l| l.contains("nnnnnnnnnn")).count() > 3,
        "the long name wraps: {shown}"
    );
    let mut list = saved_app("legacy.json");
    list.screen = Screen::Scenarios;
    press(&mut list, KeyCode::End);
    let last = list.selected_run().unwrap().scenario.name.clone();
    // Too short to show every row: the selected one is scrolled into view and marked.
    let shown = render_to_string(&list, 80, 7);
    assert!(
        shown
            .lines()
            .any(|l| l.contains("> ") && l.contains(&last[..8])),
        "{shown}"
    );
    press(&mut list, KeyCode::Home);
    assert_eq!(list.selected, 0);
}

// ---- Read-only scenario inspection (TUI02) ----

#[test]
fn saved_scenarios_show_identity_completeness_and_relocation_limits() {
    let mut app = saved_app("campaign-v1.json");
    let screen = saved_screen(&mut app, Screen::Scenarios);
    for expected in [
        "Inspection (read-only)",
        "target: demo-escrow-corrected",
        // The scenario's own seed, not the campaign's.
        "seed: 12",
        "actions: 1",
        "matches the scenario content",
        "steps recorded: 1 of 1 actions",
        "verdicts applied: true",
        "required properties: complete",
        "not compared with this build",
        "relocation: the file holds no program binaries.",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }
    assert!(app.pending.is_none());

    let mut legacy = saved_app("legacy.json");
    let screen = saved_screen(&mut legacy, Screen::Scenarios);
    for expected in [
        "scenario config sha256: unknown",
        "build lock: unknown",
        "verdicts applied: unknown",
        "required properties: unknown",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }

    let mut generic = saved_app("exact-amounts.json");
    let screen = saved_screen(&mut generic, Screen::Scenarios);
    assert!(
        screen.contains("generic observations: 1 of 1 steps"),
        "{screen}"
    );
}

#[test]
fn inspection_follows_the_selection_and_the_filter() {
    let mut app = saved_app("legacy.json");
    app.screen = Screen::Scenarios;
    press(&mut app, KeyCode::Down);
    let name = app.selected_run().unwrap().scenario.name.clone();
    let actions = app.selected_run().unwrap().scenario.actions.len();
    let screen = saved_screen(&mut app, Screen::Scenarios);
    assert!(screen.contains(&name));
    assert!(screen.contains(&format!("actions: {actions}")), "{screen}");
    press(&mut app, KeyCode::Char('/'));
    for c in "no-such-scenario".chars() {
        press(&mut app, KeyCode::Char(c));
    }
    let screen = saved_screen(&mut app, Screen::Scenarios);
    assert!(
        screen.contains("No scenario matches the filter."),
        "{screen}"
    );
    // Tall and narrow keeps the inspection under the list.
    press(&mut app, KeyCode::Esc);
    let narrow = render_to_string(&app, 90, 40);
    assert!(narrow.contains("Inspection (read-only)"), "{narrow}");
}

// ---- Local corpus metadata (TUI07) ----

#[test]
fn corpus_cases_show_identity_compatibility_and_relocation_notices() {
    let dir = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/corpus");
    let text = std::fs::read_to_string(source.join("rc_887f80cfe420065b.json")).unwrap();
    let built_in = CorpusCase::from_json(&text).unwrap();
    std::fs::write(dir.path().join(format!("{}.json", built_in.id)), &text).unwrap();

    // A target this build has no adapter for, with a spec path, under a different file name.
    let mut scenario = built_in.scenario.clone();
    scenario.target = "custom-ledger".into();
    let custom = CorpusCase::new("custom", scenario, built_in.expect.clone())
        .with_target_spec("specs/missing.json");
    std::fs::write(dir.path().join("renamed.json"), custom.to_json()).unwrap();

    let mut options = opts(FIXED, PathBuf::from("unused"));
    options.corpus_dir = dir.path().to_path_buf();
    let mut app = App::new(options);
    load_corpus(&mut app);
    assert_eq!(app.corpus_cases.len(), 2, "{}", app.status);
    app.screen = Screen::Corpus;
    let index_of = |app: &App, id: &str| app.corpus_cases.iter().position(|c| c.id == id).unwrap();

    app.corpus_sel = index_of(&app, &built_in.id);
    let screen = render_to_string(&app, 260, 60);
    for expected in [
        "schema version: 1",
        "target: demo-escrow-corrected",
        "the case id matches its scenario content",
        "compatibility: replayable here",
        "Treat cases from customer work as private",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }
    assert!(
        screen.contains(&evidence_sha256(text.as_bytes())),
        "{screen}"
    );

    app.corpus_sel = index_of(&app, &custom.id);
    let screen = render_to_string(&app, 260, 60);
    for expected in [
        "not replayable here: no adapter for custom-ledger",
        "specs/missing.json (not found from this working directory)",
        "file sha256: unknown, the file is not named after the case id",
        "relocation: a case holds no program binaries",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }
    // Looking at cases requests nothing and changes nothing on disk.
    assert!(app.pending.is_none());
    assert!(app.corpus_results.is_empty());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn an_extended_case_says_which_mode_it_needs() {
    let dir = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/corpus");
    let text = std::fs::read_to_string(source.join("rc_887f80cfe420065b.json")).unwrap();
    let mut case = CorpusCase::from_json(&text).unwrap();
    case.extended = true;
    std::fs::write(dir.path().join(format!("{}.json", case.id)), case.to_json()).unwrap();
    let mut options = opts(FIXED, PathBuf::from("unused"));
    options.corpus_dir = dir.path().to_path_buf();
    let mut app = App::new(options);
    load_corpus(&mut app);
    app.screen = Screen::Corpus;
    let screen = render_to_string(&app, 260, 60);
    assert!(screen.contains("needs the 13-invariant set"), "{screen}");
}

// ---- Findings context (TUI04) ----

#[test]
fn a_finding_shows_identity_evidence_and_that_exploitability_is_unconfirmed() {
    let dir = tempfile::tempdir().unwrap();
    let mut live = finished_app(VULN, dir.path().to_path_buf());
    live.screen = Screen::Findings;
    let campaign = live.campaign.clone().unwrap();
    let mut saved =
        App::from_saved(import_evidence(EvidenceKind::Campaign, &campaign.to_json()).unwrap())
            .unwrap();
    saved.screen = Screen::Findings;
    for app in [&mut live, &mut saved] {
        for selected in [0, app.findings().len() - 1] {
            app.finding_sel = selected;
            let finding = app.selected_finding().unwrap().clone();
            let run = app.selected_finding_run().unwrap();
            assert!(app.runs[run].findings.contains(&finding));
            let screen = render_to_string(app, 260, 70);
            for expected in [
                "Exploitability is NOT confirmed. Review: not recorded.".to_string(),
                format!("finding id: {}", finding.id),
                format!("run {run}, scenario {}", app.runs[run].scenario.name),
                "verdicts applied: true".to_string(),
                "required-property record: unknown".to_string(),
                "reproduce (shown, not run): ".to_string(),
                finding.invariant_id.clone(),
            ] {
                assert!(screen.contains(&expected), "{expected}\n{screen}");
            }
        }
    }
}

#[test]
fn a_saved_finding_keeps_unknown_applicability_and_exact_values() {
    let mut app = saved_app("legacy.json");
    let screen = saved_screen(&mut app, Screen::Findings);
    assert!(screen.contains("verdicts applied: unknown"), "{screen}");
    assert!(screen.contains("source: saved file sha256 "), "{screen}");
    let finding = app.selected_finding().unwrap().clone();
    assert!(screen.contains(&finding.expected), "{screen}");
    for delta in &finding.deltas {
        assert!(
            screen.contains(&format!("{} -> {}", delta.before, delta.after)),
            "{screen}"
        );
    }
    assert!(!screen.to_lowercase().contains("confirmed vulnerability"));
}

// ---- Recorded property evidence on the live screen (TUI06) ----

#[test]
fn live_invariants_show_recorded_results_and_never_judge_with_another_registry() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = finished_app(VULN, dir.path().to_path_buf());
    let (index, finding) = app
        .runs
        .iter()
        .enumerate()
        .find_map(|(i, r)| r.findings.first().map(|f| (i, f.clone())))
        .unwrap();
    app.selected = index;
    app.screen = Screen::Invariants;
    app.invariant_sel = app
        .invariant_catalog()
        .iter()
        .position(|d| d.id == finding.invariant_id)
        .unwrap();
    let screen = render_to_string(&app, 260, 70);
    for expected in [
        "[violated]".to_string(),
        format!("recorded violation {}", finding.id),
        "verdicts from the registry that ran this campaign".to_string(),
        "required-property record: none".to_string(),
        "VIOLATED - observed:".to_string(),
    ] {
        assert!(screen.contains(&expected), "{expected}\n{screen}");
    }
    // Toggling the set before the new campaign starts must not re-judge the old runs.
    app.opts.extended = true;
    let screen = render_to_string(&app, 260, 70);
    assert!(screen.contains("not re-evaluated: these runs used a different invariant set"));
    assert!(screen.contains(&format!("recorded violation {}", finding.id)));
    assert!(!screen.contains("VIOLATED - observed:"), "{screen}");
}

#[test]
fn custom_and_generic_results_are_shown_as_recorded() {
    let mut app = generic_live_app();
    app.screen = Screen::Invariants;
    let screen = render_to_string(&app, 260, 70);
    assert!(
        screen.contains("not re-evaluated: a generic campaign"),
        "{screen}"
    );
    assert!(screen.contains("recorded violations: none (this alone is not a pass)"));
    assert!(!screen.contains("step 0: held"), "{screen}");
}

// ---- Configured, observed and unavailable token configuration (TUI05) ----

fn token_screen(app: &mut App) -> String {
    app.screen = Screen::TokenConfig;
    render_to_string(app, 200, 90)
}

fn matrix_row<'a>(screen: &'a str, extension: &str) -> &'a str {
    screen
        .lines()
        .find(|l| l.contains(&format!("  {extension} ")) && l.contains('|'))
        .unwrap_or_else(|| panic!("no row {extension}\n{screen}"))
}

#[test]
fn token_screen_separates_configured_from_observed() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = finished_app(VULN, dir.path().to_path_buf());
    app.selected = app
        .runs
        .iter()
        .position(|r| r.scenario.mint.transfer_fee.is_some() && r.trace.is_some())
        .unwrap();
    let screen = token_screen(&mut app);
    for expected in [
        "configured (by the scenario):",
        "no PROFILE-1 declaration recorded; no policy is assessed here",
        "ELF sha256 ",
        "build lock sha256: ",
        "runtime: ",
        "Confidential transfers   unsupported, not tested",
    ] {
        assert!(screen.contains(expected), "{expected}\n{screen}");
    }
    assert!(matrix_row(&screen, "TransferFeeConfig").contains("yes"));
    assert!(matrix_row(&screen, "TransferFeeConfig").contains("vault withheld "));
    assert!(matrix_row(&screen, "Pausable").contains("no"));
    assert!(matrix_row(&screen, "PermanentDelegate").contains("not observable"));
}

#[test]
fn a_generic_trace_shows_no_escrow_configuration() {
    let mut app = generic_live_app();
    let screen = token_screen(&mut app);
    assert!(
        screen.contains("a generic target is provisioned by its spec"),
        "{screen}"
    );
    assert!(matrix_row(&screen, "TransferFeeConfig").contains("unavailable"));
    assert!(matrix_row(&screen, "Pausable").contains("not derived from generic observations"));
    for escrow in [
        "mint decimals",
        "escrow PDA",
        "depositor balance",
        "vault withheld",
    ] {
        assert!(!screen.contains(escrow), "{escrow}\n{screen}");
    }
    assert!(screen.contains("lamports 18446744073709551615"), "{screen}");
}

#[test]
fn a_saved_campaign_without_provenance_says_the_identity_is_unknown() {
    let mut app = saved_app("legacy.json");
    let screen = token_screen(&mut app);
    assert!(
        screen.contains("runtime: unknown, no environment record"),
        "{screen}"
    );
    assert!(
        screen.contains("program ELF digests: unknown, no provenance"),
        "{screen}"
    );
}

// ---- Report formats, provenance and redaction status (TUI08) ----

const REPORT_FILES: [&str; 5] = [
    "report.json",
    "report.txt",
    "report.md",
    "report.sarif",
    "report.junit.xml",
];

#[test]
fn reports_list_all_five_formats_with_honest_availability() {
    let dir = tempfile::tempdir().unwrap();
    let mut running = fresh();
    running.screen = Screen::Reports;
    let screen = render_to_string(&running, 200, 50);
    assert!(
        screen.contains("all unavailable until a campaign finishes"),
        "{screen}"
    );

    let mut app = finished_app(VULN, dir.path().join("out"));
    app.screen = Screen::Reports;
    let before = render_to_string(&app, 200, 50);
    for file in REPORT_FILES {
        assert!(
            before.contains(&format!("{file}, not exported yet")),
            "{file}\n{before}"
        );
    }
    assert!(!dir.path().join("out").exists(), "looking writes nothing");

    press(&mut app, KeyCode::Char('e'));
    let command = app.pending.take().unwrap();
    execute(&mut app, command);
    let artifacts = app.artifacts.clone().unwrap();
    let after = render_to_string(&app, 260, 50);
    for file in REPORT_FILES {
        let path = artifacts.dir.join(file);
        assert!(path.is_file(), "{file}");
        assert!(
            after.contains(&path.display().to_string()),
            "{file}\n{after}"
        );
    }
    for expected in [
        "JUnit:",
        "Provenance: build lock ",
        "redaction: none.",
        "not produced here",
        "not confirmed exploitability",
    ] {
        assert!(after.contains(expected), "{expected}\n{after}");
    }
}

#[test]
fn a_saved_view_offers_no_export_and_states_why() {
    let mut app = saved_app("campaign-v1.json");
    let screen = saved_screen(&mut app, Screen::Reports);
    for file in REPORT_FILES {
        assert!(
            screen.contains(&format!("{file}: unavailable here")),
            "{screen}"
        );
    }
    assert!(screen.contains("Export is disabled"));
    assert!(screen.contains("redaction: none. This is a full campaign file"));
    assert!(screen.contains(&app.saved_view().unwrap().source.sha256));
}

// ---- No data loss or hidden side effects (TUI18) ----

/// Every entry under `root` with its bytes (or link target), to compare before and after.
fn snapshot_tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut entries = std::collections::BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
            let content = if kind.is_dir() {
                pending.push(path.clone());
                Vec::new()
            } else if kind.is_symlink() {
                std::fs::read_link(&path)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec()
            } else {
                std::fs::read(&path).unwrap()
            };
            entries.insert(path, content);
        }
    }
    entries
}

fn export(app: &mut App) {
    press(app, KeyCode::Char('e'));
    let command = app.pending.take().expect("an export request");
    assert!(execute(app, command).is_none(), "an export starts no run");
}

#[test]
fn import_navigation_filtering_and_preview_change_nothing_and_start_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let json = saved_sample("legacy.json");
    let id = Campaign::from_json(&json).unwrap().id;
    std::fs::create_dir_all(dir.path().join(&id)).unwrap();
    let source = dir.path().join(&id).join("campaign.json");
    std::fs::write(&source, &json).unwrap();
    let before = snapshot_tree(dir.path());
    let modified = std::fs::metadata(&source).unwrap().modified().unwrap();

    let text = std::fs::read_to_string(&source).unwrap();
    let mut app = App::from_saved(import_evidence(EvidenceKind::Campaign, &text).unwrap()).unwrap();
    app.opts.out_dir = dir.path().to_path_buf();
    let keys = [
        KeyCode::Down,
        KeyCode::Up,
        KeyCode::End,
        KeyCode::Home,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::Enter,
        KeyCode::Char('e'),
        KeyCode::Char('p'),
        KeyCode::Char('r'),
        KeyCode::Char('c'),
        KeyCode::Char('t'),
        KeyCode::Char('x'),
    ];
    for screen in Screen::ALL {
        app.screen = screen;
        for code in keys {
            press(&mut app, code);
            assert!(app.pending.is_none(), "{screen:?} {code:?}");
            render_to_string(&app, 140, 40);
        }
    }
    app.screen = Screen::Scenarios;
    for code in [
        KeyCode::Char('/'),
        KeyCode::Char('f'),
        KeyCode::Enter,
        KeyCode::Esc,
    ] {
        press(&mut app, code);
    }
    assert!(!app.running && app.artifacts.is_none());
    assert_eq!(snapshot_tree(dir.path()), before);
    assert_eq!(
        std::fs::metadata(&source).unwrap().modified().unwrap(),
        modified
    );
}

#[test]
fn a_live_export_is_explicit_and_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let mut app = finished_app(VULN, out.clone());
    // Navigation and previews alone write nothing.
    for screen in Screen::ALL {
        app.screen = screen;
        press(&mut app, KeyCode::Down);
        render_to_string(&app, 140, 40);
    }
    assert!(!out.exists() && app.pending.is_none());

    export(&mut app);
    assert!(app.status.starts_with("exported to"), "{}", app.status);
    // Someone's edits to an earlier export survive a second request.
    let report = app.artifacts.clone().unwrap().report_text;
    std::fs::write(&report, "annotated by hand").unwrap();
    let before = snapshot_tree(&out);
    export(&mut app);
    assert!(app.status.starts_with("export refused"), "{}", app.status);
    assert_eq!(snapshot_tree(&out), before);
}

#[test]
fn an_export_never_replaces_an_imported_campaign_file_or_follows_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let mut app = finished_app(VULN, out.clone());
    let id = app.campaign.as_ref().unwrap().id.clone();
    std::fs::create_dir_all(out.join(&id)).unwrap();
    std::fs::write(out.join(&id).join("campaign.json"), "imported evidence").unwrap();
    let before = snapshot_tree(&out);
    export(&mut app);
    assert!(
        app.status.contains("nothing was overwritten"),
        "{}",
        app.status
    );
    assert!(app.artifacts.is_none());
    assert_eq!(snapshot_tree(&out), before);

    #[cfg(unix)]
    {
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        let linked = dir.path().join("linked");
        std::fs::create_dir(&linked).unwrap();
        std::os::unix::fs::symlink(&elsewhere, linked.join(&id)).unwrap();
        app.opts.out_dir = linked;
        export(&mut app);
        assert!(app.status.starts_with("export refused"), "{}", app.status);
        assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
    }
}

#[test]
fn an_unusable_output_directory_reports_the_failure() {
    let dir = tempfile::tempdir().unwrap();
    let blocker = dir.path().join("file");
    std::fs::write(&blocker, "not a directory").unwrap();
    let mut app = finished_app(VULN, blocker.clone());
    export(&mut app);
    assert!(app.status.starts_with("export "), "{}", app.status);
    assert!(app.artifacts.is_none());
    assert_eq!(
        std::fs::read_to_string(&blocker).unwrap(),
        "not a directory"
    );
}

// ---- Saved evidence comparison (TUI14) ----

fn imported(text: &str) -> ImportedEvidence {
    import_evidence(EvidenceKind::Campaign, text).unwrap()
}

/// A live campaign with the identity fields a comparison needs filled in. The product's test
/// builds record no runtime, producer revision or build lock, which F02 treats as unavailable.
fn identified_campaign() -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    let app = finished_app(FIXED, dir.path().to_path_buf());
    let mut campaign: serde_json::Value =
        serde_json::from_str(&app.campaign.unwrap().to_json()).unwrap();
    for run in campaign["runs"].as_array_mut().unwrap() {
        let trace = &mut run["trace"];
        trace["provenance"]["runtime_dependency_lock_sha256"] = "a".repeat(64).into();
        trace["environment"]["producer_revision"] =
            serde_json::json!({"state": "observed", "value": "test-revision"});
        trace["environment"]["runtime"] = serde_json::json!({"state": "observed", "value": {
            "name": "mollusk-svm", "version": "0.16.2", "features": [],
            "max_step_compute_units": {"state": "observed", "value": 1_400_000}
        }});
    }
    campaign
}

fn comparison_screen(left: &str, right: &str) -> (App, String) {
    let app = App::from_comparison(imported(left), imported(right)).unwrap();
    let shown = render_to_string(&app, 220, 400);
    (app, shown)
}

#[test]
fn comparable_revisions_show_exact_differences_after_their_identity() {
    let left = identified_campaign();
    let mut right = left.clone();
    let before = right["runs"][0]["trace"]["steps"][0]["compute_units"]
        .as_u64()
        .unwrap();
    right["runs"][0]["trace"]["steps"][0]["compute_units"] = (before + 7).into();
    let (app, screen) = comparison_screen(&left.to_string(), &right.to_string());
    assert!(
        screen.contains("COMPARABLE: scope and identity match"),
        "{screen}"
    );
    assert!(!screen.contains("NOT COMPARABLE"));
    for side in ["left source:", "right source:"] {
        assert!(screen.contains(side), "{screen}");
    }
    let result = &app.comparison.as_ref().unwrap().result;
    assert!(screen.contains(&result.left.sha256) && screen.contains(&result.right.sha256));
    assert_ne!(result.left.sha256, result.right.sha256);
    assert!(screen.contains("run 0 step 0 compute_units: "), "{screen}");
    assert!(screen.contains(&format!(
        "{before} compute_unit -> {} compute_unit",
        before + 7
    )));
    // Identity and provenance come before any difference.
    assert!(screen.find("right source:").unwrap() < screen.find("differences (").unwrap());
    assert!(screen.contains("lock aaaaaaaaaaaaaaaa elfs "), "{screen}");

    let (_, same) = comparison_screen(&left.to_string(), &left.to_string());
    assert!(
        same.contains("differences: none in the displayed fields"),
        "{same}"
    );
    assert!(same.contains("not a claim of equivalence"));
}

#[test]
fn incomparable_evidence_is_flagged_first_and_shows_no_differences() {
    let left = identified_campaign();
    let mut other = left.clone();
    other["seed"] = 99.into();
    let (_, screen) = comparison_screen(&left.to_string(), &other.to_string());
    assert!(screen.contains("NOT COMPARABLE: incompatible"), "{screen}");
    assert!(screen.contains("campaign_scope: incompatible"), "{screen}");
    assert!(screen.contains("differences: not computed"), "{screen}");
    assert!(screen.find("NOT COMPARABLE").unwrap() < screen.find("left source:").unwrap());

    // Unrecorded identity is unavailable, never treated as matching.
    let archived = saved_sample("legacy.json");
    let (_, screen) = comparison_screen(&archived, &archived);
    assert!(screen.contains("NOT COMPARABLE: unavailable"), "{screen}");
    assert!(
        screen.contains("verdicts unknown  required properties unknown"),
        "{screen}"
    );
    assert!(screen.contains("provenance unknown"), "{screen}");

    // Different artifact kinds are not comparable either.
    let report = import_evidence(EvidenceKind::Report, &saved_sample("report-v1.json")).unwrap();
    let app = App::from_comparison(imported(&archived), report).unwrap();
    let screen = render_to_string(&app, 220, 200);
    assert!(screen.contains("source_kind: incompatible"), "{screen}");
}

#[test]
fn a_comparison_never_executes_or_writes() {
    let dir = tempfile::tempdir().unwrap();
    let json = saved_sample("campaign-v1.json");
    std::fs::write(dir.path().join("campaign.json"), &json).unwrap();
    let before = snapshot_tree(dir.path());
    let mut app = App::from_comparison(imported(&json), imported(&json)).unwrap();
    app.opts.out_dir = dir.path().to_path_buf();
    assert!(app.is_read_only() && !app.running);
    for code in "rtxepc123456789/?".chars().map(KeyCode::Char).chain([
        KeyCode::Enter,
        KeyCode::Tab,
        KeyCode::Down,
        KeyCode::PageDown,
        KeyCode::Home,
    ]) {
        press(&mut app, code);
        assert!(app.pending.is_none(), "{code:?}");
        render_to_string(&app, 100, 30);
    }
    for cmd in [
        Command::Rerun,
        Command::Export,
        Command::ReplayCase("x".into()),
    ] {
        assert!(execute(&mut app, cmd).is_none());
    }
    assert!(app.artifacts.is_none());
    assert_eq!(snapshot_tree(dir.path()), before);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.scroll, 1);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.should_quit);
}

// ---- V08: applicability and required-property parity on the saved screens ----

/// The same variants of the reviewed control as the CLI's V08 test, as (name, artifact,
/// verdicts-applied word, required-property lines the Invariants screen must show).
fn v08_cases() -> Vec<(&'static str, String, &'static str, Vec<&'static str>)> {
    let control = saved_sample("campaign-v1.json");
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
    let declared = |complete: &'static str, satisfied: &'static str, position: &'static str| {
        vec![complete, satisfied, position]
    };
    let inapplicable = serde_json::json!({"status": "inapplicable", "reason": "synthetic"});
    vec![
        (
            "held",
            control.clone(),
            "true",
            declared("complete: true", "satisfied: true", "at step 0: held"),
        ),
        (
            "none-applicable",
            saved_sample("exact-amounts.json"),
            "false",
            vec!["required properties: unknown"],
        ),
        (
            "unrecorded",
            saved_sample("legacy.json"),
            "unknown",
            vec!["required properties: unknown"],
        ),
        (
            "violated-position",
            outcome(
                serde_json::json!({"status": "violated", "observed": "synthetic"}),
                false,
            ),
            "true",
            declared("complete: true", "satisfied: false", "at step 0: violated"),
        ),
        (
            "missing-position",
            outcome(serde_json::json!({"status": "missing"}), false),
            "true",
            declared(
                "complete: false",
                "satisfied: unknown",
                "at step 0: missing",
            ),
        ),
        (
            "unknown-position",
            outcome(
                serde_json::json!({"status": "unknown", "reason": "synthetic"}),
                false,
            ),
            "true",
            declared(
                "complete: false",
                "satisfied: unknown",
                "at step 0: unknown",
            ),
        ),
        (
            "inapplicable-not-permitted",
            outcome(inapplicable.clone(), false),
            "true",
            declared(
                "complete: false",
                "satisfied: unknown",
                "at step 0: inapplicable",
            ),
        ),
        (
            "inapplicable-excluded",
            outcome(inapplicable, true),
            "true",
            declared(
                "complete: true",
                "satisfied: unknown",
                "at step 0: inapplicable",
            ),
        ),
        (
            "stale-digest",
            edit(&|ledger| ledger["observation_sha256"] = "0".repeat(64).into()),
            "true",
            vec!["required properties: unavailable"],
        ),
    ]
}

#[test]
fn v08_saved_screens_show_recorded_applicability_and_completeness() {
    for (name, json, applied, required) in v08_cases() {
        let mut app =
            App::from_saved(import_evidence(EvidenceKind::Campaign, &json).unwrap()).unwrap();
        let execution = saved_screen(&mut app, Screen::Execution);
        assert!(
            execution.contains(&format!("verdicts applied: {applied}")),
            "{name}\n{execution}"
        );
        let properties = saved_screen(&mut app, Screen::Invariants);
        for expected in required {
            assert!(
                properties.contains(expected),
                "{name}: {expected}\n{properties}"
            );
        }
    }
}

/// Every run lands in exactly one dashboard row, and only established required evidence
/// is `property-verified`.
#[test]
fn v08_dashboard_verifies_only_established_required_evidence() {
    const ROWS: [&str; 7] = [
        "property-verified (required evidence held): ",
        "check held, nothing required: ",
        "violated (required): ",
        "  incomplete: ",
        "  unavailable: ",
        "  inconclusive: ",
        "  failed: ",
    ];
    for (name, json, _, _) in v08_cases() {
        let mut app =
            App::from_saved(import_evidence(EvidenceKind::Campaign, &json).unwrap()).unwrap();
        let dashboard = saved_screen(&mut app, Screen::Dashboard);
        let counts: Vec<usize> = ROWS
            .iter()
            .map(|label| row(&dashboard, label).parse().unwrap())
            .collect();
        let executed: usize = row(&dashboard, "  executed: ").parse().unwrap();
        let rejected: usize = row(&dashboard, "  rejected: ").parse().unwrap();
        assert_eq!(counts.iter().sum::<usize>() + rejected, executed, "{name}");
        // The legacy campaign holds three runs: one unrecorded pass and two failures.
        let expected = match name {
            "held" => [1, 0, 0, 0, 0, 0, 0],
            "violated-position" => [0, 0, 1, 0, 0, 0, 0],
            "missing-position" | "unknown-position" | "inapplicable-not-permitted" => {
                [0, 0, 0, 1, 0, 0, 0]
            }
            "stale-digest" => [0, 0, 0, 0, 1, 0, 0],
            "inapplicable-excluded" | "none-applicable" => [0, 0, 0, 0, 0, 1, 0],
            "unrecorded" => [0, 0, 0, 0, 0, 1, 2],
            other => panic!("no expectation for {other}"),
        };
        assert_eq!(counts, expected, "{name}\n{dashboard}");
        assert!(dashboard.contains("Not property verification."), "{name}");
        assert_eq!(app.pending, None, "{name}");
    }
}

/// Reviewed declaration-identity samples and the historical control, read without a
/// declaration. Evidence that is mismatched or unestablished is never property-verified.
#[test]
fn v08_mismatched_and_unestablished_identity_are_never_property_verified() {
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
        .join("fixtures/declaration-identity");
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    assert_eq!(
        evidence_sha256(sums.as_bytes()),
        "b42d7ec9218f7725d3098a4d8ed284514f939a5b5a54e546f4c21e74bfd24f9d"
    );
    for (name, verified, complete, binding) in [
        (
            "campaign-bound-v1.json",
            "1",
            "complete: true",
            "binding: bound (as recorded",
        ),
        (
            "campaign-mismatched-v1.json",
            "0",
            "complete: false",
            "binding: mismatched",
        ),
        (
            "campaign-unbound-v1.json",
            "0",
            "complete: false",
            "binding: unestablished",
        ),
    ] {
        let bytes = std::fs::read(dir.join(name)).unwrap();
        let line = format!("{}  {name}", evidence_sha256(&bytes));
        assert!(sums.lines().any(|l| l == line), "{name}");
        let json = String::from_utf8(bytes).unwrap();
        let load =
            || App::from_saved(import_evidence(EvidenceKind::Campaign, &json).unwrap()).unwrap();
        let dashboard = snapshot_saved(load(), Screen::parse("dashboard").unwrap(), 140, 40);
        assert_eq!(
            row(&dashboard, "property-verified (required evidence held): "),
            verified,
            "{name}"
        );
        let properties = snapshot_saved(load(), Screen::parse("invariants").unwrap(), 140, 40);
        assert!(properties.contains(complete), "{name}\n{properties}");
        assert!(properties.contains(binding), "{name}\n{properties}");
        assert!(
            properties.contains("declaration sha256:"),
            "{name}\n{properties}"
        );
    }

    let historical = snapshot_saved(
        saved_app("campaign-v1.json"),
        Screen::parse("invariants").unwrap(),
        140,
        40,
    );
    assert!(
        historical.contains("binding: historical: no declaration digest"),
        "{historical}"
    );
    assert!(historical.contains("not recorded"), "{historical}");
    assert!(!historical.contains("binding: bound"), "{historical}");
}

#[test]
fn a_saved_scenario_context_names_the_declaration_binding() {
    let mut historical = saved_app("campaign-v1.json");
    let screen = saved_screen(&mut historical, Screen::Scenarios);
    assert!(
        screen.contains("declaration binding: historical: no declaration digest"),
        "{screen}"
    );
    // Archived evidence without a ledger claims no binding.
    let mut legacy = saved_app("legacy.json");
    assert!(!saved_screen(&mut legacy, Screen::Scenarios).contains("declaration binding"));
}

// ---- TUI12: read-only configuration preview ----

/// A spec whose setup call could never succeed, naming stand-in program files. A preview that
/// deployed or executed anything would fail on either.
fn preview_spec(dir: &Path) -> serde_json::Value {
    let target = dir.join("target.so");
    let companion = dir.join("companion.so");
    std::fs::write(&target, b"not an ELF: target").unwrap();
    std::fs::write(&companion, b"not an ELF: companion").unwrap();
    serde_json::json!({
        "config": {
            "target_id": "preview-control",
            "elf_path": target,
            "extra_programs": [{"label": "helper", "elf_path": companion}],
            "setup_calls": [{"data_hex": "ff", "fn_name": "always_fails", "accounts": []}]
        },
        "calls": [{"fn_name": "record", "accounts": []}]
    })
}

fn write_spec(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    path
}

fn preview_app(path: &Path) -> App {
    App::from_preview(load_preview(path, &"a".repeat(64)).unwrap())
}

/// Names and contents of every file in a directory.
fn contents(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| (entry.file_name(), std::fs::read(entry.path()).unwrap()))
        .collect();
    files.sort();
    files
}

fn page(app: &App) -> String {
    render_to_string(app, 200, 200)
}

#[test]
fn a_preview_shows_identity_and_programs_without_deploying_or_executing() {
    let dir = tempfile::tempdir().unwrap();
    let body = preview_spec(dir.path()).to_string();
    let path = write_spec(dir.path(), "spec.json", &body);
    let before = contents(dir.path());
    let preview = load_preview(&path, &"a".repeat(64)).unwrap();
    assert_eq!(preview.programs.len(), 2);
    assert_eq!(
        preview.programs[0].sha256,
        evidence_sha256(b"not an ELF: target")
    );
    assert_eq!(preview.sha256, evidence_sha256(body.as_bytes()));
    assert_eq!(preview.program_bytes, 18 + 21);

    let mut app = App::from_preview(preview);
    let shown = page(&app);
    for expected in [
        "PREVIEW ONLY",
        "target: preview-control",
        "programs (paths resolve from the working directory): 2, 39 bytes",
        "0: always_fails on target, 0 accounts",
        "not checked: deployment limits",
        "not enforced anywhere",
    ] {
        assert!(shown.contains(expected), "{expected}\n{shown}");
    }

    // No key asks for a run, export or replay, and the driver refuses them anyway.
    assert!(app.is_read_only());
    for key in ['r', 'e', 't', 'x', 'c', '1', '7', '/', ' ', '?'] {
        press(&mut app, KeyCode::Char(key));
        assert!(app.pending.is_none() && !app.should_quit, "{key}");
    }
    for key in [KeyCode::Enter, KeyCode::Tab, KeyCode::BackTab] {
        press(&mut app, key);
        assert!(app.pending.is_none(), "{key:?}");
    }
    for command in [
        Command::Rerun,
        Command::Export,
        Command::ReplayCase("rc_887f80cfe420065b".into()),
    ] {
        assert!(execute(&mut app, command).is_none());
    }
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll, 10);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.scroll, 9);
    press(&mut app, KeyCode::Home);
    assert_eq!(app.scroll, 0);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.should_quit);
    assert_eq!(contents(dir.path()), before);
}

#[test]
fn a_preview_refuses_invalid_unsupported_and_unavailable_input() {
    let dir = tempfile::tempdir().unwrap();
    let good = preview_spec(dir.path());
    let changed = |pointer: &str, value: serde_json::Value| {
        let mut spec = good.clone();
        *spec.pointer_mut(pointer).unwrap() = value;
        spec.to_string()
    };
    let mut unknown = good.clone();
    unknown["config"]["elf_pth"] = "typo".into();
    let duplicate = good
        .to_string()
        .replacen("\"config\":", "\"calls\":[],\"config\":", 1);
    let missing = dir.path().join("missing.so");
    for (name, body, state, detail) in [
        ("unknown", unknown.to_string(), "invalid", "unknown_field"),
        ("duplicate", duplicate, "invalid", "duplicate_key"),
        ("broken", "{".to_string(), "invalid", "syntax"),
        (
            "reserved",
            changed("/config/target_id", "demo-escrow".into()),
            "invalid",
            "reserved target",
        ),
        (
            "blank",
            changed("/config/target_id", " ".into()),
            "unsupported",
            "must not be blank",
        ),
        (
            "missing",
            changed("/config/elf_path", serde_json::json!(missing)),
            "unavailable",
            "program `target`",
        ),
        (
            "directory",
            changed(
                "/config/extra_programs/0/elf_path",
                serde_json::json!(dir.path()),
            ),
            "unavailable",
            "not a regular file",
        ),
    ] {
        let path = write_spec(dir.path(), &format!("{name}.json"), &body);
        let error = load_preview(&path, "lock").expect_err(name).to_string();
        assert!(error.starts_with(&format!("{state}: ")), "{name}: {error}");
        assert!(error.contains(detail), "{name}: {error}");
        assert_eq!(error.lines().count(), 1, "{name}: {error}");
    }
    let error = load_preview(&dir.path().join("absent.json"), "lock").expect_err("absent");
    assert!(error.to_string().starts_with("unavailable: "), "{error}");
    let error = load_preview(dir.path(), "lock").expect_err("a directory");
    assert!(error.to_string().contains("not a regular file"), "{error}");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let secret = dir.path().join("target.so");
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A privileged user can still read it, so only assert when the permission applies.
        if std::fs::File::open(&secret).is_err() {
            let path = write_spec(dir.path(), "unreadable.json", &good.to_string());
            let error = load_preview(&path, "lock").expect_err("unreadable");
            assert!(error.to_string().starts_with("unavailable: "), "{error}");
        }
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

#[test]
fn a_preview_enforces_the_document_program_and_total_byte_limits() {
    const MIB: u64 = 1024 * 1024;
    let dir = tempfile::tempdir().unwrap();
    let sized = |name: &str, len: u64| {
        let path = dir.path().join(name);
        std::fs::File::create(&path).unwrap().set_len(len).unwrap();
        path
    };
    let spec = |programs: &[PathBuf]| {
        let extra: Vec<_> = programs[1..]
            .iter()
            .enumerate()
            .map(|(i, path)| serde_json::json!({"label": format!("p{i}"), "elf_path": path}))
            .collect();
        let body = serde_json::json!({"config": {
            "target_id": "limits", "elf_path": programs[0], "extra_programs": extra
        }});
        write_spec(dir.path(), "spec.json", &body.to_string())
    };
    let full = sized("full.so", 16 * MIB);
    let one = sized("one.so", 1);
    let over = sized("over.so", 16 * MIB + 1);

    assert!(load_preview(&spec(std::slice::from_ref(&full)), "lock").is_ok());
    let error = load_preview(&spec(std::slice::from_ref(&over)), "lock").expect_err("one program");
    assert!(error.to_string().starts_with("too large: "), "{error}");
    let four = vec![full.clone(); 4];
    let preview = load_preview(&spec(&four), "lock").unwrap();
    assert_eq!(preview.program_bytes, 64 * MIB);
    let mut five = four;
    five.push(one);
    let error = load_preview(&spec(&five), "lock").expect_err("all programs");
    assert!(error.to_string().starts_with("too large: "), "{error}");

    let huge = sized("huge.json", 32 * MIB + 1);
    let error = load_preview(&huge, "lock").expect_err("document");
    assert!(error.to_string().starts_with("too large: "), "{error}");
}

#[test]
fn a_preview_renders_spec_text_inertly_and_bounds_long_lists() {
    let dir = tempfile::tempdir().unwrap();
    let hostile = "\u{1b}[2J\r\u{202e}\ntarget: forged";
    let mut spec = preview_spec(dir.path());
    spec["config"]["target_id"] = format!("t{hostile}").into();
    spec["config"]["extra_programs"][0]["label"] = format!("l{hostile}").into();
    spec["calls"] = (0..70)
        .map(|_| serde_json::json!({"fn_name": format!("f{hostile}"), "accounts": []}))
        .collect::<Vec<_>>()
        .into();
    let path = write_spec(dir.path(), "spec.json", &spec.to_string());
    let shown = page(&preview_app(&path));
    assert!(!shown.contains(['\u{1b}', '\r', '\u{202e}']), "{shown}");
    assert!(
        !shown
            .lines()
            .any(|line| line.trim_start_matches('│').starts_with("target: forged")),
        "{shown}"
    );
    assert!(shown.contains("\\x1b[2J"), "{shown}");
    assert!(
        shown.contains("calls: 70") && shown.contains("... 6 more not shown"),
        "{shown}"
    );
}

// ---- TUI15: saved instruction coverage ----

/// The reviewed control with `change` applied to its only run.
fn coverage_campaign(change: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value =
        serde_json::from_str(&saved_sample("campaign-v1.json")).unwrap();
    change(&mut value["runs"][0]);
    value.to_string()
}

/// The run's recorded program fingerprints, sorted as a coverage record must be.
fn fingerprints() -> Vec<(String, String)> {
    let value: serde_json::Value = serde_json::from_str(&saved_sample("campaign-v1.json")).unwrap();
    value["runs"][0]["trace"]["provenance"]["program_elf_sha256"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(program, digest)| (program.clone(), digest.as_str().unwrap().to_string()))
        .collect()
}

fn record(limit: u64, truncated: bool, binaries: &[(&str, &str, &[u64])]) -> serde_json::Value {
    let binaries: Vec<_> = binaries
        .iter()
        .map(|(program, digest, indices)| {
            serde_json::json!({
                "program_id": program, "elf_sha256": digest, "instruction_indices": indices
            })
        })
        .collect();
    serde_json::json!({
        "schema_version": 1,
        "runtime": {"state": "observed", "value": "synthetic-runtime"},
        "location_limit": limit,
        "truncated": truncated,
        "binaries": binaries
    })
}

fn with_coverage(record: serde_json::Value) -> String {
    coverage_campaign(|run| run["trace"]["instruction_coverage"] = record)
}

/// The Execution inspector of a saved campaign, tall enough to show every line.
fn inspector(json: &str) -> String {
    let imported = import_evidence(EvidenceKind::Campaign, json).unwrap();
    let app = App::from_saved(imported).unwrap();
    snapshot_saved(app, Screen::parse("execution").unwrap(), 200, 400)
}

#[test]
fn saved_coverage_lists_exact_locations_for_each_binary_without_a_percentage() {
    let programs = fingerprints();
    let [(first, first_digest), (second, second_digest)] = &programs[..] else {
        panic!("the control records two programs");
    };
    let large = u64::MAX;
    let json = with_coverage(record(
        100,
        false,
        &[
            (first, first_digest, &[0, 1, 2, 7, 9, 10]),
            (second, second_digest, &[9_007_199_254_740_993, large]),
        ],
    ));
    let shown = inspector(&json);
    for expected in [
        "instruction coverage: 8 observed location(s) in 2 binary(ies)",
        "the total is not recorded, so there is no percentage",
        "not evidence of any property or of complete testing",
        "record version: 1",
        "collecting runtime: synthetic-runtime",
        "retention limit: 100",
        "truncated: no",
        &format!("program: {first}"),
        &format!("elf sha256: {first_digest}"),
        &format!("program: {second}"),
        "identity: matches the run's recorded program fingerprint",
        "locations: 6: 0-2, 7, 9-10",
        &format!("locations: 2: 9007199254740993, {large}"),
    ] {
        assert!(shown.contains(expected), "{expected}\n{shown}");
    }
    assert!(
        !shown.contains('%') && !shown.contains("MISMATCH"),
        "{shown}"
    );

    // Reading and drawing change nothing and request nothing.
    let imported = import_evidence(EvidenceKind::Campaign, &json).unwrap();
    let mut app = App::from_saved(imported).unwrap();
    app.screen = Screen::parse("execution").unwrap();
    for key in [
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::Char('j'),
        KeyCode::Char('r'),
    ] {
        press(&mut app, key);
        assert!(app.pending.is_none());
    }
    assert_eq!(app.saved.as_ref().unwrap().source_json(), json);
}

#[test]
fn truncated_coverage_says_locations_were_omitted() {
    let (program, digest) = fingerprints().remove(0);
    let many: Vec<u64> = (0..100).map(|i| i * 2).collect();
    let shown = inspector(&with_coverage(record(
        100,
        true,
        &[(&program, &digest, &many)],
    )));
    for expected in [
        "100 observed location(s) in 1 binary(ies), TRUNCATED",
        "truncated: yes: at least one further location was omitted",
        "... 36 more range(s) not shown",
        "no retained location for: ",
        "(not the same as not executed)",
    ] {
        assert!(shown.contains(expected), "{expected}\n{shown}");
    }
}

#[test]
fn missing_coverage_is_never_shown_as_zero() {
    // A current trace with provenance but no record, an archived v1 campaign and a run with no
    // trace at all.
    for (name, json, summary) in [
        ("disabled", coverage_campaign(|_| {}), "not recorded"),
        ("historical", saved_sample("legacy.json"), "not recorded"),
        (
            "no trace",
            coverage_campaign(|run| {
                run.as_object_mut().unwrap().remove("trace");
            }),
            "unavailable: the run has no trace",
        ),
    ] {
        let shown = inspector(&json);
        assert!(
            shown.contains(&format!("instruction coverage: {summary}")),
            "{name}\n{shown}"
        );
        assert!(!shown.contains("observed location(s)"), "{name}\n{shown}");
        assert!(
            !shown.contains("observed instruction locations ("),
            "{name}"
        );
    }
    // A record with nothing retained is a record, and still not a coverage figure.
    let shown = inspector(&with_coverage(record(10, false, &[])));
    assert!(
        shown.contains("0 observed location(s) in 0 binary(ies)"),
        "{shown}"
    );
    assert!(shown.contains("no retained location for: "), "{shown}");
}

#[test]
fn malformed_coverage_is_marked_invalid_and_none_of_it_is_shown() {
    let digest = "a".repeat(64);
    let mut version = record(10, false, &[]);
    version["schema_version"] = 2.into();
    for (name, bad) in [
        ("unsorted", record(10, false, &[("p", &digest, &[2, 1])])),
        ("bad digest", record(10, false, &[("p", "ABC", &[1])])),
        ("over limit", record(1, false, &[("p", &digest, &[1, 2])])),
        (
            "false truncation",
            record(10, true, &[("p", &digest, &[1])]),
        ),
        ("unknown version", version),
    ] {
        let json = with_coverage(bad);
        let shown = inspector(&json);
        assert!(
            shown.contains("instruction coverage: INVALID record, not shown: "),
            "{name}\n{shown}"
        );
        for absent in [
            "observed location(s)",
            "observed instruction locations (",
            "locations:",
        ] {
            assert!(!shown.contains(absent), "{name}: {absent}\n{shown}");
        }
    }
}

#[test]
fn mismatched_coverage_identity_is_flagged() {
    let programs = fingerprints();
    let (program, digest) = &programs[0];
    let other = "d".repeat(64);
    let shown = inspector(&with_coverage(record(
        10,
        false,
        &[(program, &other, &[1])],
    )));
    assert!(shown.contains("IDENTITY MISMATCH"), "{shown}");
    assert!(
        shown.contains(&format!("MISMATCH: the run recorded sha256 {digest}")),
        "{shown}"
    );

    let shown = inspector(&with_coverage(record(
        10,
        false,
        &[("Unknown111", &other, &[1])],
    )));
    assert!(
        shown.contains("MISMATCH: the run recorded no fingerprint for this program"),
        "{shown}"
    );

    let json = coverage_campaign(|run| {
        run["trace"]["instruction_coverage"] = record(10, false, &[(program, digest, &[1])]);
        run["trace"].as_object_mut().unwrap().remove("provenance");
    });
    let shown = inspector(&json);
    assert!(shown.contains("identity: not checked"), "{shown}");
    assert!(!shown.contains("matches the run's"), "{shown}");

    // Text from the record cannot drive the terminal.
    let hostile = "p\u{1b}[2J\n\u{202e}";
    let shown = inspector(&with_coverage(record(
        10,
        false,
        &[(hostile, &other, &[1])],
    )));
    assert!(!shown.contains(['\u{1b}', '\u{202e}']), "{shown}");
}

#[test]
fn saved_help_states_the_limits_of_binding_and_coverage() {
    let help = snapshot_saved(
        saved_app("campaign-v1.json"),
        Screen::parse("help").unwrap(),
        170,
        60,
    );
    assert!(
        help.contains("Declaration binding is shown as recorded. It is not an acceptance."),
        "{help}"
    );
    assert!(
        help.contains("a run without a record is not zero coverage"),
        "{help}"
    );
}

#[test]
fn the_analysis_screen_says_what_it_has_and_what_it_needs() {
    let dir = std::env::temp_dir().join(format!("ts-tui-analysis-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut app = App::new(opts(VULN, dir.clone()));
    press(&mut app, KeyCode::Char('0'));
    assert_eq!(app.screen, Screen::Analysis);
    let lines = tokenscope_tui::analysis::lines(&app).join("\n");
    for needle in [
        "Campaign progress",
        "Observed coverage",
        "Available when the campaign has finished.",
        "Worker execution and resource limits",
        "No worker record in",
        "Chains and sessions",
        "Differential results",
        "Economic findings",
    ] {
        assert!(lines.contains(needle), "missing `{needle}` in:\n{lines}");
    }
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn worker_events_show_active_queued_failed_and_limits_and_an_incomplete_run_has_no_campaign() {
    use tokenscope_tui::runner::{RunEvent, WorkerSnapshot};
    let mut app = fresh();
    app.apply(RunEvent::Started { total: 4 });
    app.apply(RunEvent::Workers(Box::new(WorkerSnapshot {
        workers: 2,
        active: vec!["fee-2pct-deposit".into()],
        queued: 1,
        completed: 1,
        resumed: 0,
        failed: vec![("runaway".into(), "TimedOut after 2 attempt(s)".into())],
        limits: vec![("memory".into(), "enforced_by_watchdog".into())],
        refused: None,
        cancelling: false,
    })));
    let text = tokenscope_tui::analysis::lines(&app).join("\n");
    for needle in [
        "2 worker(s): 1 active, 1 queued, 1 completed",
        "running: fee-2pct-deposit",
        "failed: runaway: TimedOut after 2 attempt(s)",
        "resource limit memory: enforced_by_watchdog",
        "not collected in worker mode",
    ] {
        assert!(text.contains(needle), "missing `{needle}` in:\n{text}");
    }
    app.apply(RunEvent::Incomplete {
        completed: 1,
        total: 4,
    });
    assert!(!app.running && app.incomplete && app.campaign.is_none());
    assert!(app.status.contains("incomplete"), "{}", app.status);
    assert!(
        tokenscope_tui::analysis::lines(&app)
            .join("\n")
            .contains("incomplete: worker failures")
    );
}
