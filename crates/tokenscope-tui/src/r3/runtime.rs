//! The pages of `tokenscope runtime ui` (R3 B2).
//!
//! The CLI reads and checks the records and hands over the same lines it prints, so both surfaces
//! say the same. This view only pages through them and starts nothing.

use std::{io, sync::atomic::Ordering, time::Duration};

use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    text::Line,
    widgets::{Block, Paragraph, Wrap},
};

use crate::driver::termination_flag;

const PAGE_ROWS: usize = 10;

/// One titled page of text.
#[derive(Debug, Clone)]
pub struct Page {
    /// Shown above the text.
    pub title: String,
    /// The text, one entry per line.
    pub lines: Vec<String>,
}

/// State of the view.
#[derive(Default)]
pub struct Viewer {
    pages: Vec<Page>,
    page: usize,
    /// First line shown.
    scroll: usize,
    /// The user asked to leave.
    pub quit: bool,
}

impl Viewer {
    /// Starts on the first page.
    pub fn new(pages: Vec<Page>) -> Self {
        Self {
            pages,
            ..Self::default()
        }
    }

    /// Handles one key.
    pub fn key(&mut self, key: KeyEvent) {
        let count = self.pages.len().max(1);
        let last = self
            .pages
            .get(self.page)
            .map_or(0, |p| p.lines.len().saturating_sub(1));
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Tab | KeyCode::Right => {
                self.page = (self.page + 1) % count;
                self.scroll = 0;
            }
            KeyCode::BackTab | KeyCode::Left => {
                self.page = (self.page + count - 1) % count;
                self.scroll = 0;
            }
            KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down => self.scroll = (self.scroll + 1).min(last),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(PAGE_ROWS),
            KeyCode::PageDown => self.scroll = (self.scroll + PAGE_ROWS).min(last),
            KeyCode::Home => self.scroll = 0,
            KeyCode::End => self.scroll = last,
            _ => {}
        }
    }

    /// Draws the view. Every size is safe: long lines wrap and the rest is reached by scrolling.
    pub fn draw(&self, frame: &mut Frame) {
        let [body, help] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
        if let Some(page) = self.pages.get(self.page) {
            let lines: Vec<Line> = page
                .lines
                .iter()
                .skip(self.scroll)
                .map(|l| Line::from(l.as_str()))
                .collect();
            let title = format!("{}/{} {}", self.page + 1, self.pages.len(), page.title);
            frame.render_widget(
                Paragraph::new(lines)
                    .wrap(Wrap { trim: false })
                    .block(Block::bordered().title(title)),
                body,
            );
        }
        frame.render_widget(
            Paragraph::new("Tab/Left/Right page  Up/Down PgUp/PgDn Home/End scroll  q quit"),
            help,
        );
    }
}

/// Runs the view until the user quits. The terminal is restored on every way out.
pub fn run(pages: Vec<Page>) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, Viewer::new(pages));
    ratatui::restore();
    result
}

fn run_loop(terminal: &mut ratatui::DefaultTerminal, mut view: Viewer) -> io::Result<()> {
    let terminate = termination_flag();
    while !view.quit && !terminate.load(Ordering::Relaxed) {
        terminal.draw(|f| view.draw(f))?;
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            view.key(key);
        }
    }
    Ok(())
}
