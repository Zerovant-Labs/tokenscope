//! Rendering. Pure functions from [`App`] state to widgets; nothing here executes programs.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Gauge, List, ListItem, ListState, Paragraph, Tabs, Wrap},
};
use tokenscope_invariants::{Verdict, extended_catalog};
use tokenscope_model::{
    Action, Campaign, CorpusCase, IdentityBinding, MintExtension, ObservationModel,
    ObservedBinaryLocations, OutcomeClass, RunRecord, SCHEMA_VERSION, Severity, Snapshot,
    StepStatus, Totals,
    evidence_view::{
        DisplayValue, Evidence, EvidenceKind, ExecutionView, FindingView, ObservationView,
        Quantity, RawSnapshotView, RunFacts, StepView, ViewStatus,
    },
    trace::ExecutionProvenance,
};
use tokenscope_report::{import_evidence, render_finding_text};

use crate::app::{App, Comparison, Screen, SpecPreview};

fn outcome(o: OutcomeClass) -> (&'static str, Color) {
    match o {
        OutcomeClass::Pass => ("pass", Color::Green),
        OutcomeClass::SetupError => ("setup-error", Color::Magenta),
        OutcomeClass::ExecutionFailure => ("execution-failure", Color::Yellow),
        OutcomeClass::InvariantViolation => ("invariant-violation", Color::Red),
        OutcomeClass::SuspectedVulnerability => ("suspected-vulnerability", Color::LightRed),
    }
}

fn severity_color(s: Severity) -> Color {
    match s {
        Severity::Info => Color::Gray,
        Severity::Low => Color::Cyan,
        Severity::Medium => Color::Yellow,
        Severity::High => Color::Red,
    }
}

/// Counts over the runs completed so far (live during a campaign).
pub fn live_totals(runs: &[RunRecord]) -> Totals {
    let mut t = Totals {
        executed: runs.len(),
        ..Totals::default()
    };
    for r in runs {
        match r.outcome {
            OutcomeClass::Pass => t.passed += 1,
            OutcomeClass::ExecutionFailure => t.execution_failures += 1,
            OutcomeClass::InvariantViolation | OutcomeClass::SuspectedVulnerability => {
                t.invariant_violations += 1
            }
            OutcomeClass::SetupError => t.setup_errors += 1,
        }
        t.findings += r.findings.len();
    }
    t
}

/// Run counts by what each run establishes. A run that happened falls in exactly one row after
/// `executed`, or in `setup_error`. Verdicts, completeness and satisfaction are the Framework's.
#[derive(Default)]
struct Breakdown {
    executed: usize,
    verified: usize,
    undeclared_held: usize,
    violated: usize,
    incomplete: usize,
    unavailable: usize,
    untested: usize,
    unknown: usize,
    unsupported: usize,
    failed: usize,
    rejected: usize,
    setup_error: usize,
}

/// What a run's required-property evidence establishes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Required {
    /// No declaration was recorded.
    Undeclared,
    /// Every declared position is accounted for and the expectation held.
    Verified,
    /// A declared property was violated.
    Violated,
    /// A declared position is missing, unknown or excluded without permission.
    Incomplete,
    /// Complete, but no applicable check established it.
    NotApplied,
    /// The ledger cannot be read against this trace, for example a stale digest.
    Unavailable,
}

fn required_evidence(app: &App, index: usize) -> Required {
    // Projecting a live run costs a serialization, and this runs for every run on every frame.
    // A run that records no ledger declares nothing, so only the others are projected.
    let ledger = app.runs[index]
        .trace
        .as_ref()
        .and_then(|trace| trace.required_property_evidence.as_ref());
    if ledger.is_none() {
        return Required::Undeclared;
    }
    let execution = execution_of(app, index);
    match execution.as_ref().map(|e| &e.required_properties) {
        Some(Evidence::Observed { value }) => match value.satisfied.value() {
            Some(false) => Required::Violated,
            _ if !value.complete => Required::Incomplete,
            Some(true) => Required::Verified,
            None => Required::NotApplied,
        },
        Some(Evidence::Unavailable | Evidence::Redacted | Evidence::Missing) => {
            Required::Unavailable
        }
        Some(Evidence::Absent | Evidence::Unknown) | None => Required::Undeclared,
    }
}

fn breakdown(app: &App) -> Breakdown {
    let mut b = Breakdown::default();
    for (index, run) in app.runs.iter().enumerate() {
        if run.outcome == OutcomeClass::SetupError {
            b.setup_error += 1;
            continue;
        }
        b.executed += 1;
        let status = if app.is_read_only() {
            app.saved_run(index)
                .map_or(ViewStatus::Unavailable, |view| view.status)
        } else {
            RunFacts::from_run(run).status()
        };
        let required = required_evidence(app, index);
        let row = match (required, status) {
            (Required::Violated, _) => &mut b.violated,
            (_, ViewStatus::Failed) => &mut b.failed,
            (_, ViewStatus::Rejected) => &mut b.rejected,
            (Required::Unavailable, _) => &mut b.unavailable,
            (Required::Incomplete, _) => &mut b.incomplete,
            (_, ViewStatus::Untested) => &mut b.untested,
            (_, ViewStatus::Unsupported) => &mut b.unsupported,
            (_, ViewStatus::Unavailable) => &mut b.unknown,
            (Required::Verified, ViewStatus::Held | ViewStatus::Succeeded) => &mut b.verified,
            (Required::NotApplied, _) => &mut b.untested,
            (Required::Undeclared, ViewStatus::Held | ViewStatus::Succeeded) => {
                &mut b.undeclared_held
            }
        };
        *row += 1;
    }
    b
}

/// The status rows of a dashboard. Words carry the meaning; color only accents it.
fn status_lines(app: &App) -> Vec<Line<'static>> {
    let b = breakdown(app);
    let row =
        |text: String, color: Color| Line::from(Span::styled(text, Style::default().fg(color)));
    let cancelled = if app.is_read_only() {
        // A cancelled campaign is never saved, and a saved file does not say so either way.
        "not recorded in a saved file".to_string()
    } else if app.cancelled {
        app.total.saturating_sub(app.runs.len()).to_string()
    } else {
        "0".to_string()
    };
    vec![
        plain("status (what each run establishes):"),
        plain(format!("  executed: {}", b.executed)),
        row(
            format!(
                "  property-verified (required evidence held): {}",
                b.verified
            ),
            Color::Green,
        ),
        row(
            format!("  check held, nothing required: {}", b.undeclared_held),
            Color::Gray,
        ),
        row(format!("  violated (required): {}", b.violated), Color::Red),
        row(format!("  incomplete: {}", b.incomplete), Color::Yellow),
        row(format!("  unavailable: {}", b.unavailable), Color::Yellow),
        row(
            format!(
                "  inconclusive: {} (untested {}, unknown {}, unsupported {})",
                b.untested + b.unknown + b.unsupported,
                b.untested,
                b.unknown,
                b.unsupported
            ),
            Color::Gray,
        ),
        row(format!("  failed: {}", b.failed), Color::Red),
        row(format!("  rejected: {}", b.rejected), Color::Yellow),
        row(format!("  setup-error: {}", b.setup_error), Color::Magenta),
        row(format!("  cancelled, not run: {cancelled}"), Color::Yellow),
    ]
}

/// One line about what produced the evidence, from the provenance each run recorded.
fn provenance_line<'a>(runs: impl Iterator<Item = Option<&'a ExecutionProvenance>>) -> String {
    let mut total = 0;
    let mut recorded = 0;
    let mut locks = std::collections::BTreeSet::new();
    let mut programs = std::collections::BTreeSet::new();
    for run in runs {
        total += 1;
        if let Some(provenance) = run {
            recorded += 1;
            locks.insert(provenance.runtime_dependency_lock_sha256.as_str());
            programs.extend(provenance.program_elf_sha256.values().map(String::as_str));
        }
    }
    if recorded == 0 {
        return "Provenance: unknown, no run records it.".into();
    }
    let lock = match locks.iter().next() {
        Some(lock) if locks.len() == 1 => {
            format!("build lock {}", lock.chars().take(16).collect::<String>())
        }
        _ => format!("{} different build locks", locks.len()),
    };
    let missing = if recorded < total {
        format!(", unknown for {} of {total} runs", total - recorded)
    } else {
        String::new()
    };
    format!(
        "Provenance: {lock}, {} program ELF digests{missing}.",
        programs.len()
    )
}

/// Width below which the ten tab titles no longer fit and only the current one is shown.
const FULL_TAB_WIDTH: u16 = 126;

/// Text from files, logs or programs, made safe to draw: control characters and characters that
/// reorder or hide text are written out as visible escapes instead of reaching the terminal.
fn safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\t' => out.push_str("    "),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", u32::from(c))),
            // Zero-width space, direction marks and overrides, separators and the byte order
            // mark. Joiners stay, since scripts and emoji need them.
            '\u{061c}'
            | '\u{200b}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}' => {
                out.push_str(&format!("\\u{{{:04x}}}", u32::from(ch)));
            }
            c => out.push(c),
        }
    }
    out
}

fn block(title: impl Into<String>) -> Block<'static> {
    Block::bordered().title(title.into())
}

