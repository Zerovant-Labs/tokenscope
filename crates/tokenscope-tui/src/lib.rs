//! Interactive terminal UI over real engine state.
//!
//! Structure: [`app`] is pure state and key handling, [`runner`] executes campaigns on a worker
//! thread, [`ui`] renders, and [`driver`] connects them to a terminal. The CLI never depends on
//! this crate for its own commands except `tokenscope tui`. A saved campaign can be displayed
//! read-only with [`App::from_saved`]: that path starts no campaign worker and ignores every key
//! that would run, export or replay.

pub mod analysis;
pub mod app;
pub mod driver;
pub mod r3;
pub mod runner;
pub mod ui;

pub use app::{App, Command, DocumentPage, DocumentView, Options, Screen};
pub use driver::{
    render_to_string, run_interactive, run_interactive_saved, snapshot, snapshot_saved,
};
