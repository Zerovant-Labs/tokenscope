//! The live job view of `tokenscope jobs ui` (R3 M03).
//!
//! It shows OPS-1 snapshots as the [`Service`] gives them, already checked, and sends only the
//! controls a snapshot offers. It keeps no job state of its own, so what it shows survives a restart
//! of the view and is replaced by every answer of the server.

use std::{
    collections::HashMap,
    io,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, List, ListItem, ListState, Paragraph, Wrap},
};
use serde_json::Value;

use crate::driver::termination_flag;

/// Time between two readings of the job list.
const REFRESH: Duration = Duration::from_millis(500);
/// A working job that did not change for this long is stale.
const STALE_AFTER: Duration = Duration::from_secs(15);
const RETRY_SECONDS: [u64; 5] = [1, 2, 4, 8, 15];

/// A control of one job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Stop the job for good.
    Cancel,
    /// Save the finished cases.
    Checkpoint,
    /// Save the finished cases and pause.
    Pause,
    /// Continue from the checkpoint.
    Resume,
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel job",
            Self::Checkpoint => "Save checkpoint",
            Self::Pause => "Pause at checkpoint",
            Self::Resume => "Resume job",
        }
    }
}

/// Why a call to the server failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The session ended. Nothing is retried.
    Ended(String),
    /// No answer. It is tried again.
    Unreachable(String),
    /// The server said no.
    Refused(String),
}

/// The operation service: snapshots of the jobs, newest first, and their controls.
pub trait Service {
    /// The listed jobs as OPS-1 snapshot records.
    fn jobs(&mut self) -> Result<Vec<Value>, Failure>;
    /// Sends one control of `job`, a snapshot from [`Service::jobs`].
    fn control(&mut self, job: &Value, action: Action) -> Result<(), Failure>;
}

fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or("-")
}

fn id(job: &Value) -> &str {
    text(job, "/latest/job_id")
}

fn actions(job: &Value) -> Vec<Action> {
    let offered = job["controls"].as_array();
    offered
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .flat_map(|control| match control {
            "cancel" => &[Action::Cancel][..],
            "checkpoint" => &[Action::Checkpoint, Action::Pause],
            "resume" => &[Action::Resume],
            _ => &[],
        })
        .copied()
        .collect()
}

/// State of the view.
#[derive(Default)]
pub struct Dashboard {
    jobs: Vec<Value>,
    /// When each job last changed, by identifier.
    changed: HashMap<String, Instant>,
    selected: usize,
    /// Keys act on the controls of the selected job instead of the list.
    on_controls: bool,
    action: usize,
    confirming: bool,
    /// The last connection problem. The jobs shown are then the last known ones.
    lost: Option<String>,
    ended: bool,
    notice: String,
    /// The user asked to leave.
    pub quit: bool,
}

impl Dashboard {
    /// Replaces the jobs with a new answer of the server.
    pub fn show(&mut self, jobs: Vec<Value>, now: Instant) {
        let before = self.job().map(|j| (id(j).to_owned(), actions(j)));
        let selected = before.as_ref().map(|b| b.0.clone());
        for job in &jobs {
            if !self.jobs.contains(job) {
                self.changed.insert(id(job).to_owned(), now);
            }
        }
        self.jobs = jobs;
        self.lost = None;
        // The selection follows its job, because new jobs are listed first.
        self.selected = selected
            .and_then(|s| self.jobs.iter().position(|j| id(j) == s))
            .unwrap_or_else(|| self.selected.min(self.jobs.len().saturating_sub(1)));
        // A key meant for one job or control must not reach another one that took its place.
        if before != self.job().map(|j| (id(j).to_owned(), actions(j))) {
            self.action = 0;
            self.confirming = false;
        }
    }

    /// Records a failed call.
    pub fn failed(&mut self, failure: Failure) {
        match failure {
            Failure::Ended(why) => {
                self.ended = true;
                self.jobs.clear();
                self.notice = why;
            }
            Failure::Unreachable(why) => self.lost = Some(why),
            Failure::Refused(why) => self.notice = why,
        }
    }