fn selectable(
    items: Vec<ListItem<'static>>,
    sel: usize,
    title: String,
) -> (List<'static>, ListState) {
    let mut st = ListState::default();
    if !items.is_empty() {
        st.select(Some(sel.min(items.len() - 1)));
    }
    let list = List::new(items)
        .block(block(title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");
    (list, st)
}

fn fee_label(r: &RunRecord) -> String {
    let fee = match r.scenario.mint.transfer_fee {
        None => "no fee ext".into(),
        Some(f) if f.maximum_fee == u64::MAX => format!("fee {}bp", f.basis_points),
        Some(f) => format!("fee {}bp max {}", f.basis_points, f.maximum_fee),
    };
    if r.scenario.extensions.is_empty() {
        fee
    } else {
        let exts: Vec<_> = r.scenario.extensions.iter().map(|e| e.name()).collect();
        format!("{fee} [{}]", exts.join(","))
    }
}

fn action_label(a: Action) -> String {
    // Debug output (`Deposit { amount: 5 }`, `Pause`, ...) is stable and covers every action.
    format!("{a:?}")
}

fn snap_line(label: &str, s: &Snapshot) -> String {
    let mut line = format!(
        "  {label}: vault={} withheld={} recorded={} depositor={} destination={} frozen={} attacker={}",
        s.vault_amount,
        s.vault_withheld.map_or("-".into(), |w| w.to_string()),
        s.escrow_recorded,
        s.depositor_balance,
        s.destination_balance,
        s.depositor_frozen,
        s.attacker_balance
    );
    // Extension state is shown only when it is in play, to keep baseline output unchanged.
    if s.vault_frozen {
        line.push_str(" vault_frozen=true");
    }
    if let Some(p) = s.mint_paused {
        line.push_str(&format!(" paused={p}"));
    }
    if s.source_cpi_guard {
        line.push_str(" cpi_guard=on");
    }
    if s.delegate_allowance > 0 {
        line.push_str(&format!(" delegate_allowance={}", s.delegate_allowance));
    }
    if let Some(n) = s.hook_invocations {
        line.push_str(&format!(" hook_calls={n}"));
    }
    if s.issuer_balance > 0 {
        line.push_str(&format!(" issuer={}", s.issuer_balance));
    }
    line
}

/// How a recorded ledger stands against the declaration it names, in Framework's terms. This
/// labels what was recorded. It is not an acceptance result.
fn declaration_binding(identity: Option<IdentityBinding>, digest: Option<&str>) -> &'static str {
    match (identity, digest) {
        (Some(IdentityBinding::Bound), Some(value)) if well_formed(value) => {
            "bound (as recorded, not an acceptance)"
        }
        (Some(IdentityBinding::Mismatched), _) => "mismatched",
        (None, None) => "historical: no declaration digest recorded",
        _ => "unestablished",
    }
}

/// The recorded digest is file text. Only a well-formed SHA-256 is printed.
fn shown_digest(digest: Option<&str>) -> &str {
    match digest {
        None => "not recorded",
        Some(value) if well_formed(value) => value,
        Some(_) => "malformed",
    }
}

fn well_formed(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn para(lines: Vec<Line<'static>>, title: impl Into<String>, scroll: u16) -> Paragraph<'static> {
    Paragraph::new(Text::from(lines))
        .block(block(title))
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
}

fn plain(s: impl Into<String>) -> Line<'static> {
    Line::from(safe(&s.into()))
}

fn kv(k: &str, v: impl Into<String>) -> Line<'static> {
    Line::from(vec![
        Span::styled(
            format!("{k}: "),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::raw(safe(&v.into())),
    ])
}

/// Status and key hint. On a narrow terminal the way out comes first so it is never cut off.
fn footer_line(app: &App, hint: &str, width: u16) -> Paragraph<'static> {
    let status = safe(&app.status);
    Paragraph::new(if width < FULL_TAB_WIDTH {
        format!("? help  q quit | {status}")
    } else {
        format!("{status} | {hint}")
    })
}

/// Most entries of one kind that the preview lists.
const PREVIEW_ROWS: usize = 64;

/// The first [`PREVIEW_ROWS`] entries of a list, and how many were left out.
fn listed<T>(lines: &mut Vec<Line<'static>>, items: &[T], row: impl Fn(usize, &T) -> String) {
    lines.extend(
        items
            .iter()
            .take(PREVIEW_ROWS)
            .enumerate()
            .map(|(index, item)| plain(format!("  {}", row(index, item)))),
    );
    if let Some(more) = items
        .len()
        .checked_sub(PREVIEW_ROWS)
        .filter(|more| *more > 0)
    {
        lines.push(plain(format!("  ... {more} more not shown")));
    }
}

/// A read-only configuration preview. Every value from the spec goes through [`plain`] or
/// [`kv`], which escape it.
/// Assessment pages: a tab row, the current page's text, and a footer. Read-only.
fn document(frame: &mut Frame, app: &App, doc: &crate::app::DocumentView) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let selected = doc.page.min(doc.pages.len().saturating_sub(1));
    let title = format!("TokenScope assessment - {}", safe(&doc.source));
    let names: Vec<String> = doc
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if i == selected {
                format!("[{} {}]", i + 1, safe(&p.name))
            } else {
                format!("{} {}", i + 1, safe(&p.name))
            }
        })
        .collect();
    frame.render_widget(
        Tabs::new(names)
            .select(selected)
            .block(block(title))
            .highlight_style(Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)),
        header,
    );
    let (name, lines) = match doc.pages.get(selected) {
        Some(page) => (
            page.name.clone(),
            page.text.lines().map(plain).collect::<Vec<_>>(),
        ),
        None => (
            "none".into(),
            vec![plain("No assessment files were found.")],
        ),
    };
    frame.render_widget(para(lines, name, app.scroll), body);
    let hint = "1-9/Tab/h/l pages  j/k PgUp/PgDn scroll  q quit  (read-only)";
    frame.render_widget(footer_line(app, hint, footer.width), footer);
}

fn preview(frame: &mut Frame, app: &App, preview: &SpecPreview) {
    let [body, footer] =
        Layout::vertical([Constraint::Min(5), Constraint::Length(1)]).areas(frame.area());
    let spec = &preview.spec;
    let config = &spec.config;
    let mut lines = vec![
        plain(
            "PREVIEW ONLY. Nothing is deployed or executed, and running a spec here is disabled.",
        ),
        plain("A valid preview does not mean the target deploys or runs, or that it is safe."),
        plain(
            "A spec is developer code: `tokenscope run --spec` executes its programs in-process, with no sandbox.",
        ),
        plain(""),
        kv("target", config.target_id.clone()),
        kv(
            "program id",
            config
                .program_id
                .clone()
                .unwrap_or_else(|| "not given; derived from the target name at deployment".into()),
        ),
        kv("spec file", preview.path.display().to_string()),
        kv("spec bytes", preview.bytes.to_string()),
        kv("spec sha256", preview.sha256.clone()),
        kv("build lock sha256", preview.lock_sha256.clone()),
        kv("version", env!("CARGO_PKG_VERSION")),
        plain(""),
        plain(format!(
            "programs (paths resolve from the working directory): {}, {} bytes",
            preview.programs.len(),
            preview.program_bytes
        )),
    ];
    for program in preview.programs.iter().take(PREVIEW_ROWS) {
        lines.push(plain(format!("  {}", program.label)));
        lines.push(plain(format!("    written: {}", program.written.display())));
        lines.push(plain(format!(
            "    resolved: {}",
            program.resolved.display()
        )));
        lines.push(plain(format!(
            "    {} bytes, sha256 {}",
            program.bytes, program.sha256
        )));
    }
    if preview.programs.len() > PREVIEW_ROWS {
        lines.push(plain(format!(
            "  ... {} more not shown",
            preview.programs.len() - PREVIEW_ROWS
        )));
    }
    lines.push(plain(format!("mints: {}", config.mints.len())));
    listed(&mut lines, &config.mints, |_, mint| {
        format!("{} decimals {}", mint.label, mint.decimals)
    });
    lines.push(plain(format!("accounts: {}", config.accounts.len())));
    listed(&mut lines, &config.accounts, |_, account| {
        format!(
            "{} kind {} role {}",
            account.label, account.kind, account.role
        )
    });
    for (title, calls) in [("setup calls", &config.setup_calls), ("calls", &spec.calls)] {
        lines.push(plain(format!("{title}: {}", calls.len())));
        listed(&mut lines, calls, |index, call| {
            format!(
                "{index}: {} on {}, {} accounts",
                call.fn_name.as_deref().unwrap_or("unnamed"),
                call.program_label.as_deref().unwrap_or("target"),
                call.accounts.len()
            )
        });
    }
    lines.push(plain(format!("checks: {}", spec.checks.len())));
    listed(&mut lines, &spec.checks, |_, check| {
        format!("{} {} {}", check.id, check.severity, check.op)
    });
    lines.push(kv(
        "scenario",
        spec.scenario
            .as_ref()
            .map_or_else(|| "none".to_string(), |scenario| scenario.name.clone()),
    ));
    lines.extend(
        [
            "",
            "checked: strict fields and values, document and value limits, program sizes (16 MiB each, 64 MiB together)",
            "not checked: deployment limits on accounts, mints, programs, setup calls and account data",
            "not checked: that a program file is a loadable program",
            "not enforced anywhere: a memory ceiling, a deadline or a sandbox for execution",
        ]
        .map(plain),
    );
    frame.render_widget(
        para(lines, "Generic target preview (read-only)", app.scroll),
        body,
    );
    frame.render_widget(
        Paragraph::new("up/down, page up/down scroll | q quit"),
        footer,
    );
}

/// Draw the whole UI.
pub fn draw(frame: &mut Frame, app: &App) {
    if let Some(doc) = &app.document {
        document(frame, app, doc);
        return;
    }
    if let Some(spec) = &app.preview {
        preview(frame, app, spec);
        return;
    }
    if let Some(comparison) = &app.comparison {
        compare::draw(frame, app, comparison);
        return;
    }
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let selected = Screen::ALL
        .iter()
        .position(|s| *s == app.screen)
        .unwrap_or(0);
    let title = format!("TokenScope - {}", safe(&app.opts.target));
    if header.width < FULL_TAB_WIDTH {
        let current = format!(
            "[{} {}]  screen {} of {}, Tab for next",
            selected + 1,
            app.screen.title(),
            selected + 1,
            Screen::ALL.len()
        );
        frame.render_widget(Paragraph::new(current).block(block(title)), header);
    } else {
        // Brackets mark the current screen where color and text styles are not shown.
        let titles: Vec<String> = Screen::ALL
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if i == selected {
                    format!("[{} {}]", i + 1, s.title())
                } else {
                    format!("{} {}", i + 1, s.title())
                }
            })
            .collect();
        frame.render_widget(
            Tabs::new(titles)
                .select(selected)
                .block(block(title))
                .highlight_style(
                    Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                ),
            header,
        );
    }
    if app.is_read_only() {
        saved::draw(frame, app, body);
        let hint =
            "1-9, 0/Tab screens  j/k move  / filter  PgUp/PgDn scroll  ? help  q quit  (read-only)";
        frame.render_widget(footer_line(app, hint, footer.width), footer);
        return;
    }
    match app.screen {
        Screen::Dashboard => dashboard(frame, app, body),
        Screen::Scenarios => scenarios(frame, app, body),
        Screen::Execution => execution(frame, app, body),
        Screen::Findings => findings(frame, app, body),
        Screen::TokenConfig => token_config(frame, app, body),
        Screen::Invariants => invariants(frame, app, body),
        Screen::Corpus => corpus(frame, app, body),
        Screen::Reports => reports(frame, app, body),
        Screen::Help => help(frame, app, body),
        Screen::Analysis => analysis(frame, app, body),
    }
    let hint = "1-9, 0/Tab screens  j/k move  / filter  c cancel  r rerun  t target  x extended  e export  p replay  ? help  q quit";
    frame.render_widget(footer_line(app, hint, footer.width), footer);
}

fn dashboard(frame: &mut Frame, app: &App, area: Rect) {
    let [banner, top, bottom] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(3),
        Constraint::Min(3),
    ])
    .areas(area);
    let scope = vec![
        plain(format!(
            "Scope: local SVM run of {}, {} invariants. A held check is not a safety claim.",
            app.opts.target,
            if app.opts.extended {
                "extended"
            } else {
                "core"
            }
        )),
        plain(provenance_line(app.runs.iter().map(|run| {
            run.trace
                .as_ref()
                .and_then(|trace| trace.provenance.as_ref())
        }))),
    ];
    frame.render_widget(para(scope, "Scope and provenance", 0), banner);
    let done = app.runs.len();
    let ratio = if app.total == 0 {
        0.0
    } else {
        (done as f64 / app.total as f64).min(1.0)
    };
    frame.render_widget(
        Gauge::default()
            .block(block("Progress"))
            .gauge_style(Style::default().fg(if app.running {
                Color::Cyan
            } else if app.cancelled {
                Color::Yellow
            } else {
                Color::Green
            }))
            .ratio(ratio)
            .label(format!(
                "{done}/{} scenarios{}",
                app.total,
                if app.running {
                    " (running)"
                } else if app.cancelled {
                    " (cancelled, incomplete)"
                } else {
                    " (finished)"
                }
            )),
        top,
    );
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(bottom);
    let t = live_totals(&app.runs);
    let inv_count = app.invariant_catalog().len();
    let mut lines = vec![
        kv("target", app.opts.target.clone()),
        kv("suite", format!("{:?}", app.opts.suite)),
        kv(
            "invariants",
            format!(
                "{} ({inv_count})",
                if app.opts.extended {
                    "extended"
                } else {
                    "core"
                }
            ),
        ),
        kv("seed", app.opts.seed.to_string()),
        kv("duration", format!("{:.1}s", app.elapsed.as_secs_f64())),
        kv("executed", t.executed.to_string()),
        Line::from(vec![Span::styled(
            format!("pass: {}", t.passed),
            Style::default().fg(Color::Green),
        )]),
        Line::from(vec![Span::styled(
            format!("execution failures: {}", t.execution_failures),
            Style::default().fg(Color::Yellow),
        )]),
        Line::from(vec![Span::styled(
            format!("invariant violations: {}", t.invariant_violations),
            Style::default().fg(Color::Red),
        )]),
        Line::from(vec![Span::styled(
            format!("setup errors: {}", t.setup_errors),
            Style::default().fg(Color::Magenta),
        )]),
        kv("findings", t.findings.to_string()),
    ];
    if let Some(c) = &app.campaign {
        lines.push(kv("campaign", c.id.clone()));
    }
    lines.extend(status_lines(app));
    frame.render_widget(para(lines, "Campaign", app.scroll), left);
    let skip = app
        .activity
        .len()
        .saturating_sub(right.height.saturating_sub(2) as usize);
    let items: Vec<ListItem> = app
        .activity
        .iter()
        .skip(skip)
        .map(|l| ListItem::new(safe(l)))
        .collect();
    frame.render_widget(List::new(items).block(block("Activity")), right);
}

