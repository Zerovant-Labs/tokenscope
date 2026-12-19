//! Pure TUI state and key handling. No terminal I/O and no execution happens here: side effects
//! are requested through [`Command`] and carried out by the driver.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokenscope_adapter::GenericBatchSpec;
use tokenscope_invariants::{InvariantDef, InvariantRegistry, catalog, extended_catalog};
use tokenscope_model::{
    Campaign, CorpusCase, Expectation, Finding, ModelError, RunRecord,
    evidence_view::{
        Evidence, EvidenceKind, EvidenceView, ImportedEvidence, RequiredDefinitionView, RunView,
        SavedComparison, compare_imported_evidence,
    },
};
use tokenscope_report::Artifacts;
use tokenscope_scenarios::SuiteSelection;

use crate::runner::{RunEvent, WorkerPlan, WorkerSnapshot};

/// The ten screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Campaign state and progress.
    Dashboard,
    /// Scenario list with filtering.
    Scenarios,
    /// Steps, snapshots and logs of one scenario.
    Execution,
    /// All findings.
    Findings,
    /// Mint configuration, accounts and authorities.
    TokenConfig,
    /// Invariant definitions and verdicts.
    Invariants,
    /// Regression corpus.
    Corpus,
    /// Exports and reproduction details.
    Reports,
    /// Settings, capabilities and shortcuts.
    Help,
    /// Progress, observed coverage, worker status and limits, chains, differential and economic findings.
    Analysis,
}

impl Screen {
    /// All screens in tab order (digit keys 1..=9).
    pub const ALL: [Screen; 10] = [
        Screen::Dashboard,
        Screen::Scenarios,
        Screen::Execution,
        Screen::Findings,
        Screen::TokenConfig,
        Screen::Invariants,
        Screen::Corpus,
        Screen::Reports,
        Screen::Help,
        Screen::Analysis,
    ];

    /// Short title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Scenarios => "Scenarios",
            Self::Execution => "Execution",
            Self::Findings => "Findings",
            Self::TokenConfig => "Token",
            Self::Invariants => "Invariants",
            Self::Corpus => "Corpus",
            Self::Reports => "Reports",
            Self::Help => "Help",
            Self::Analysis => "Analysis",
        }
    }

    /// Parse a screen from its name (case-insensitive) or digit.
    pub fn parse(s: &str) -> Option<Screen> {
        let s = s.to_ascii_lowercase();
        Screen::ALL.iter().copied().enumerate().find_map(|(i, sc)| {
            (sc.title().eq_ignore_ascii_case(&s)
                || s == (i + 1).to_string()
                || (s == "0" && sc == Screen::Analysis))
                .then_some(sc)
        })
    }

    fn index(self) -> usize {
        Screen::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// Settings shown on the help screen and used when (re)running.
#[derive(Debug, Clone)]
pub struct Options {
    /// Target identifier.
    pub target: String,
    /// Seed for generated scenarios.
    pub seed: u64,
    /// Number of generated scenarios.
    pub count: usize,
    /// Which built-in scenarios run.
    pub suite: SuiteSelection,
    /// Whether to evaluate the 13-invariant extended set instead of only the 6 core checks.
    pub extended: bool,
    /// Artifact output directory.
    pub out_dir: PathBuf,
    /// Corpus directory.
    pub corpus_dir: PathBuf,
    /// Program directory override.
    pub program_dir: Option<PathBuf>,
    /// Run each scenario in its own worker process instead of in this one.
    pub workers: Option<WorkerPlan>,
}

/// A side effect the driver must perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Re-run the campaign (possibly with a different target).
    Rerun,
    /// Export the finished campaign's artifacts.
    Export,
    /// Replay the corpus case with this id.
    ReplayCase(String),
    /// Ask the running campaign to stop before its next scenario.
    Cancel,
}

/// Result of a corpus replay shown in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseOutcome {
    /// Whether the replay matched the expectation.
    pub ok: bool,
    /// What replay produced.
    pub actual: Expectation,
}

/// Status shown when a key would run, export or replay in a read-only saved view.
pub const READ_ONLY: &str =
    "read-only saved evidence: runs, exports and corpus replay are disabled";