    fn job(&self) -> Option<&Value> {
        self.jobs.get(self.selected)
    }

    /// Handles one key and returns the control to send, with its job.
    pub fn key(&mut self, key: KeyEvent) -> Option<(Value, Action)> {
        if key.code == KeyCode::Char('q')
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            self.quit = true;
            return None;
        }
        let offered = self.job().map(actions).unwrap_or_default();
        if self.confirming {
            match key.code {
                KeyCode::Enter => {
                    self.confirming = false;
                    return Some((self.job()?.clone(), *offered.get(self.action)?));
                }
                KeyCode::Esc => self.confirming = false,
                _ => {}
            }
            return None;
        }
        match key.code {
            KeyCode::Tab | KeyCode::BackTab => {
                self.on_controls = !self.on_controls && !offered.is_empty();
            }
            KeyCode::Esc => self.on_controls = false,
            KeyCode::Up | KeyCode::Left if self.on_controls => {
                self.action = self.action.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Right if self.on_controls => {
                self.action = (self.action + 1).min(offered.len().saturating_sub(1));
            }
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                self.action = 0;
            }
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(self.jobs.len().saturating_sub(1));
                self.action = 0;
            }
            KeyCode::Enter if !self.on_controls => self.on_controls = !offered.is_empty(),
            KeyCode::Enter => match offered.get(self.action) {
                Some(Action::Cancel) => self.confirming = true,
                Some(&action) => return Some((self.job()?.clone(), action)),
                None => {}
            },
            _ => {}
        }
        None
    }

    fn stale(&self, job: &Value, now: Instant) -> bool {
        matches!(
            text(job, "/latest/state"),
            "preparing" | "running" | "resuming" | "cancel-requested" | "stopping"
        ) && self
            .changed
            .get(id(job))
            .is_some_and(|at| now.saturating_duration_since(*at) >= STALE_AFTER)
    }

    fn detail(&self, job: &Value, now: Instant) -> Vec<Line<'static>> {
        let elapsed = text(job, "/latest/elapsed_ms").parse().unwrap_or(0_u64);
        let mut lines = vec![
            format!("Job {}", id(job)),
            format!(
                "{} {}  attempt {}",
                text(job, "/latest/kind"),
                text(job, "/latest/target_id"),
                job["latest"]["attempt"]
            ),
            format!(
                "State {}{}{}  stage {}  elapsed {}.{}s",
                text(job, "/latest/state"),
                if job["partial"] == true {
                    " (partial)"
                } else {
                    ""
                },
                if self.stale(job, now) { " STALE" } else { "" },
                text(job, "/latest/stage"),
                elapsed / 1000,
                elapsed % 1000 / 100
            ),
        ];
        for metric in job["latest"]["metrics"].as_array().into_iter().flatten() {
            let total = metric["total"]
                .as_str()
                .map(|t| format!(" of {t}"))
                .unwrap_or_default();
            lines.push(format!(
                "  {}: {}{total}",
                text(metric, "/name"),
                metric["value"].as_str().unwrap_or("unavailable")
            ));
        }
        if let Some(message) = job["latest"]["message"].as_str() {
            lines.push(message.to_owned());
        }
        if job["latest"]["error"].is_object() {
            lines.push(format!(
                "Error {}: {}",
                text(job, "/latest/error/code"),
                text(job, "/latest/error/message")
            ));
        }
        if job["checkpoint"].is_object() {
            lines.push(format!("Checkpoint {}", text(job, "/checkpoint/digest")));
        }
        if job["result"].is_object() {
            lines.push(format!(
                "Result {} {} bytes, SHA-256 {}",
                text(job, "/result/format"),
                text(job, "/result/size_bytes"),
                text(job, "/result/digest")
            ));
            lines.push("The job API has no route that returns the result itself.".to_owned());
        }
        lines.into_iter().map(Line::from).collect()
    }

    /// Draws the view. Every size is safe: what does not fit is cut off.
    pub fn draw(&self, frame: &mut Frame, now: Instant) {
        let rows = u16::try_from(self.jobs.len()).unwrap_or(u16::MAX);
        let half = frame.area().height / 2;
        let offered = self.job().map(actions).unwrap_or_default();
        let [list, detail, controls, status] = Layout::vertical([
            Constraint::Length(rows.saturating_add(2).clamp(3, half.max(3))),
            Constraint::Min(0),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .areas(frame.area());
        let marked = Style::new().add_modifier(Modifier::REVERSED);

        let items: Vec<ListItem> = self
            .jobs
            .iter()
            .map(|job| {
                ListItem::new(format!(
                    "{:.8}  {:16} {} {}{}",
                    id(job),
                    text(job, "/latest/state"),
                    text(job, "/latest/kind"),
                    text(job, "/latest/target_id"),
                    if self.stale(job, now) { "  STALE" } else { "" }
                ))
            })
            .collect();
        let title = if self.jobs.is_empty() {
            "Jobs: none"
        } else {
            "Jobs"
        };
        let mut selection = ListState::default().with_selected(Some(self.selected));
        frame.render_stateful_widget(
            List::new(items)
                .block(Block::bordered().title(title))
                .highlight_symbol(if self.on_controls { "  " } else { "> " })
                .highlight_style(marked),
            list,
            &mut selection,
        );
        if let Some(job) = self.job() {
            frame.render_widget(
                Paragraph::new(self.detail(job, now)).wrap(Wrap { trim: false }),
                detail,
            );
        }

        // The controls share one line. The focused one is bracketed, not only highlighted.
        let buttons: Vec<String> = offered
            .iter()
            .enumerate()
            .map(|(i, a)| {
                if self.on_controls && i == self.action {
                    format!("[{}]", a.label())
                } else {
                    format!(" {} ", a.label())
                }
            })
            .collect();
        let buttons = if self.confirming {
            "Cancel this job? Enter confirms, Esc keeps it.".to_owned()
        } else {
            buttons.join(" ")
        };
        frame.render_widget(Paragraph::new(buttons), controls);

        let connection = match (&self.lost, self.ended) {
            (_, true) => "Session ended. Press q.".to_owned(),
            (Some(why), _) => format!("Disconnected, showing the last answer: {why}"),
            (None, _) => "Live".to_owned(),
        };
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(format!("{connection} {}", self.notice)),
                Line::from("Up/Down select  Tab controls  Enter  Esc back  q quit"),
            ]),
            status,
        );
    }
}

/// Runs the view until the user quits. The terminal is restored on every way out.
pub fn run(service: &mut dyn Service) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, service);
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, service: &mut dyn Service) -> io::Result<()> {
    let terminate = termination_flag();
    let mut view = Dashboard::default();
    let mut next = Instant::now();
    let mut retries = 0;
    while !view.quit && !terminate.load(Ordering::Relaxed) {
        let now = Instant::now();
        // shortcut: calls block the view, move them to a thread if a server is ever slow to answer.
        if !view.ended && now >= next {
            match service.jobs() {
                Ok(jobs) => {
                    view.show(jobs, now);
                    retries = 0;
                    next = now + REFRESH;
                }
                Err(failure) => {
                    view.failed(failure);
                    next = now + Duration::from_secs(RETRY_SECONDS[retries.min(4)]);
                    retries += 1;
                }
            }
        }
        terminal.draw(|f| view.draw(f, now))?;
        if event::poll(Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            view.notice.clear();
            if let Some((job, action)) = view.key(key) {
                match service.control(&job, action) {
                    Ok(()) => view.notice = format!("{} accepted.", action.label()),
                    Err(failure) => view.failed(failure),
                }
                next = Instant::now();
            }
        }
    }
    Ok(())
}