fn scenarios(frame: &mut Frame, app: &App, area: Rect) {
    let vis = app.visible_runs();
    let items: Vec<ListItem> = vis
        .iter()
        .map(|&i| {
            let r = &app.runs[i];
            let (label, color) = outcome(r.outcome);
            ListItem::new(Line::from(vec![
                Span::styled(format!("{label:<20}"), Style::default().fg(color)),
                Span::raw(safe(&format!(
                    " {:<32} {} seed={} {}",
                    r.scenario.name,
                    r.scenario_id,
                    r.scenario.seed,
                    fee_label(r)
                ))),
            ]))
        })
        .collect();
    let title = format!(
        "Scenarios ({}/{}) filter: {}{}",
        vis.len(),
        app.runs.len(),
        if app.filter.is_empty() {
            "(none; press /)"
        } else {
            &app.filter
        },
        if app.filtering { "_" } else { "" }
    );
    let (list, mut st) = selectable(items, app.selected, title);
    frame.render_stateful_widget(list, area, &mut st);
}

fn no_selection(frame: &mut Frame, area: Rect, what: &str) {
    frame.render_widget(
        para(
            vec![plain(format!("No {what} to show yet."))],
            what.to_string(),
            0,
        ),
        area,
    );
}

fn execution(frame: &mut Frame, app: &App, area: Rect) {
    let Some(r) = app.selected_run() else {
        return no_selection(frame, area, "scenario");
    };
    let (label, color) = outcome(r.outcome);
    let mut lines = vec![
        Line::from(vec![
            Span::styled("scenario: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(safe(&format!(
                "{} ({}) -> ",
                r.scenario.name, r.scenario_id
            ))),
            Span::styled(label, Style::default().fg(color)),
        ]),
        kv("target", r.scenario.target.clone()),
        kv("status", RunFacts::from_run(r).status().label()),
    ];
    if let Some(e) = &r.setup_error {
        lines.push(kv("setup error", e.clone()));
    }
    // A generic trace has no escrow state, so it is drawn from the shared projection instead of
    // escrow snapshots whose zero values would be placeholders.
    let generic = r
        .trace
        .as_ref()
        .is_some_and(|t| t.observation_model == ObservationModel::Generic);
    if generic {
        match projected_execution(r) {
            Some(execution) => saved::execution_lines(&execution, &mut lines),
            None => lines.push(kv("execution", "unavailable")),
        }
    } else if let Some(t) = &r.trace {
        lines.push(plain("accounts:"));
        for a in &t.accounts {
            lines.push(plain(format!("  {:<22} {}", a.label, a.address)));
        }
        lines.push(plain(snap_line("initial", &t.initial)));
        for s in &t.steps {
            let status = match &s.status {
                StepStatus::Ok => "ok".to_string(),
                StepStatus::Failed { error } if s.action.expects_rejection() => {
                    format!("FAILED (rejection expected): {error}")
                }
                StepStatus::Failed { error } => format!("FAILED: {error}"),
            };
            lines.push(plain(""));
            lines.push(plain(format!(
                "step {}: {} -> {status} ({} CU)",
                s.index,
                action_label(s.action),
                s.compute_units
            )));
            lines.push(plain(snap_line("before", &s.before)));
            lines.push(plain(snap_line("after ", &s.after)));
            for l in &s.logs {
                lines.push(plain(format!("    log: {l}")));
            }
        }
        // Raw accounts, when the trace recorded them, after the escrow view.
        if let Some(execution) = projected_execution(r) {
            saved::raw_account_lines(&execution, &mut lines);
        }
    }
    frame.render_widget(
        para(
            lines,
            "Execution inspector (PgUp/PgDn scroll, j/k scenario)",
            app.scroll,
        ),
        area,
    );
}

/// The projection of the run at `index`: recorded in a saved view, projected from a live run.
fn execution_of(app: &App, index: usize) -> Option<ExecutionView> {
    if app.is_read_only() {
        app.saved_run(index)?.execution.value().cloned()
    } else {
        projected_execution(app.runs.get(index)?)
    }
}

/// What a finding rests on and what it does not establish, for the selected finding.
fn finding_context(app: &App) -> Vec<Line<'static>> {
    let (Some(finding), Some(index)) = (app.selected_finding(), app.selected_finding_run()) else {
        return Vec::new();
    };
    let run = &app.runs[index];
    let execution = execution_of(app, index);
    let applied = execution.as_ref().map_or_else(
        || "unknown".to_string(),
        |e| saved::flag(&e.has_applicable_verdicts),
    );
    let required = match execution.as_ref().map(|e| (&e.required_properties, e)) {
        None => "unavailable, no trace".to_string(),
        Some((Evidence::Observed { value }, execution)) => {
            match value
                .properties
                .iter()
                .position(|p| p.property_id == finding.invariant_id)
            {
                None => "this invariant is not in the run's declaration".into(),
                Some(property) => {
                    let positions: Vec<String> = execution
                        .required_positions
                        .value()
                        .into_iter()
                        .flatten()
                        .filter(|p| p.property_index == property)
                        .map(|p| format!("step {} {}", p.step_index, saved::snake(&p.status)))
                        .collect();
                    format!("declared, {}", positions.join(", "))
                }
            }
        }
        Some((other, _)) => saved::state(other),
    };
    let source = app.saved_view().map_or_else(
        || {
            app.campaign.as_ref().map_or_else(
                || "live campaign, not finished".to_string(),
                |c| format!("campaign {}", c.id),
            )
        },
        |view| format!("saved file sha256 {}", view.source.sha256),
    );
    vec![
        plain("Observed finding. Exploitability is NOT confirmed. Review: not recorded."),
        kv("finding id", finding.id.clone()),
        kv(
            "evidence",
            format!(
                "run {index}, scenario {} ({})",
                run.scenario.name, finding.scenario_id
            ),
        ),
        kv("source", source),
        kv("verdicts applied", applied),
        kv("required-property record", required),
        kv(
            "reproduce (shown, not run)",
            finding.reproduction.command.clone(),
        ),
        plain(""),
    ]
}

/// The shared projection of one live run's execution, as a saved campaign of it would read.
fn projected_execution(run: &RunRecord) -> Option<ExecutionView> {
    let campaign = Campaign::new(
        run.scenario.target.clone(),
        run.scenario.seed,
        vec![run.clone()],
    );
    let imported = import_evidence(EvidenceKind::Campaign, &campaign.to_json()).ok()?;
    let runs = imported.view.runs.value()?;
    runs.first()?.execution.value().cloned()
}

fn findings(frame: &mut Frame, app: &App, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(area);
    let all = app.findings();
    let items: Vec<ListItem> = all
        .iter()
        .map(|f| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:<6?}", f.severity),
                    Style::default().fg(severity_color(f.severity)),
                ),
                Span::raw(safe(&format!(" {} {}", f.invariant_id, f.id))),
            ]))
        })
        .collect();
    let (list, mut st) = selectable(items, app.finding_sel, format!("Findings ({})", all.len()));
    frame.render_stateful_widget(list, left, &mut st);
    let detail = match app.selected_finding() {
        Some(f) => {
            let mut lines = finding_context(app);
            lines.extend(render_finding_text(f).lines().map(|l| plain(l.to_string())));
            lines
        }
        None => vec![plain("No findings.")],
    };
    frame.render_widget(para(detail, "Evidence", app.scroll), right);
}

/// Mint and account configuration, keeping apart what the scenario configured, what the trace
/// observed and what neither establishes.
fn token_config(frame: &mut Frame, app: &App, area: Rect) {
    let Some(r) = app.selected_run() else {
        return no_selection(frame, area, "scenario");
    };
    let trace = r.trace.as_ref();
    // A generic target is provisioned by its spec: the scenario's mint fields did not set it up,
    // and the escrow snapshot fields are placeholders.
    let generic = trace.is_some_and(|t| t.observation_model == ObservationModel::Generic);
    let m = &r.scenario.mint;
    let mut lines = vec![kv(
        "scenario",
        format!("{} ({})", r.scenario.name, r.scenario_id),
    )];
    lines.push(plain(""));
    lines.push(plain("configured (by the scenario):"));
    if generic {
        lines.push(plain(
            "  unavailable: a generic target is provisioned by its spec, which is not in this run",
        ));
    } else {
        lines.push(kv("mint decimals", m.decimals.to_string()));
        lines.push(kv(
            "initial depositor balance",
            r.scenario.initial_balance.to_string(),
        ));
        lines.push(plain("extensions:"));
        if let Some(f) = m.transfer_fee {
            lines.push(plain(format!(
                "  TransferFeeConfig: {} bp, maximum fee {}",
                f.basis_points, f.maximum_fee
            )));
            lines.push(plain(
                "    fee = min(ceil(amount * bp / 10000), maximum fee)",
            ));
        }
        for ext in &r.scenario.extensions {
            let desc = match ext {
                MintExtension::DefaultAccountState { frozen } => {
                    format!("DefaultAccountState: frozen={frozen}")
                }
                MintExtension::Pausable => "Pausable (pause authority: harness payer)".into(),
                MintExtension::PermanentDelegate => {
                    "PermanentDelegate (delegate: harness issuer)".into()
                }
                MintExtension::TransferHook => "TransferHook (program: demo-hook)".into(),
            };
            lines.push(plain(format!("  {desc}")));
        }
        if m.transfer_fee.is_none() && r.scenario.extensions.is_empty() {
            lines.push(plain("  (none)"));
        }
    }
    lines.push(plain(""));
    lines.extend(extension_matrix(r, generic));
    lines.push(plain(""));
    lines.push(plain("policy scope:"));
    let environment = trace.and_then(|t| t.environment.as_ref());
    let profile = match environment.map(|e| &e.profile) {
        Some(Evidence::Observed { value }) => {
            format!("PROFILE-1 {} {}", value.id, value.version)
        }
        Some(Evidence::Absent) | None => "no PROFILE-1 declaration recorded".into(),
        Some(other) => format!("PROFILE-1 declaration {}", saved::state(other)),
    };
    lines.push(plain(format!("  {profile}; no policy is assessed here")));
    lines.push(plain(""));
    lines.extend(identity_lines(r));
    if !generic {
        lines.push(plain(""));
        lines.push(plain("authorities (harness-defined):"));
        lines.push(plain("  mint authority / transfer-fee config authority / withdraw-withheld authority: harness payer"));
        lines.push(plain(
            "  freeze authority: harness payer (used by FreezeDepositor / ThawDepositor)",
        ));
        lines.push(plain(
            "  vault owner: escrow PDA (seeds [\"escrow\", escrow_state])",
        ));
    }
    if let Some(t) = trace {
        lines.push(plain(""));
        lines.push(plain("accounts (observed):"));
        for a in &t.accounts {
            lines.push(plain(format!("  {:<22} {}", a.label, a.address)));
        }
        if let Some(raw) = t.raw_initial.as_ref().filter(|_| generic) {
            for account in &raw.accounts {
                lines.push(plain(format!(
                    "  {} owner {} lamports {}",
                    account.address, account.owner, account.lamports
                )));
            }
        }
    }
    frame.render_widget(para(lines, "Token configuration", app.scroll), area);
}