/// What identifies a local corpus case file and whether this build could replay it. Gathered
/// when the corpus is loaded, from the case and its own file only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseMetadata {
    /// Where the case would be read from: `<corpus dir>/<id>.json`.
    pub path: PathBuf,
    /// SHA-256 of that file, unknown when no file of that name exists.
    pub sha256: Option<String>,
    /// Whether this build has an adapter for the case's target.
    pub has_adapter: bool,
    /// Whether the stored target spec path resolves to a file. `None` when the case stores none.
    pub spec_present: Option<bool>,
}

/// Two saved artifacts side by side, with the Framework's comparison of them.
#[derive(Debug)]
pub struct Comparison {
    /// The first artifact, as imported.
    pub left: ImportedEvidence,
    /// The second artifact, as imported.
    pub right: ImportedEvidence,
    /// Eligibility, issues and differences under PROVENANCE-1.
    pub result: SavedComparison,
}

/// One program file a spec names, as read for a preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramPreview {
    /// `target`, or the extra program's label.
    pub label: String,
    /// The path as written in the spec.
    pub written: PathBuf,
    /// That path resolved against the working directory, as the CLI resolves it.
    pub resolved: PathBuf,
    /// Size of the bytes read.
    pub bytes: u64,
    /// SHA-256 of the bytes read. Nothing later is bound to it.
    pub sha256: String,
}

/// A local generic target configuration, read and validated for display only. Nothing is
/// deployed or executed to build it.
#[derive(Debug, Clone)]
pub struct SpecPreview {
    /// The spec file, resolved against the working directory.
    pub path: PathBuf,
    /// Size of the spec document.
    pub bytes: u64,
    /// SHA-256 of the spec document.
    pub sha256: String,
    /// The document as Framework's strict reader returned it.
    pub spec: GenericBatchSpec,
    /// Every program file, target first.
    pub programs: Vec<ProgramPreview>,
    /// Bytes of all programs together.
    pub program_bytes: u64,
    /// Product build lock of this binary.
    pub lock_sha256: String,
}

/// One page of an assessment view: a name and the text a product facade returned.
#[derive(Debug, Clone)]
pub struct DocumentPage {
    /// Tab title.
    pub name: String,
    /// The rendered text. Shown as given, with control characters escaped.
    pub text: String,
}

/// Read-only pages of assessment results (pilot, history, authenticity, compatibility, monitoring).
#[derive(Debug, Clone)]
pub struct DocumentView {
    /// Where the pages came from, shown in the title.
    pub source: String,
    /// The pages, in tab order.
    pub pages: Vec<DocumentPage>,
    /// Current page.
    pub page: usize,
}

/// Full UI state.
#[derive(Debug)]
pub struct App {
    /// Settings.
    pub opts: Options,
    /// Active screen.
    pub screen: Screen,
    /// Completed runs so far (live during a campaign).
    pub runs: Vec<RunRecord>,
    /// Total scenarios in the current campaign.
    pub total: usize,
    /// Finished campaign.
    pub campaign: Option<Campaign>,
    /// Whether a campaign is running.
    pub running: bool,
    /// Wall time since the campaign started (set by the driver).
    pub elapsed: Duration,
    /// Selected row in the (filtered) scenario list.
    pub selected: usize,
    /// Selected finding.
    pub finding_sel: usize,
    /// Selected invariant.
    pub invariant_sel: usize,
    /// Selected corpus case.
    pub corpus_sel: usize,
    /// Scenario filter text.
    pub filter: String,
    /// Whether keystrokes edit the filter.
    pub filtering: bool,
    /// Scroll offset for detail panes.
    pub scroll: u16,
    /// Recent activity lines.
    pub activity: Vec<String>,
    /// Corpus cases loaded from disk.
    pub corpus_cases: Vec<CorpusCase>,
    /// Identity and compatibility of each loaded case, by case id.
    pub corpus_meta: HashMap<String, CaseMetadata>,
    /// Replay results by case id.
    pub corpus_results: HashMap<String, CaseOutcome>,
    /// Last exported artifacts.
    pub artifacts: Option<Artifacts>,
    /// Status line message.
    pub status: String,
    /// Set when the user asked to quit.
    pub should_quit: bool,
    /// Side effect requested by the last key press.
    pub pending: Option<Command>,
    /// Cancellation flag of the current campaign. A new campaign gets a new flag.
    pub cancel: Arc<AtomicBool>,
    /// Whether the runs held were produced with the extended invariant registry. A toggle of
    /// [`Options::extended`] does not change it until a new campaign starts.
    pub runs_extended: bool,
    /// The last campaign was cancelled: [`App::runs`] is incomplete and there is no campaign.
    pub cancelled: bool,
    /// Saved evidence this app only displays. When set, no run, export or replay is ever
    /// requested, whatever key is pressed.
    pub saved: Option<ImportedEvidence>,
    /// Set for a comparison of two saved artifacts. Like [`App::saved`] it is display only.
    pub comparison: Option<Box<Comparison>>,
    /// Set for a configuration preview. Display only, like [`App::saved`].
    pub preview: Option<Box<SpecPreview>>,
    /// Set for an assessment view. Display only.
    pub document: Option<Box<DocumentView>>,
    /// What the isolated workers are doing, when the campaign runs in worker processes.
    pub workers: Option<WorkerSnapshot>,
    /// The last campaign ended incomplete because worker processes failed or the run was refused.
    pub incomplete: bool,
}