/// One row per extension: whether the scenario configured it and what the trace observed.
fn extension_matrix(run: &RunRecord, generic: bool) -> Vec<Line<'static>> {
    let snapshots: Vec<&Snapshot> = run
        .trace
        .as_ref()
        .filter(|_| !generic)
        .map(|t| {
            std::iter::once(&t.initial)
                .chain(t.steps.iter().flat_map(|s| [&s.before, &s.after]))
                .collect()
        })
        .unwrap_or_default();
    let unobserved = if generic {
        "not derived from generic observations"
    } else if snapshots.is_empty() {
        "unavailable, no trace"
    } else {
        "not observed"
    };
    let configured = |wanted: &str| {
        if generic {
            "unavailable"
        } else if run.scenario.extensions.iter().any(|e| e.name() == wanted) {
            "yes"
        } else {
            "no"
        }
    };
    let fee = if generic {
        "unavailable"
    } else if run.scenario.mint.transfer_fee.is_some() {
        "yes"
    } else {
        "no"
    };
    let last = snapshots.last();
    let observed = |text: Option<String>| text.unwrap_or_else(|| unobserved.to_string());
    let rows = [
        (
            "TransferFeeConfig",
            fee,
            observed(
                last.and_then(|s| s.vault_withheld)
                    .map(|withheld| format!("vault withheld {withheld}")),
            ),
        ),
        (
            "Pausable",
            configured("pausable"),
            observed(
                last.and_then(|s| s.mint_paused)
                    .map(|paused| format!("mint paused {paused}")),
            ),
        ),
        (
            "TransferHook",
            configured("transfer_hook"),
            observed(
                last.and_then(|s| s.hook_invocations)
                    .map(|count| format!("{count} hook invocations")),
            ),
        ),
        (
            "DefaultAccountState",
            configured("default_account_state"),
            if snapshots.is_empty() {
                unobserved.to_string()
            } else {
                "mint setting not observable".into()
            },
        ),
        (
            "PermanentDelegate",
            configured("permanent_delegate"),
            if snapshots.is_empty() {
                unobserved.to_string()
            } else {
                "mint setting not observable".into()
            },
        ),
        (
            "CPI Guard (account)",
            "by action",
            observed(last.map(|s| format!("source guard {}", s.source_cpi_guard))),
        ),
    ];
    let mut lines = vec![plain(
        "extension matrix (configured | observed at the last step):",
    )];
    lines.extend(rows.into_iter().map(|(name, configured, observed)| {
        plain(format!("  {name:<20} {configured:<12}| {observed}"))
    }));
    lines.push(plain("  Confidential transfers   unsupported, not tested"));
    lines
}

/// What ran: the runtime and program binaries the trace recorded.
fn identity_lines(run: &RunRecord) -> Vec<Line<'static>> {
    let trace = run.trace.as_ref();
    let runtime = match trace
        .and_then(|t| t.environment.as_ref())
        .map(|e| &e.runtime)
    {
        Some(Evidence::Observed { value }) => format!("{} {}", value.name, value.version),
        Some(other) => saved::state(other),
        None => "unknown, no environment record".into(),
    };
    let mut lines = vec![
        plain("runtime and binaries:"),
        plain(format!("  runtime: {runtime}")),
    ];
    match trace.and_then(|t| t.provenance.as_ref()) {
        None => lines.push(plain("  program ELF digests: unknown, no provenance")),
        Some(provenance) => {
            lines.push(plain(format!(
                "  build lock sha256: {}",
                provenance.runtime_dependency_lock_sha256
            )));
            for (program, digest) in &provenance.program_elf_sha256 {
                lines.push(plain(format!("  program {program}")));
                lines.push(plain(format!("    ELF sha256 {digest}")));
            }
        }
    }
    lines
}

fn invariants(frame: &mut Frame, app: &App, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(area);
    let cat = app.invariant_catalog();
    let violated = |id: &str| {
        app.selected_run()
            .is_some_and(|r| r.findings.iter().any(|f| f.invariant_id == id))
    };
    let items: Vec<ListItem> = cat
        .iter()
        .map(|d| {
            let mark = if violated(d.id) { " [violated]" } else { "" };
            ListItem::new(safe(&format!("{} {}{mark}", d.id, d.name)))
        })
        .collect();
    let title = format!(
        "Invariants ({} {})",
        cat.len(),
        if app.opts.extended {
            "extended"
        } else {
            "core; x=13"
        }
    );
    let (list, mut st) = selectable(items, app.invariant_sel, title);
    frame.render_stateful_widget(list, left, &mut st);
    let Some(d) = cat
        .get(app.invariant_sel.min(cat.len().saturating_sub(1)))
        .copied()
    else {
        frame.render_widget(
            para(
                vec![plain("No invariants configured.")],
                "Definition and observed behavior",
                app.scroll,
            ),
            right,
        );
        return;
    };
    let mut lines = vec![
        kv("id", d.id),
        kv("level", format!("{:?}", d.level)),
        kv("name", d.name),
        kv("definition", d.description),
        kv("expected", d.expected),
        plain("preconditions:"),
    ];
    lines.extend(d.preconditions.iter().map(|p| plain(format!("  - {p}"))));
    lines.push(plain("legitimate exceptions:"));
    lines.extend(d.exceptions.iter().map(|p| plain(format!("  - {p}"))));
    lines.push(plain(""));
    match app.selected_index() {
        Some(index) => lines.extend(invariant_evidence(app, index, d.id)),
        None => lines.push(plain(
            "Select a scenario on the Scenarios screen to see verdicts.",
        )),
    }
    frame.render_widget(
        para(lines, "Definition and observed behavior", app.scroll),
        right,
    );
}

/// What a live run recorded for one invariant, then its per-step verdicts when the registry that
/// ran the campaign can be applied again. Nothing is judged with a different registry.
fn invariant_evidence(app: &App, index: usize, id: &str) -> Vec<Line<'static>> {
    let run = &app.runs[index];
    let mut lines = vec![
        kv("verdicts for scenario", run.scenario.name.clone()),
        kv("scope", "this run's trace, by step position"),
    ];
    let recorded: Vec<_> = run
        .findings
        .iter()
        .filter(|f| f.invariant_id == id)
        .collect();
    if recorded.is_empty() {
        lines.push(plain(
            "recorded violations: none (this alone is not a pass)",
        ));
    }
    for finding in recorded {
        lines.push(plain(format!(
            "recorded violation {}: {}",
            finding.id, finding.observed
        )));
    }
    let catalog = app.invariant_catalog();
    let custom: Vec<&str> = run
        .findings
        .iter()
        .map(|f| f.invariant_id.as_str())
        .filter(|recorded| !catalog.iter().any(|d| d.id == *recorded))
        .collect();
    if !custom.is_empty() {
        lines.push(plain(format!(
            "recorded by checks outside this catalog: {}",
            custom.join(", ")
        )));
    }
    let Some(trace) = &run.trace else {
        lines.push(plain("not evaluated: the run has no trace"));
        return lines;
    };
    match &trace.required_property_evidence {
        None => lines.push(plain("required-property record: none")),
        Some(ledger) => match ledger.properties.iter().position(|p| p.property_id == id) {
            None => lines.push(plain("required-property record: not declared")),
            Some(_) => {
                let positions = execution_of(app, index).and_then(|execution| {
                    let declared = execution.required_properties.value()?;
                    let property = declared
                        .properties
                        .iter()
                        .position(|p| p.property_id == id)?;
                    Some(
                        execution
                            .required_positions
                            .value()?
                            .iter()
                            .filter(|p| p.property_index == property)
                            .map(|p| format!("step {} {}", p.step_index, saved::snake(&p.status)))
                            .collect::<Vec<_>>()
                            .join(", "),
                    )
                });
                lines.push(plain(format!(
                    "required-property record: {}",
                    positions.unwrap_or_else(|| "unavailable".into())
                )));
            }
        },
    }
    if trace.observation_model == ObservationModel::Generic {
        lines.push(plain(
            "not re-evaluated: a generic campaign carries its own checks; recorded results only",
        ));
    } else if app.runs_extended != app.opts.extended {
        lines.push(plain(
            "not re-evaluated: these runs used a different invariant set; recorded results only",
        ));
    } else {
        lines.push(plain("verdicts from the registry that ran this campaign:"));
        for e in app
            .invariant_registry()
            .evaluate(trace)
            .into_iter()
            .filter(|e| e.invariant_id == id)
        {
            let (txt, color) = match &e.verdict {
                Verdict::Held => ("held".to_string(), Color::Green),
                Verdict::NotApplicable => ("not applicable".to_string(), Color::Gray),
                Verdict::Violated { observed } => {
                    (format!("VIOLATED - observed: {observed}"), Color::Red)
                }
            };
            lines.push(Line::from(vec![
                Span::raw(format!("  step {}: ", e.step_index)),
                Span::styled(safe(&txt), Style::default().fg(color)),
            ]));
        }
    }
    lines
}

fn corpus(frame: &mut Frame, app: &App, area: Rect) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(area);
    let items: Vec<ListItem> = app
        .corpus_cases
        .iter()
        .map(|c| {
            let mark = match app.corpus_results.get(&c.id) {
                Some(r) if r.ok => "PASS",
                Some(_) => "FAIL",
                None => " -- ",
            };
            ListItem::new(safe(&format!("[{mark}] {} {}", c.id, c.scenario.target)))
        })
        .collect();
    let n = items.len();
    let (list, mut st) = selectable(
        items,
        app.corpus_sel,
        format!(
            "Regression corpus ({n}) - {}",
            app.opts.corpus_dir.display()
        ),
    );
    frame.render_stateful_widget(list, left, &mut st);
    let lines = match app.corpus_cases.get(app.corpus_sel) {
        Some(c) => {
            let mut l = vec![
                kv("case", c.id.clone()),
                kv("description", c.description.clone()),
                kv(
                    "scenario",
                    format!("{} ({})", c.scenario.name, c.scenario.id()),
                ),
                kv(
                    "expected",
                    format!("{:?} violated={:?}", c.expect.outcome, c.expect.violated),
                ),
            ];
            match app.corpus_results.get(&c.id) {
                Some(r) => l.push(kv(
                    "last replay",
                    format!(
                        "{} - actual {:?} violated={:?}",
                        if r.ok { "PASS" } else { "FAIL" },
                        r.actual.outcome,
                        r.actual.violated
                    ),
                )),
                None => l.push(plain("Press p or Enter to replay this case.")),
            }
            l.extend(case_metadata_lines(app, c));
            l
        }
        None => vec![plain("The corpus is empty.")],
    };
    frame.render_widget(para(lines, "Case", app.scroll), right);
}

/// Identity, compatibility and relocation notices of a trusted local case.
fn case_metadata_lines(app: &App, case: &CorpusCase) -> Vec<Line<'static>> {
    let meta = app.corpus_meta.get(&case.id);
    let mut lines = vec![
        plain(""),
        kv("schema version", case.schema_version.to_string()),
        kv("target", case.scenario.target.clone()),
        kv("seed", case.scenario.seed.to_string()),
        kv("actions", case.scenario.actions.len().to_string()),
        kv(
            "identity",
            "the case id matches its scenario content (checked on load)",
        ),
    ];
    if let Some(meta) = meta {
        lines.push(kv("file", meta.path.display().to_string()));
        lines.push(kv(
            "file sha256",
            meta.sha256
                .clone()
                .unwrap_or_else(|| "unknown, the file is not named after the case id".into()),
        ));
    }
    let compatibility = match meta {
        None => "unknown".into(),
        Some(meta) if !meta.has_adapter => format!(
            "not replayable here: no adapter for {}, and the TUI loads no target spec",
            case.scenario.target
        ),
        Some(_) if case.extended && !app.opts.extended => {
            "needs the 13-invariant set: press x before replaying".into()
        }
        Some(_) => "replayable here".into(),
    };
    lines.push(kv("compatibility", compatibility));
    if let Some(spec) = &case.target_spec {
        let found = if meta.and_then(|m| m.spec_present) == Some(true) {
            "found"
        } else {
            "not found from this working directory"
        };
        lines.push(kv(
            "target spec",
            format!("{spec} ({found}); `tokenscope corpus replay` uses it, this view does not"),
        ));
    }
    lines.push(plain(
        "relocation: a case holds no program binaries, and a relative spec path resolves from where the command runs.",
    ));
    lines.push(plain(
        "Cases stay in this directory. Treat cases from customer work as private.",
    ));
    lines
}

/// The five campaign report formats, with the label and file each export writes.
const FORMATS: [(&str, &str, &str); 5] = [
    ("json", "JSON report:", "report.json"),
    ("text", "text report:", "report.txt"),
    ("markdown", "MD report:", "report.md"),
    ("sarif", "SARIF:", "report.sarif"),
    ("junit", "JUnit:", "report.junit.xml"),
];

/// What a report does and does not establish, shown with every list of formats.
fn report_limitations() -> [Line<'static>; 3] {
    [
        plain(
            "limitations: a finding is an observation, not confirmed exploitability. Severity is advisory.",
        ),
        plain(
            "  A pass without an applicable check is not assurance. SARIF and JUnit are projections of",
        ),
        plain("  the campaign: keep campaign.json as the evidence."),
    ]
}

fn reports(frame: &mut Frame, app: &App, area: Rect) {
    let mut lines = vec![];
    match &app.campaign {
        Some(c) => lines.push(kv("campaign", c.id.clone())),
        None if app.cancelled => lines.push(plain(
            "Campaign was cancelled: results are incomplete and there is nothing to export.",
        )),
        None => lines.push(plain(
            "Campaign still running; reports are available when it finishes.",
        )),
    }
    let artifacts = app.artifacts.as_ref();
    lines.push(plain(match artifacts {
        Some(a) => format!("exported artifacts: {}", a.dir.display()),
        None if app.campaign.is_some() => format!(
            "Press e to export to {}. An existing export is never overwritten.",
            app.opts.out_dir.display()
        ),
        None => "formats, all unavailable until a campaign finishes:".into(),
    }));
    for (format, label, file) in FORMATS {
        let where_to = artifacts.map_or_else(
            || {
                if app.campaign.is_some() {
                    format!("{file}, not exported yet")
                } else {
                    "unavailable".into()
                }
            },
            |a| a.dir.join(file).display().to_string(),
        );
        lines.push(plain(format!("  {format:<9}{label:<13} {where_to}")));
    }
    if let Some(a) = artifacts {
        lines.push(plain(format!("  campaign:    {}", a.campaign.display())));
        lines.push(plain(format!(
            "  also: {} finding file(s), {} scenario file(s)",
            a.findings.len(),
            a.scenarios.len()
        )));
    }
    lines.push(plain(provenance_line(app.runs.iter().map(|run| {
        run.trace
            .as_ref()
            .and_then(|trace| trace.provenance.as_ref())
    }))));
    lines.push(plain(
        "redaction: none. Exports hold full private detail (addresses, logs, reproduction).",
    ));
    lines.push(plain(
        "  A redacted campaign report is a separate Framework format that is not produced here.",
    ));
    lines.extend(report_limitations());
    if let Some(c) = &app.campaign {
        lines.push(plain(format!(
            "print one: tokenscope report {} --format <format> --out {}",
            c.id,
            app.opts.out_dir.display()
        )));
    }
    if let Some(f) = app.selected_finding() {
        lines.push(plain(""));
        lines.push(kv("selected finding", f.id.clone()));
        lines.push(kv("reproduce", f.reproduction.command.clone()));
        lines.push(kv("minimize", "tokenscope minimize <findings/<id>.json>"));
    }
    frame.render_widget(para(lines, "Reports and reproduction", app.scroll), area);
}

/// Help sections that describe how this view behaves today: mode, trust boundary, runtime,
/// cancellation, limits and schema handling. Each line states current behavior only.
fn operating_notes() -> Vec<Line<'static>> {
    vec![
        plain(""),
        plain("Mode and trust boundary"),
        plain(
            "  Live mode starts a campaign on a worker thread and shows its results as they arrive.",
        ),
        plain(
            "  `tokenscope tui --snapshot <screen>` runs the same campaign headlessly and prints one screen.",
        ),
        plain(
            "  This view makes no network requests and opens no listener. Runs use the program dir.",
        ),
        plain(
            "  Side effects happen only on a key: r, t, x run a campaign; p or Enter replays a case; e writes artifacts.",
        ),
        plain(
            "  The corpus is read, never written. A saved campaign opens read-only with `tokenscope tui --import`.",
        ),
        plain("  `--compare <second>` with `--import` compares two saved campaigns, read-only."),
        plain(
            "  `--spec <spec.json>` previews a generic spec. It executes nothing; running it here is disabled.",
        ),
        plain("  Live runs record no declaration evidence. Use `tokenscope run --declaration`."),
        plain(""),
        plain("Runtime and features"),
        plain(format!(
            "  tokenscope-tui {} on the pinned Mollusk SVM; see docs/toolchain.md and Cargo.lock for versions",
            env!("CARGO_PKG_VERSION")
        )),
        plain(format!(
            "  fault injection (test-only): {}",
            if cfg!(feature = "fault-injection") {
                "compiled in"
            } else {
                "off"
            }
        )),
        plain(""),
        plain("Cancellation"),
        plain(
            "  c cancels the running campaign. q or Ctrl-C quits; SIGTERM and SIGHUP also exit and restore the terminal.",
        ),
        plain(
            "  r, t and x start a new run and stop the old one. A worker stops before its next scenario.",
        ),
        plain(
            "  A scenario in progress is not interrupted. Export is refused until the campaign finishes, and after a cancel.",
        ),
        plain(""),
        plain("Resource limits"),
        plain(
            "  Generated scenarios: at most 10,000, checked when `tokenscope tui` starts. One target at a time.",
        ),
        plain(
            "  The activity log keeps the last 200 lines. Compute per instruction follows Mollusk's budget.",
        ),
        plain("  The TUI sets no wall-clock, memory or output limit on a run."),
        plain("  Saved files: at most 32 MiB. Preview: 16 MiB per program and 64 MiB in total."),
        plain(""),
        plain("Schema compatibility"),
        plain(format!(
            "  Exported artifacts carry schema_version {SCHEMA_VERSION}; readers reject any other version."
        )),
        plain("  Missing optional fields in older schema-v1 files stay unknown. See FORMAT.md."),
    ]
}

fn analysis(frame: &mut Frame, app: &App, area: Rect) {
    let lines = crate::analysis::lines(app).into_iter().map(plain).collect();
    frame.render_widget(
        para(lines, "Analysis (read-only; PgUp/PgDn scroll)", app.scroll),
        area,
    );
}

fn help(frame: &mut Frame, app: &App, area: Rect) {
    let o = &app.opts;
    let inv_ids: Vec<_> = app.invariant_catalog().into_iter().map(|d| d.id).collect();
    let program_dir = o.program_dir.as_ref().map_or_else(
        || "default (TOKENSCOPE_PROGRAM_DIR, else target/sbf-programs)".to_string(),
        |d| d.display().to_string(),
    );
    let mut lines = vec![
        plain("Settings"),
        kv("  target", o.target.clone()),
        kv(
            "  seed / generated count",
            format!("{} / {}", o.seed, o.count),
        ),
        kv("  built-in suite", format!("{:?}", o.suite)),
        kv(
            "  invariants",
            format!(
                "{} ({})",
                if o.extended { "extended" } else { "core" },
                inv_ids.len()
            ),
        ),
        kv("  output dir", o.out_dir.display().to_string()),
        kv("  corpus dir", o.corpus_dir.display().to_string()),
        kv("  program dir", program_dir),
        plain(""),
        plain("Capabilities (verified by executable tests)"),
        plain(
            "  Real execution of the system program, the bundled Token-2022 ELF and the demo escrow in the Mollusk SVM",
        ),
        plain(
            "  Token-2022: TransferFeeConfig, Pausable, PermanentDelegate, DefaultAccountState, CPI Guard, TransferHook",
        ),
        plain(format!(
            "  Active invariants ({}): {}",
            inv_ids.len(),
            inv_ids.join(", ")
        )),
        plain(""),
        plain("Limitations"),
        plain(
            "  Only the demo escrow target (plus demo-hook and demo-forwarder fixtures); confidential transfers are out of scope",
        ),
        plain(
            "  Only the depositor-signature, account-identity and initialization checks are modeled; a violation is not proof of exploitability",
        ),
        plain(
            "  The Token-2022 ELF is a mainnet snapshot bundled by mollusk-svm-programs-token-2022",
        ),
        plain(""),
        plain("Shortcuts"),
        plain(
            "  1-9 / Tab / Shift-Tab  switch screen        j k / arrows / Home End  move selection",
        ),
        plain(
            "  PgUp PgDn  scroll details (page lists)       /  filter scenarios (Enter keeps, Esc clears)",
        ),
        plain(
            "  r  re-run   t  toggle vulnerable/corrected   x  toggle 6/13 invariants   e  export   p/Enter  replay case   c  cancel",
        ),
        plain("  ?  help     q or Ctrl-C  quit"),
    ];
    lines.extend(operating_notes());
    frame.render_widget(para(lines, "Configuration and help", app.scroll), area);
}

/// Screens for a saved campaign. They render the Framework VIEW-1 projection of the file, never
/// a re-evaluation of it: a field the file does not establish stays visible as `unknown`,
/// `missing`, `redacted` or `unavailable`, amounts are exact base-10 integers, and no execution
/// is performed or implied.
mod saved {
    use std::{collections::BTreeMap, fmt::Debug};

    use super::*;

    pub(super) fn draw(frame: &mut Frame, app: &App, area: Rect) {
        match app.screen {
            Screen::Dashboard => dashboard(frame, app, area),
            Screen::Scenarios => scenarios(frame, app, area),
            Screen::Execution => execution(frame, app, area),
            Screen::Findings => findings(frame, app, area),
            // The saved scenario configuration is data in the file, shown as the live screen does.
            Screen::TokenConfig => super::token_config(frame, app, area),
            Screen::Invariants => properties(frame, app, area),
            Screen::Corpus => frame.render_widget(
                para(
                    vec![plain(
                        "Corpus replay executes scenarios, so it is not available for saved evidence.",
                    )],
                    "Corpus",
                    app.scroll,
                ),
                area,
            ),
            Screen::Reports => reports(frame, app, area),
            Screen::Help => help(frame, app, area),
            Screen::Analysis => frame.render_widget(
                para(
                    vec![plain(
                        "The analysis screen reads this machine's output directory, which a saved view does not use. Use `tokenscope capabilities` or `view --kind analysis` on a saved document.",
                    )],
                    "Analysis",
                    app.scroll,
                ),
                area,
            ),
        }
    }

    /// Availability of a field, showing a value only when the file records one.
    pub(super) fn shown<T>(evidence: &Evidence<T>, show: impl FnOnce(&T) -> String) -> String {
        match evidence {
            Evidence::Observed { value } => show(value),
            Evidence::Absent => "absent".into(),
            Evidence::Missing => "missing".into(),
            Evidence::Unknown => "unknown".into(),
            Evidence::Redacted => "redacted".into(),
            Evidence::Unavailable => "unavailable".into(),
        }
    }

    /// The state name of a field that is not observed, for use where a value is not shown.
    pub(super) fn state<T>(evidence: &Evidence<T>) -> String {
        shown(evidence, |_| "recorded".into())
    }

    fn text(evidence: &Evidence<String>) -> String {
        shown(evidence, Clone::clone)
    }

    /// An exact quantity: its digits, then the unit and any decimal scale the file names.
    pub(super) fn quantity(value: &Quantity) -> String {
        let mut out = value.decimal().to_string();
        if let Some(unit) = value.unit() {
            out.push(' ');
            out.push_str(unit);
        }
        if let Some(scale) = value.scale().filter(|scale| *scale > 0) {
            out.push_str(&format!(" (scale {scale})"));
        }
        out
    }

    fn amount(evidence: &Evidence<Quantity>) -> String {
        shown(evidence, quantity)
    }

    pub(super) fn flag(evidence: &Evidence<bool>) -> String {
        shown(evidence, |value| value.to_string())
    }