impl App {
    /// New app in the "running" state for `opts`.
    pub fn new(opts: Options) -> Self {
        let runs_extended = opts.extended;
        Self {
            runs_extended,
            opts,
            screen: Screen::Dashboard,
            runs: vec![],
            total: 0,
            campaign: None,
            running: true,
            elapsed: Duration::ZERO,
            selected: 0,
            finding_sel: 0,
            invariant_sel: 0,
            corpus_sel: 0,
            filter: String::new(),
            filtering: false,
            scroll: 0,
            activity: vec![],
            corpus_cases: vec![],
            corpus_meta: HashMap::new(),
            corpus_results: HashMap::new(),
            artifacts: None,
            status: "running campaign...".into(),
            should_quit: false,
            pending: None,
            cancel: Arc::default(),
            cancelled: false,
            saved: None,
            comparison: None,
            preview: None,
            document: None,
            workers: None,
            incomplete: false,
        }
    }

    /// Display assessment results read-only. Nothing runs and nothing is written.
    pub fn from_documents(source: String, pages: Vec<DocumentPage>) -> Self {
        let mut app = Self::new(Options {
            target: "assessment".into(),
            seed: 0,
            count: 0,
            suite: SuiteSelection::None,
            extended: false,
            out_dir: PathBuf::new(),
            corpus_dir: PathBuf::new(),
            program_dir: None,
            workers: None,
        });
        app.running = false;
        app.status = "read-only assessment: nothing runs".into();
        app.document = Some(Box::new(DocumentView {
            source,
            pages,
            page: 0,
        }));
        app
    }

    fn handle_document_key(&mut self, key: KeyCode) {
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let count = doc.pages.len().max(1);
        let before = doc.page;
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => doc.page = (doc.page + 1) % count,
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                doc.page = (doc.page + count - 1) % count
            }
            KeyCode::Char(d @ '1'..='9') => {
                let i = d as usize - '1' as usize;
                if i < doc.pages.len() {
                    doc.page = i;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::Home => self.scroll = 0,
            _ => {}
        }
        if doc.page != before {
            self.scroll = 0;
        }
    }

    /// Display a loaded configuration. Nothing runs and no run, export or replay can be
    /// requested from this view.
    pub fn from_preview(preview: SpecPreview) -> Self {
        let mut app = Self::new(Options {
            target: preview.spec.config.target_id.clone(),
            seed: 0,
            count: 0,
            suite: SuiteSelection::None,
            extended: false,
            out_dir: PathBuf::new(),
            corpus_dir: PathBuf::new(),
            program_dir: None,
            workers: None,
        });
        app.running = false;
        app.status = "read-only preview: nothing runs".into();
        app.preview = Some(Box::new(preview));
        app
    }