    /// `RedactedReport` as `redacted_report`: a plain name for a projection enum.
    pub(super) fn snake(value: &impl Debug) -> String {
        let debug = format!("{value:?}");
        let mut out = String::new();
        for (i, ch) in debug.chars().enumerate() {
            if ch.is_ascii_uppercase() && i > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        }
        out
    }

    pub(super) fn status_color(status: ViewStatus) -> Color {
        match status {
            ViewStatus::Held | ViewStatus::Succeeded => Color::Green,
            ViewStatus::Failed => Color::Red,
            ViewStatus::Rejected => Color::Yellow,
            ViewStatus::Unsupported | ViewStatus::Untested | ViewStatus::Unavailable => Color::Gray,
        }
    }

    fn display_value(value: &DisplayValue) -> String {
        match value {
            DisplayValue::Integer(q) => quantity(q),
            DisplayValue::Text(text) => text.clone(),
            DisplayValue::Boolean(flag) => flag.to_string(),
            DisplayValue::Null => "null".into(),
            DisplayValue::Array(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(display_value)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            DisplayValue::Object(map) => format!(
                "{{{}}}",
                map.iter()
                    .map(|(k, v)| format!("{k}: {}", display_value(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            DisplayValue::Absent => "absent".into(),
            DisplayValue::Unknown => "unknown".into(),
            DisplayValue::Unavailable => "unavailable".into(),
        }
    }

    fn map_line(label: &str, map: &Evidence<BTreeMap<String, DisplayValue>>) -> Line<'static> {
        plain(format!(
            "    {label}: {}",
            shown(map, |map| map
                .iter()
                .map(|(key, value)| format!("{key}={}", display_value(value)))
                .collect::<Vec<_>>()
                .join(" "))
        ))
    }

    fn raw_lines(label: &str, raw: &Evidence<RawSnapshotView>) -> Vec<Line<'static>> {
        match raw {
            Evidence::Observed { value } => {
                let mut lines = vec![plain(format!(
                    "    {label}: total {} lamports",
                    value.total_lamports.decimal()
                ))];
                lines.extend(value.accounts.iter().map(|account| {
                    plain(format!(
                        "      {} owner {} lamports {} data {} bytes",
                        account.address,
                        account.owner,
                        account.lamports.decimal(),
                        account.data_len.decimal()
                    ))
                }));
                lines
            }
            other => vec![plain(format!("    {label}: {}", state(other)))],
        }
    }

    fn dashboard(frame: &mut Frame, app: &App, area: Rect) {
        let Some(view) = app.saved_view() else {
            return;
        };
        let [top, bottom] =
            Layout::vertical([Constraint::Length(4), Constraint::Min(3)]).areas(area);
        let provenance = provenance_line(
            (0..app.runs.len())
                .map(|index| app.saved_run(index).and_then(|run| run.provenance.value())),
        );
        let banner = vec![
            plain(format!(
                "Scope: saved {} (schema {}), {} runs shown from the file. Nothing was run.",
                snake(&view.source.kind),
                shown(&view.source.schema_version, |v| v.to_string()),
                app.runs.len()
            )),
            plain(provenance),
        ];
        frame.render_widget(para(banner, "Saved evidence (read-only)", 0), top);
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                .areas(bottom);
        let mut lines = vec![
            kv("source", snake(&view.source.kind)),
            kv("campaign", text(&view.source.id)),
            kv("sha256", view.source.sha256.clone()),
            kv("target", text(&view.target)),
            kv("seed", amount(&view.seed)),
            plain("totals recorded in the file:"),
        ];
        match &view.totals {
            Evidence::Observed { value } => lines.extend(
                value
                    .iter()
                    .map(|(label, count)| plain(format!("  {label}: {}", count.decimal()))),
            ),
            other => lines.push(plain(format!("  {}", state(other)))),
        }
        lines.extend(status_lines(app));
        lines.push(kv(
            "findings",
            shown(&view.findings, |findings| findings.len().to_string()),
        ));
        frame.render_widget(para(lines, "Campaign", app.scroll), left);
        let notes = [
            "Scope: what this file records, nothing more.",
            "held: an applicable check held. Not property verification.",
            "untested: the file records no applicable check.",
            "unavailable / unknown: the file does not establish it.",
            "missing: a record the file should hold is absent.",
            "redacted: detail was withheld on purpose.",
            "",
        ];
        let reading: Vec<Line> = notes
            .into_iter()
            .map(plain)
            .chain(app.activity.iter().map(|l| plain(l.clone())))
            .collect();
        frame.render_widget(para(reading, "Reading this view", 0), right);
    }

    fn scenarios(frame: &mut Frame, app: &App, area: Rect) {
        let visible = app.visible_runs();
        let items: Vec<ListItem> = visible
            .iter()
            .map(|&i| {
                let r = &app.runs[i];
                let (label, color, verdicts) = match app.saved_run(i) {
                    Some(run) => (
                        run.status.label(),
                        status_color(run.status),
                        flag(&run.has_applicable_verdicts),
                    ),
                    None => ("unavailable", Color::Gray, "unknown".into()),
                };
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{label:<12}"), Style::default().fg(color)),
                    Span::raw(safe(&format!(
                        " {:<30} {} {} verdicts {verdicts}",
                        r.scenario.name,
                        r.scenario_id,
                        outcome(r.outcome).0
                    ))),
                ]))
            })
            .collect();
        let title = format!(
            "Scenarios ({}/{}) filter: {}{}",
            visible.len(),
            app.runs.len(),
            if app.filter.is_empty() {
                "(none; press /)"
            } else {
                &app.filter
            },
            if app.filtering { "_" } else { "" }
        );
        let (list, mut list_state) = selectable(items, app.selected, title);
        // Beside the list when wide, under it when tall, and left out when there is no room.
        let (list_area, detail_area) = if area.width >= FULL_TAB_WIDTH {
            let [left, right] =
                Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)])
                    .areas(area);
            (left, Some(right))
        } else if area.height >= 24 {
            let [top, bottom] =
                Layout::vertical([Constraint::Min(5), Constraint::Length(18)]).areas(area);
            (top, Some(bottom))
        } else {
            (area, None)
        };
        frame.render_stateful_widget(list, list_area, &mut list_state);
        if let Some(detail) = detail_area {
            let lines = app.selected_index().map_or_else(
                || vec![plain("No scenario matches the filter.")],
                |index| inspection_lines(app, index),
            );
            frame.render_widget(para(lines, "Inspection (read-only)", 0), detail);
        }
    }

    /// What identifies a saved scenario, how complete its evidence is and what moving the file
    /// elsewhere would not carry with it.
    fn inspection_lines(app: &App, index: usize) -> Vec<Line<'static>> {
        let run = &app.runs[index];
        let view = app.saved_run(index);
        let trace = run.trace.as_ref();
        let provenance = trace.and_then(|t| t.provenance.as_ref());
        let actions = run.scenario.actions.len();
        let mut lines = vec![
            kv("target", run.scenario.target.clone()),
            kv("seed", run.scenario.seed.to_string()),
            kv("actions", actions.to_string()),
            kv(
                "identity",
                if run.scenario.id() == run.scenario_id {
                    format!("{} matches the scenario content", run.scenario_id)
                } else {
                    format!("{} DOES NOT match the scenario content", run.scenario_id)
                },
            ),
        ];
        lines.push(kv(
            "scenario config sha256",
            provenance.map_or_else(|| "unknown".into(), |p| short(&p.scenario_config_sha256)),
        ));
        lines.push(kv(
            "build lock",
            provenance.map_or_else(
                || "unknown".into(),
                |p| {
                    format!(
                        "{} (not compared with this build)",
                        short(&p.runtime_dependency_lock_sha256)
                    )
                },
            ),
        ));
        lines.push(plain("evidence completeness:"));
        match trace {
            None => lines.push(plain("  trace: missing, so no step evidence")),
            Some(trace) => {
                lines.push(plain(format!(
                    "  steps recorded: {} of {actions} actions",
                    trace.steps.len()
                )));
                if trace.observation_model == ObservationModel::Generic {
                    let observed = trace
                        .steps
                        .iter()
                        .filter(|step| step.observation.is_some())
                        .count();
                    lines.push(plain(format!(
                        "  generic observations: {observed} of {} steps",
                        trace.steps.len()
                    )));
                }
            }
        }
        lines.push(plain(format!(
            "  verdicts applied: {}",
            view.map_or_else(|| "unknown".into(), |v| flag(&v.has_applicable_verdicts))
        )));
        let required = view.and_then(|v| v.execution.value()).map(|execution| {
            match &execution.required_properties {
                Evidence::Observed { value } if value.complete => "complete".into(),
                Evidence::Observed { .. } => "incomplete".into(),
                other => state(other),
            }
        });
        lines.push(plain(format!(
            "  required properties: {}",
            required.unwrap_or_else(|| "unavailable".to_string())
        )));
        if let Some(Evidence::Observed { value }) = view
            .and_then(|v| v.execution.value())
            .map(|execution| &execution.required_properties)
        {
            let binding = declaration_binding(value.identity, value.declaration_sha256.as_deref());
            lines.push(plain(format!("  declaration binding: {binding}")));
        }
        lines.push(plain("relocation: the file holds no program binaries."));
        lines.push(plain(
            "  Replay elsewhere needs the same programs, and a generic target's spec file.",
        ));
        lines
    }

    /// The first 16 characters of a digest, enough to compare by eye.
    fn short(digest: &str) -> String {
        digest.chars().take(16).collect()
    }

    fn step_lines(step: &StepView, lines: &mut Vec<Line<'static>>) {
        lines.push(plain(""));
        lines.push(Line::from(vec![
            Span::raw(format!("  step {} ", step.position)),
            Span::styled(
                step.status.label(),
                Style::default().fg(status_color(step.status)),
            ),
            Span::raw(safe(&format!(
                "  {}  compute units {}",
                text(&step.action),
                amount(&step.compute_units)
            ))),
        ]));
        if let Evidence::Observed { value } = &step.error {
            lines.push(plain(format!("    error: {value}")));
        }
        if let Evidence::Observed { value } = &step.action_amount {
            lines.push(plain(format!("    action amount: {}", quantity(value))));
        }
        match &step.observation {
            Evidence::Observed { value } => {
                for flow in &value.value_flows {
                    lines.push(plain(format!(
                        "    flow {} {} {}: {} -> {} (delta {})",
                        flow.account,
                        flow.asset,
                        flow.kind,
                        quantity(&flow.before),
                        quantity(&flow.after),
                        quantity(&flow.delta)
                    )));
                }
                for delta in &value.state_deltas {
                    lines.push(plain(format!(
                        "    state {} {}: {} -> {}",
                        delta.contract,
                        delta.var_name,
                        display_value(&delta.before),
                        display_value(&delta.after)
                    )));
                }
                observation_extras(value, lines);
            }
            other => lines.push(plain(format!("    observation: {}", state(other)))),
        }
        // The escrow snapshot only exists under the escrow model; absent is not shown for others.
        if !matches!(step.escrow_before, Evidence::Absent) {
            lines.push(map_line("before", &step.escrow_before));
            lines.push(map_line("after ", &step.escrow_after));
        }
        if !matches!(step.raw_before, Evidence::Absent) {
            lines.extend(raw_lines("raw before", &step.raw_before));
            lines.extend(raw_lines("raw after ", &step.raw_after));
        }
        match &step.logs {
            Evidence::Observed { value } => {
                lines.extend(value.iter().map(|l| plain(format!("    log: {l}"))));
            }
            other => lines.push(plain(format!("    logs: {}", state(other)))),
        }
    }

    /// Privilege changes, violations and the invocation tree, only as the trace observed them.
    fn observation_extras(value: &ObservationView, lines: &mut Vec<Line<'static>>) {
        lines.push(plain(format!(
            "    instructions: {}",
            quantity(&value.instruction_count)
        )));
        for change in &value.privilege_changes {
            lines.push(plain(format!(
                "    privilege {} {} by {} ({}) on {}: {}",
                change.subject,
                change.action,
                change.actor,
                change.actor_role,
                change.target,
                change.detail
            )));
        }
        for violation in &value.privilege_violations {
            lines.push(plain(format!("    privilege violation: {violation}")));
        }
        if value.invocations.is_empty() {
            lines.push(plain("    invocations: none observed"));
        } else {
            lines.push(plain("    invocations (observed):"));
            lines.extend(value.invocations.iter().map(|call| {
                let indent = "  ".repeat(call.depth.clamp(1, 16) as usize);
                plain(format!(
                    "    {indent}{} {} {}",
                    call.program_label,
                    call.program_id,
                    if call.succeeded { "ok" } else { "failed" }
                ))
            }));
        }
    }

    /// Raw account snapshots of each step, for traces drawn with their escrow state.
    pub(super) fn raw_account_lines(execution: &ExecutionView, lines: &mut Vec<Line<'static>>) {
        let recorded = execution
            .steps
            .iter()
            .filter(|step| step.raw_before.value().is_some());
        for step in recorded {
            lines.push(plain(""));
            lines.push(plain(format!("  step {} raw accounts", step.position)));
            lines.extend(raw_lines("raw before", &step.raw_before));
            lines.extend(raw_lines("raw after ", &step.raw_after));
        }
    }

    pub(super) fn execution_lines(execution: &ExecutionView, lines: &mut Vec<Line<'static>>) {
        lines.push(kv("model", shown(&execution.model, snake)));
        lines.push(kv("trace target", text(&execution.target)));
        lines.push(kv(
            "verdicts applied",
            flag(&execution.has_applicable_verdicts),
        ));
        if let Evidence::Observed { value } = &execution.accounts {
            lines.push(plain("accounts:"));
            lines.extend(
                value
                    .iter()
                    .map(|a| plain(format!("  {:<22} {}", a.label, a.address))),
            );
        }
        if !matches!(execution.escrow_initial, Evidence::Absent) {
            lines.push(map_line("initial", &execution.escrow_initial));
        }
        if !matches!(execution.raw_initial, Evidence::Absent) {
            lines.extend(raw_lines("raw initial", &execution.raw_initial));
        }
        for step in &execution.steps {
            step_lines(step, lines);
        }
    }

    fn execution(frame: &mut Frame, app: &App, area: Rect) {
        let (Some(r), Some(run)) = (app.selected_run(), app.selected_saved_run()) else {
            return no_selection(frame, area, "scenario");
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled("scenario: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(safe(&format!(
                    "{} ({}) -> ",
                    r.scenario.name, r.scenario_id
                ))),
                Span::styled(
                    run.status.label(),
                    Style::default().fg(status_color(run.status)),
                ),
            ]),
            kv("recorded outcome", outcome(r.outcome).0),
            kv("verdicts applied", flag(&run.has_applicable_verdicts)),
            kv("compute units", amount(&run.compute_units)),
            kv("trace", state(&run.trace)),
            kv("instruction coverage", coverage_summary(r)),
        ];
        if let Evidence::Observed { value } = &run.setup_error {
            lines.push(kv("setup error", value.clone()));
        }
        match &run.execution {
            Evidence::Observed { value } => execution_lines(value, &mut lines),
            other => lines.push(kv("execution", state(other))),
        }
        coverage_lines(r, &mut lines);
        frame.render_widget(
            para(
                lines,
                "Execution inspector (PgUp/PgDn scroll, j/k scenario)",
                app.scroll,
            ),
            area,
        );
    }

    /// Most index ranges listed for one binary.
    const COVERAGE_RANGES: usize = 64;

    /// How a recorded binary stands against the run's own program fingerprints. This compares two
    /// recorded fields. It does not verify either against a program file.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Identity<'a> {
        Matches,
        OtherDigest(&'a str),
        ProgramNotFingerprinted,
        Unchecked,
    }

    fn identity_of<'a>(run: &'a RunRecord, binary: &ObservedBinaryLocations) -> Identity<'a> {
        let Some(provenance) = run.trace.as_ref().and_then(|t| t.provenance.as_ref()) else {
            return Identity::Unchecked;
        };
        match provenance.program_elf_sha256.get(&binary.program_id) {
            Some(digest) if *digest == binary.elf_sha256 => Identity::Matches,
            Some(digest) => Identity::OtherDigest(digest),
            None => Identity::ProgramNotFingerprinted,
        }
    }

    /// One line for the top of the inspector. A missing record is never shown as a count.
    fn coverage_summary(run: &RunRecord) -> String {
        let Some(trace) = &run.trace else {
            return "unavailable: the run has no trace".into();
        };
        let Some(coverage) = &trace.instruction_coverage else {
            return "not recorded (collection disabled or unavailable); this is not zero coverage"
                .into();
        };
        if let Err(error) = coverage.validate() {
            return format!("INVALID record, not shown: {error}");
        }
        let mismatched = coverage.binaries.iter().any(|binary| {
            matches!(
                identity_of(run, binary),
                Identity::OtherDigest(_) | Identity::ProgramNotFingerprinted
            )
        });
        format!(
            "{} observed location(s) in {} binary(ies){}{}",
            coverage.location_count(),
            coverage.binaries.len(),
            if coverage.truncated {
                ", TRUNCATED"
            } else {
                ""
            },
            if mismatched {
                ", IDENTITY MISMATCH"
            } else {
                ""
            },
        )
    }

    /// Ascending indices as exact ranges, bounded in number.
    fn index_ranges(indices: &[u64]) -> String {
        let mut ranges: Vec<(u64, u64)> = Vec::new();
        for &index in indices {
            match ranges.last_mut() {
                Some((_, end)) if end.checked_add(1) == Some(index) => *end = index,
                _ => ranges.push((index, index)),
            }
        }
        let mut shown: Vec<String> = ranges
            .iter()
            .take(COVERAGE_RANGES)
            .map(|&(start, end)| {
                if start == end {
                    start.to_string()
                } else {
                    format!("{start}-{end}")
                }
            })
            .collect();
        if ranges.len() > COVERAGE_RANGES {
            shown.push(format!(
                "... {} more range(s) not shown",
                ranges.len() - COVERAGE_RANGES
            ));
        }
        if shown.is_empty() {
            "none retained".into()
        } else {
            shown.join(", ")
        }
    }

    /// The saved instruction coverage record of one run. Reading a campaign does not validate
    /// it, so the Framework's check is applied here and a record that fails it shows nothing.
    fn coverage_lines(run: &RunRecord, lines: &mut Vec<Line<'static>>) {
        let Some(coverage) = run
            .trace
            .as_ref()
            .and_then(|trace| trace.instruction_coverage.as_ref())
            .filter(|coverage| coverage.validate().is_ok())
        else {
            return;
        };
        lines.push(plain(""));
        lines.push(plain(
            "observed instruction locations (the total is not recorded, so there is no percentage)",
        ));
        lines.push(plain(
            "  saved with this run's trace; not evidence of any property or of complete testing",
        ));
        lines.push(kv("  record version", coverage.schema_version.to_string()));
        lines.push(kv("  collecting runtime", text(&coverage.runtime)));
        lines.push(kv("  retention limit", coverage.location_limit.to_string()));
        lines.push(kv(
            "  truncated",
            if coverage.truncated {
                "yes: at least one further location was omitted"
            } else {
                "no"
            },
        ));
        for binary in &coverage.binaries {
            lines.push(kv("  program", binary.program_id.clone()));
            lines.push(kv("    elf sha256", binary.elf_sha256.clone()));
            let identity = match identity_of(run, binary) {
                Identity::Matches => "matches the run's recorded program fingerprint".to_string(),
                Identity::OtherDigest(digest) => {
                    format!("MISMATCH: the run recorded sha256 {digest} for this program")
                }
                Identity::ProgramNotFingerprinted => {
                    "MISMATCH: the run recorded no fingerprint for this program".to_string()
                }
                Identity::Unchecked => "not checked: the run records no provenance".to_string(),
            };
            lines.push(kv("    identity", identity));
            lines.push(kv(
                "    locations",
                format!(
                    "{}: {}",
                    binary.instruction_indices.len(),
                    index_ranges(&binary.instruction_indices)
                ),
            ));
        }
        let fingerprints = run
            .trace
            .as_ref()
            .and_then(|trace| trace.provenance.as_ref());
        for program in fingerprints
            .into_iter()
            .flat_map(|provenance| provenance.program_elf_sha256.keys())
            .filter(|program| {
                !coverage
                    .binaries
                    .iter()
                    .any(|binary| binary.program_id == **program)
            })
        {
            lines.push(kv(
                "  no retained location for",
                format!("{program} (not the same as not executed)"),
            ));
        }
    }

    fn finding_lines(finding: &FindingView) -> Vec<Line<'static>> {
        let mut lines = vec![
            kv("finding", text(&finding.id)),
            kv(
                "run position",
                shown(&finding.run_position, |p| p.to_string()),
            ),
            kv("scenario", text(&finding.scenario_id)),
            kv("target", text(&finding.target)),
            kv("seed", amount(&finding.seed)),
            kv("invariant", text(&finding.invariant_id)),
            kv("class", outcome(finding.class).0),
            kv("severity", format!("{:?} (advisory)", finding.severity)),
            kv("expected", text(&finding.expected)),
            kv("observed", text(&finding.observed)),
        ];
        match &finding.deltas {
            Evidence::Observed { value } => {
                lines.push(plain("deltas:"));
                lines.extend(value.iter().map(|d| {
                    plain(format!(
                        "  {} {}: {} -> {} (delta {})",
                        d.label,
                        d.account,
                        quantity(&d.before),
                        quantity(&d.after),
                        quantity(&d.delta)
                    ))
                }));
            }
            other => lines.push(kv("deltas", state(other))),
        }
        match &finding.logs {
            Evidence::Observed { value } => {
                lines.extend(value.iter().map(|l| plain(format!("  log: {l}"))));
            }
            other => lines.push(kv("logs", state(other))),
        }
        lines
    }

    fn findings(frame: &mut Frame, app: &App, area: Rect) {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(area);
        let list: &[FindingView] = match app.saved_view().map(|view| &view.findings) {
            Some(Evidence::Observed { value }) => value,
            _ => &[],
        };
        let items: Vec<ListItem> = list
            .iter()
            .map(|f| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{:<6?}", f.severity),
                        Style::default().fg(severity_color(f.severity)),
                    ),
                    Span::raw(safe(&format!(" {} {}", text(&f.invariant_id), text(&f.id)))),
                ]))
            })
            .collect();
        let (widget, mut list_state) =
            selectable(items, app.finding_sel, format!("Findings ({})", list.len()));
        frame.render_stateful_widget(widget, left, &mut list_state);
        let detail = list
            .get(app.finding_sel.min(list.len().saturating_sub(1)))
            .map_or_else(
                || vec![plain("No findings recorded.")],
                |finding| {
                    let mut lines = finding_context(app);
                    lines.extend(finding_lines(finding));
                    lines
                },
            );
        frame.render_widget(para(detail, "Evidence", app.scroll), right);
    }

    fn properties(frame: &mut Frame, app: &App, area: Rect) {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(area);
        let definitions = app.saved_required_definitions();
        let items: Vec<ListItem> = definitions
            .iter()
            .map(|d| {
                ListItem::new(safe(&format!(
                    "{} v{}",
                    d.property_id, d.definition_version
                )))
            })
            .collect();
        let (widget, mut list_state) = selectable(
            items,
            app.invariant_sel,
            format!("Required properties ({})", definitions.len()),
        );
        frame.render_stateful_widget(widget, left, &mut list_state);
        let title = "Evidence of properties";
        let Some(run) = app.selected_saved_run() else {
            let lines = vec![plain("Select a scenario on the Scenarios screen.")];
            return frame.render_widget(para(lines, title, app.scroll), right);
        };
        let execution = match &run.execution {
            Evidence::Observed { value } => Some(value),
            _ => None,
        };
        let mut lines = Vec::new();
        match execution.map(|e| &e.required_properties) {
            Some(Evidence::Observed { value }) => {
                lines.push(kv(
                    "declaration",
                    format!("{} {}", value.profile_id, value.profile_version),
                ));
                let digest = value.declaration_sha256.as_deref();
                lines.push(kv("binding", declaration_binding(value.identity, digest)));
                lines.push(plain("declaration sha256:"));
                lines.push(plain(format!("  {}", shown_digest(digest))));
                lines.push(kv("namespace", snake(&value.producer_namespace)));
                lines.push(kv("complete", value.complete.to_string()));
                lines.push(kv("satisfied", flag(&value.satisfied)));
                lines.push(kv(
                    "applicable positions",
                    quantity(&value.applicable_positions),
                ));
                let selected = app.invariant_sel.min(definitions.len().saturating_sub(1));
                if let Some(d) = definitions.get(selected) {
                    lines.push(plain(""));
                    lines.push(kv(
                        "property",
                        format!("{} v{}", d.property_id, d.definition_version),
                    ));
                    lines.push(kv("expected", text(&d.expected)));
                    lines.push(kv("inapplicable allowed", d.allow_inapplicable.to_string()));
                    lines.push(plain("preconditions:"));
                    lines.extend(d.preconditions.iter().map(|p| plain(format!("  - {p}"))));
                }
            }
            Some(other) => {
                lines.push(kv("required properties", state(other)));
                if matches!(
                    other,
                    Evidence::Unavailable | Evidence::Redacted | Evidence::Missing
                ) {
                    lines.push(kv("binding", state(other)));
                }
                lines.push(plain(
                    "This file does not establish which properties were required, so it supports no coverage or completeness claim.",
                ));
            }
            None => lines.push(kv("execution", state(&run.execution))),
        }
        if let Some(Evidence::Observed { value }) = execution.map(|e| &e.required_positions) {
            lines.push(plain(""));
            lines.push(plain("positions (property, step):"));
            lines.extend(value.iter().map(|p| {
                plain(format!(
                    "  property {} at step {}: {}  observation {}",
                    p.property_index,
                    p.step_index,
                    snake(&p.status),
                    state(&p.observation)
                ))
            }));
        }
        lines.push(plain(""));
        let recorded = app
            .selected_run()
            .map_or(&[][..], |r| r.findings.as_slice());
        if recorded.is_empty() {
            lines.push(plain("recorded violations in this run: none (not a pass)"));
        }
        for finding in recorded {
            lines.push(plain(format!(
                "recorded violation: {} ({})",
                finding.invariant_id, finding.id
            )));
        }
        // Names only, for reference. No verdict is derived for them from this file.
        let outside: Vec<&str> = extended_catalog()
            .iter()
            .map(|d| d.id)
            .filter(|id| !definitions.iter().any(|d| d.property_id == *id))
            .collect();
        lines.push(plain(format!(
            "registered checks outside the declaration, not evaluated here: {}",
            outside.join(", ")
        )));
        frame.render_widget(para(lines, title, app.scroll), right);
    }

    fn reports(frame: &mut Frame, app: &App, area: Rect) {
        let mut lines = vec![plain("Export is disabled: this view writes no files.")];
        if let Some(view) = app.saved_view() {
            lines.push(kv("campaign", text(&view.source.id)));
            lines.push(kv("source sha256", view.source.sha256.clone()));
        }
        lines.push(plain("formats, all unavailable from this view:"));
        for (format, _, file) in FORMATS {
            lines.push(plain(format!("  {format:<9}{file}: unavailable here")));
        }
        lines.push(plain(provenance_line((0..app.runs.len()).map(|index| {
            app.saved_run(index).and_then(|run| run.provenance.value())
        }))));
        lines.push(plain(
            "redaction: none. This is a full campaign file with its private detail.",
        ));
        lines.extend(report_limitations());
        lines.push(plain(
            "To print a format, run `tokenscope report <campaign-id> --format <format>` on a copy stored",
        ));
        lines.push(plain(
            "  as <dir>/<campaign-id>/campaign.json, with --out <dir>. Or use `tokenscope view`.",
        ));
        frame.render_widget(para(lines, "Reports and reproduction", app.scroll), area);
    }

    fn help(frame: &mut Frame, app: &App, area: Rect) {
        let digest = app
            .saved_view()
            .map_or_else(String::new, |view| view.source.sha256.clone());
        let lines = vec![
            plain("Mode"),
            plain(
                "  Read-only view of a saved campaign. The file is trusted local evidence that is displayed, never executed.",
            ),
            plain("  Nothing is run, replayed or written, and no RPC call is made."),
            plain(""),
            plain("What is shown"),
            plain(
                "  The shared Framework projection (VIEW-1 v1) of the file, the same one `tokenscope view` prints.",
            ),
            plain(
                "  Run and step statuses are held, untested, unsupported, rejected, failed, succeeded or unavailable.",
            ),
            plain(
                "  A field the file cannot establish shows unknown, missing, redacted or unavailable, never zero or a pass.",
            ),
            plain(
                "  Amounts are exact integers with their unit. Property results are those the file records, not re-derived.",
            ),
            plain("  Declaration binding is shown as recorded. It is not an acceptance."),
            plain(
                "  Instruction coverage has no total; a run without a record is not zero coverage.",
            ),
            plain(""),
            plain("Limits"),
            plain(
                "  Documents over 32 MiB, unsupported schema versions and other artifact kinds are rejected before display.",
            ),
            plain(
                "  Only schema version 1 campaigns open here. Use `tokenscope view` for traces, reports and batches.",
            ),
            plain("  Severity is advisory and a finding is not proof of exploitability."),
            plain(""),
            plain("Shortcuts"),
            plain(
                "  1-9 / Tab / Shift-Tab  switch screen        j k / arrows / Home End  move selection",
            ),
            plain(
                "  PgUp PgDn  scroll details (page lists)       /  filter scenarios (Enter keeps, Esc clears)",
            ),
            plain("  ?  help     q or Ctrl-C  quit"),
            plain("  r, t, x, e and p are disabled in this view."),
            plain(""),
            kv("source file sha256", digest),
        ];
        frame.render_widget(para(lines, "Configuration and help", app.scroll), area);
    }
}