    fn handle_preview_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::Home => self.scroll = 0,
            _ => {}
        }
    }

    /// Display a saved campaign without running anything. The caller supplies evidence already
    /// read and validated by a Framework importer (kind, schema version and size). This reads
    /// the campaign back from the original bytes, so a trusted file is parsed once more under
    /// the model's own schema check. Nothing here executes, and every side effect stays disabled.
    pub fn from_saved(imported: ImportedEvidence) -> Result<Self, ModelError> {
        if imported.view.source.kind != EvidenceKind::Campaign {
            return Err(ModelError::Malformed(
                "the TUI imports a saved campaign only".into(),
            ));
        }
        let campaign = Campaign::from_json(imported.source_json())?;
        let mut app = Self::new(Options {
            target: campaign.target.clone(),
            seed: campaign.seed,
            count: 0,
            suite: SuiteSelection::None,
            extended: false,
            out_dir: PathBuf::new(),
            corpus_dir: PathBuf::new(),
            program_dir: None,
            workers: None,
        });
        app.runs = campaign.runs.clone();
        app.total = campaign.runs.len();
        app.running = false;
        app.status = READ_ONLY.into();
        app.push_activity(format!(
            "imported saved campaign {} ({} runs, read-only)",
            campaign.id,
            campaign.runs.len()
        ));
        app.campaign = Some(campaign);
        app.saved = Some(imported);
        Ok(app)
    }

    /// Display two saved artifacts and their comparison. The caller supplies evidence already
    /// read and validated by a Framework importer. Comparing reads the saved bytes only: it
    /// starts no run or replay and writes nothing.
    pub fn from_comparison(
        left: ImportedEvidence,
        right: ImportedEvidence,
    ) -> Result<Self, ModelError> {
        let result = compare_imported_evidence(&left, &right)?;
        let mut app = Self::new(Options {
            target: "saved comparison".into(),
            seed: 0,
            count: 0,
            suite: SuiteSelection::None,
            extended: false,
            out_dir: PathBuf::new(),
            corpus_dir: PathBuf::new(),
            program_dir: None,
            workers: None,
        });
        app.running = false;
        app.status = READ_ONLY.into();
        app.comparison = Some(Box::new(Comparison {
            left,
            right,
            result,
        }));
        Ok(app)
    }

    /// Whether this app only displays saved evidence.
    pub fn is_read_only(&self) -> bool {
        self.saved.is_some()
            || self.comparison.is_some()
            || self.preview.is_some()
            || self.document.is_some()
    }

    /// The shared Framework projection of the saved evidence being displayed.
    pub fn saved_view(&self) -> Option<&EvidenceView> {
        self.saved.as_ref().map(|saved| &saved.view)
    }

    /// Projection of the run at `index` in [`App::runs`]. Positions in the projection are the
    /// zero-based positions in the saved campaign, which is the order of `runs`.
    pub fn saved_run(&self, index: usize) -> Option<&RunView> {
        match &self.saved_view()?.runs {
            Evidence::Observed { value } => value.get(index),
            _ => None,
        }
    }

    /// Projection of the selected run.
    pub fn selected_saved_run(&self) -> Option<&RunView> {
        self.saved_run(self.selected_index()?)
    }

    /// Required property definitions the selected saved run declares. Empty when the saved
    /// evidence does not record a declaration.
    pub fn saved_required_definitions(&self) -> &[RequiredDefinitionView] {
        let required = self
            .selected_saved_run()
            .and_then(|run| match &run.execution {
                Evidence::Observed { value } => value.required_properties.value(),
                _ => None,
            });
        required.map_or(&[], |required| required.properties.as_slice())
    }

    /// Reset run state before a re-run (keeps screen, filter and settings).
    pub fn reset_run(&mut self) {
        // The replaced campaign stops before its next scenario.
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::default();
        self.cancelled = false;
        self.incomplete = false;
        self.workers = None;
        self.runs_extended = self.opts.extended;
        self.runs.clear();
        self.total = 0;
        self.campaign = None;
        self.running = true;
        self.elapsed = Duration::ZERO;
        self.selected = 0;
        self.finding_sel = 0;
        self.artifacts = None;
        self.scroll = 0;
        self.activity.clear();
        self.status = "running campaign...".into();
    }

    /// Apply an event from the runner.
    pub fn apply(&mut self, ev: RunEvent) {
        match ev {
            RunEvent::Started { total } => {
                self.total = total;
                self.push_activity(format!("started {total} scenarios on {}", self.opts.target));
            }
            RunEvent::Run(rec) => {
                self.push_activity(format!(
                    "{}/{} {:?} {}",
                    self.runs.len() + 1,
                    self.total,
                    rec.outcome,
                    rec.scenario.name
                ));
                self.runs.push(*rec);
            }
            RunEvent::Cancelled { completed, total } => {
                self.running = false;
                self.cancelled = true;
                self.campaign = None;
                self.status = format!(
                    "cancelled: {completed} of {total} scenarios ran; incomplete, not exportable"
                );
                self.push_activity(format!("campaign cancelled after {completed}/{total}"));
            }
            RunEvent::Workers(snapshot) => self.workers = Some(*snapshot),
            RunEvent::Incomplete { completed, total } => {
                self.running = false;
                self.incomplete = true;
                self.campaign = None;
                self.status = format!(
                    "incomplete: {completed} of {total} scenarios completed; worker failures are on the Analysis screen (key 0)"
                );
                self.push_activity(format!("campaign incomplete after {completed}/{total}"));
            }
            RunEvent::Finished(c) => {
                self.running = false;
                let t = c.totals();
                self.status = format!("finished: {} findings", t.findings);
                self.push_activity(format!("finished campaign {}", c.id));
                self.campaign = Some(*c);
            }
        }
    }

    fn push_activity(&mut self, line: String) {
        self.activity.push(line);
        let overflow = self.activity.len().saturating_sub(200);
        self.activity.drain(..overflow);
    }

    /// Indices into `runs` that match the filter.
    pub fn visible_runs(&self) -> Vec<usize> {
        let f = self.filter.to_lowercase();
        self.runs
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                f.is_empty()
                    || r.scenario.name.to_lowercase().contains(&f)
                    || r.scenario_id.to_lowercase().contains(&f)
                    || format!("{:?}", r.outcome).to_lowercase().contains(&f)
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Position in [`App::runs`] of the selected run, after filtering.
    pub fn selected_index(&self) -> Option<usize> {
        let v = self.visible_runs();
        v.get(self.selected.min(v.len().saturating_sub(1))).copied()
    }

    /// Currently selected run.
    pub fn selected_run(&self) -> Option<&RunRecord> {
        self.selected_index().map(|i| &self.runs[i])
    }

    /// All findings in run order.
    pub fn findings(&self) -> Vec<&Finding> {
        self.runs.iter().flat_map(|r| r.findings.iter()).collect()
    }

    /// Position in [`App::runs`] of the run that recorded the selected finding.
    pub fn selected_finding_run(&self) -> Option<usize> {
        let positions: Vec<usize> = self
            .runs
            .iter()
            .enumerate()
            .flat_map(|(i, r)| r.findings.iter().map(move |_| i))
            .collect();
        positions
            .get(self.finding_sel.min(positions.len().saturating_sub(1)))
            .copied()
    }

    /// Currently selected finding.
    pub fn selected_finding(&self) -> Option<&Finding> {
        let f = self.findings();
        f.get(self.finding_sel.min(f.len().saturating_sub(1)))
            .copied()
    }

    /// Invariant registry matching [`Options::extended`].
    pub fn invariant_registry(&self) -> InvariantRegistry {
        if self.opts.extended {
            InvariantRegistry::with_extended_invariants()
        } else {
            InvariantRegistry::default()
        }
    }

    /// Invariant definitions active under [`Options::extended`].
    pub fn invariant_catalog(&self) -> Vec<InvariantDef> {
        if self.opts.extended {
            extended_catalog().to_vec()
        } else {
            catalog().to_vec()
        }
    }

    fn list_len(&self) -> usize {
        match self.screen {
            Screen::Scenarios | Screen::Execution | Screen::TokenConfig => {
                self.visible_runs().len()
            }
            Screen::Findings => self.findings().len(),
            Screen::Invariants if self.is_read_only() => self.saved_required_definitions().len(),
            Screen::Invariants => self.invariant_catalog().len(),
            Screen::Corpus => self.corpus_cases.len(),
            _ => 0,
        }
    }

    fn selection_mut(&mut self) -> Option<&mut usize> {
        match self.screen {
            Screen::Scenarios | Screen::Execution | Screen::TokenConfig => Some(&mut self.selected),
            Screen::Findings => Some(&mut self.finding_sel),
            Screen::Invariants => Some(&mut self.invariant_sel),
            Screen::Corpus => Some(&mut self.corpus_sel),
            _ => None,
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.list_len();
        let screen_has_sel = self.selection_mut().is_some();
        if let Some(sel) = self.selection_mut() {
            let max = len.saturating_sub(1) as isize;
            *sel = (*sel as isize + delta).clamp(0, max) as usize;
        }
        if screen_has_sel {
            self.scroll = 0;
        }
    }

    fn goto(&mut self, screen: Screen) {
        self.screen = screen;
        self.scroll = 0;
    }

    /// A comparison is one scrolling page: only scrolling and quitting do anything.
    fn handle_comparison_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(10),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(10),
            KeyCode::Home => self.scroll = 0,
            _ => {}
        }
    }

    /// Handle one key press.
    pub fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }
        if self.comparison.is_some() {
            self.handle_comparison_key(key.code);
            return;
        }
        if self.preview.is_some() {
            self.handle_preview_key(key.code);
            return;
        }
        if self.document.is_some() {
            self.handle_document_key(key.code);
            return;
        }
        if self.filtering {
            match key.code {
                KeyCode::Esc => {
                    self.filter.clear();
                    self.filtering = false;
                    self.selected = 0;
                }
                KeyCode::Enter => self.filtering = false,
                KeyCode::Backspace => {
                    self.filter.pop();
                    self.selected = 0;
                }
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.filter.push(c);
                    self.selected = 0;
                }
                _ => {}
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char(d @ '1'..='9') => self.goto(Screen::ALL[d as usize - '1' as usize]),
            KeyCode::Char('0') => self.goto(Screen::Analysis),
            KeyCode::Char('?') => self.goto(Screen::Help),
            KeyCode::Tab => self.goto(Screen::ALL[(self.screen.index() + 1) % Screen::ALL.len()]),
            KeyCode::BackTab => {
                let n = Screen::ALL.len();
                self.goto(Screen::ALL[(self.screen.index() + n - 1) % n]);
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::PageDown => {
                if self.selection_mut().is_some()
                    && matches!(self.screen, Screen::Scenarios | Screen::Corpus)
                {
                    self.move_selection(10);
                } else {
                    self.scroll = self.scroll.saturating_add(5);
                }
            }
            KeyCode::PageUp => {
                if self.selection_mut().is_some()
                    && matches!(self.screen, Screen::Scenarios | Screen::Corpus)
                {
                    self.move_selection(-10);
                } else {
                    self.scroll = self.scroll.saturating_sub(5);
                }
            }
            KeyCode::Home => self.move_selection(isize::MIN / 2),
            KeyCode::End => self.move_selection(isize::MAX / 2),
            KeyCode::Char('/') if self.screen == Screen::Scenarios => self.filtering = true,
            KeyCode::Char('t' | 'x' | 'r' | 'e' | 'c') if self.is_read_only() => {
                self.status = READ_ONLY.into();
            }
            KeyCode::Char('p') | KeyCode::Enter
                if self.is_read_only() && self.screen == Screen::Corpus =>
            {
                self.status = READ_ONLY.into();
            }
            KeyCode::Char('t') => {
                self.opts.target = if self.opts.target == "demo-escrow-vulnerable" {
                    "demo-escrow-corrected".into()
                } else {
                    "demo-escrow-vulnerable".into()
                };
                self.pending = Some(Command::Rerun);
            }
            KeyCode::Char('x') => {
                self.opts.extended = !self.opts.extended;
                let max_idx = self.invariant_catalog().len().saturating_sub(1);
                self.invariant_sel = self.invariant_sel.min(max_idx);
                self.pending = Some(Command::Rerun);
            }
            KeyCode::Char('c') if !self.is_read_only() => {
                if self.running {
                    self.status =
                        "cancelling: waiting for the running scenario to finish...".into();
                    self.pending = Some(Command::Cancel);
                } else {
                    self.status = "nothing to cancel: no campaign is running".into();
                }
            }
            KeyCode::Char('r') => self.pending = Some(Command::Rerun),
            KeyCode::Char('e') => {
                if self.campaign.is_some() {
                    self.pending = Some(Command::Export);
                } else if self.cancelled {
                    self.status =
                        "campaign was cancelled: results are incomplete, nothing to export".into();
                } else {
                    self.status =
                        "campaign still running; export is available when it finishes".into();
                }
            }
            KeyCode::Char('p') | KeyCode::Enter if self.screen == Screen::Corpus => {
                if let Some(c) = self.corpus_cases.get(self.corpus_sel) {
                    self.pending = Some(Command::ReplayCase(c.id.clone()));
                }
            }
            _ => {}
        }
    }
}