/// The comparison of two saved artifacts. Every judgement shown is the Framework's: this module
/// only lays out its eligibility, issues and differences, with what each source records.
mod compare {
    use tokenscope_model::evidence_view::{
        ComparisonEligibility, ComparisonValue, EvidenceView, ImportedEvidence, SavedComparison,
    };

    use super::*;

    pub(super) fn draw(frame: &mut Frame, app: &App, comparison: &Comparison) {
        let [body, footer] =
            Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());
        let result = &comparison.result;
        let mut lines = verdict(result);
        lines.push(plain(""));
        for (side, imported) in [("left", &comparison.left), ("right", &comparison.right)] {
            lines.extend(source(side, imported));
            lines.push(plain(""));
        }
        lines.extend(differences(result));
        frame.render_widget(
            para(lines, "Saved comparison (read-only)", app.scroll),
            body,
        );
        frame.render_widget(
            Paragraph::new("j/k PgUp PgDn Home scroll  q quit | nothing is run or written"),
            footer,
        );
    }

    fn eligibility(state: ComparisonEligibility) -> &'static str {
        match state {
            ComparisonEligibility::Eligible => "eligible",
            ComparisonEligibility::Incompatible => "incompatible",
            ComparisonEligibility::Missing => "missing",
            ComparisonEligibility::Redacted => "redacted",
            ComparisonEligibility::Unavailable => "unavailable",
        }
    }

    /// Whether the pair can be compared, and every reason it cannot, before anything else.
    fn verdict(result: &SavedComparison) -> Vec<Line<'static>> {
        let comparable = result.eligibility == ComparisonEligibility::Eligible;
        let (text, color) = if comparable {
            (
                "COMPARABLE: scope and identity match".to_string(),
                Color::Green,
            )
        } else {
            (
                format!("NOT COMPARABLE: {}", eligibility(result.eligibility)),
                Color::Red,
            )
        };
        let mut lines = vec![Line::from(Span::styled(
            text,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        ))];
        lines.extend(result.issues.iter().map(|issue| {
            let run = issue
                .run_position
                .map_or_else(String::new, |run| format!("run {run} "));
            plain(format!(
                "  {run}{}: {}",
                issue.field,
                eligibility(issue.state)
            ))
        }));
        lines
    }

    /// One side's identity, scope, provenance, applicability and evidence availability.
    fn source(side: &str, imported: &ImportedEvidence) -> Vec<Line<'static>> {
        let view: &EvidenceView = &imported.view;
        let src = &view.source;
        let id = |evidence: &Evidence<String>| saved::shown(evidence, Clone::clone);
        let mut lines = vec![
            plain(format!("{side} source:")),
            plain(format!(
                "  {} schema {}  id {}  campaign {}",
                saved::snake(&src.kind),
                saved::shown(&src.schema_version, |v| v.to_string()),
                id(&src.id),
                id(&src.campaign_id)
            )),
            plain(format!("  sha256 {}", src.sha256)),
            plain(format!(
                "  scope: target {}  seed {}",
                id(&view.target),
                saved::shown(&view.seed, saved::quantity)
            )),
        ];
        match &view.runs {
            Evidence::Observed { value } => {
                for run in value {
                    let execution = run.execution.value();
                    let provenance = run.provenance.value().map_or_else(
                        || "provenance unknown".to_string(),
                        |p| {
                            format!(
                                "lock {} elfs {}",
                                p.runtime_dependency_lock_sha256
                                    .chars()
                                    .take(16)
                                    .collect::<String>(),
                                p.program_elf_sha256.len()
                            )
                        },
                    );
                    let required = execution.map_or_else(
                        || "unavailable".to_string(),
                        |e| match &e.required_properties {
                            Evidence::Observed { value } if value.complete => "complete".into(),
                            Evidence::Observed { .. } => "incomplete".into(),
                            other => saved::state(other),
                        },
                    );
                    lines.push(plain(format!(
                        "  run {}: {}  verdicts {}  required properties {required}  trace {}  {provenance}",
                        run.position,
                        run.status.label(),
                        saved::flag(&run.has_applicable_verdicts),
                        saved::state(&run.trace),
                    )));
                }
            }
            other => lines.push(plain(format!("  runs: {}", saved::state(other)))),
        }
        lines
    }

    fn value(evidence: &Evidence<ComparisonValue>) -> String {
        saved::shown(evidence, |value| match value {
            ComparisonValue::Quantity(quantity) => saved::quantity(quantity),
            ComparisonValue::Boolean(flag) => flag.to_string(),
            ComparisonValue::Outcome(o) => outcome(*o).0.into(),
            ComparisonValue::Status(status) => status.label().into(),
            ComparisonValue::Property(status) => saved::snake(status),
            ComparisonValue::Present => "present".into(),
        })
    }

    fn differences(result: &SavedComparison) -> Vec<Line<'static>> {
        if result.eligibility != ComparisonEligibility::Eligible {
            return vec![plain(
                "differences: not computed, because the evidence is not comparable.",
            )];
        }
        if result.differences.is_empty() {
            return vec![plain(
                "differences: none in the displayed fields. This is not a claim of equivalence.",
            )];
        }
        let mut lines = vec![plain(format!(
            "differences ({}):",
            result.differences.len()
        ))];
        lines.extend(result.differences.iter().map(|d| {
            let position = match (d.run_position, d.step_position) {
                (Some(run), Some(step)) => format!("run {run} step {step} "),
                (Some(run), None) => format!("run {run} "),
                _ => String::new(),
            };
            plain(format!(
                "  {position}{}: {} -> {}",
                d.field,
                value(&d.left),
                value(&d.right)
            ))
        }));
        lines
    }
}
