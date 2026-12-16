//! Glue between the pure [`App`] and the outside world: terminal loop, side effects, snapshots.

use std::{
    fs, io,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, TryRecvError},
    },
    time::{Duration, Instant},
};

use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{self, Event, KeyEventKind},
};
use tokenscope_core::{
    Engine,
    corpus::{Corpus, replay_case},
    read_document,
};
use tokenscope_model::trace::evidence_sha256;
use tokenscope_report::write_artifacts;

use crate::{
    app::{App, CaseMetadata, CaseOutcome, Command, Options, READ_ONLY, Screen},
    runner::{RunEvent, build_engine, spawn_cancellable},
    ui,
};

fn engine(opts: &Options) -> Engine {
    build_engine(opts.program_dir.as_deref(), opts.extended)
}

fn start(app: &App) -> Receiver<RunEvent> {
    let opts = &app.opts;
    spawn_cancellable(
        opts.target.clone(),
        opts.seed,
        opts.count,
        opts.suite,
        opts.extended,
        opts.program_dir.clone(),
        Arc::clone(&app.cancel),
    )
}

/// A flag that Ctrl-C (SIGINT) sets, for cooperative cancellation of a command running outside
/// the terminal UI. A second Ctrl-C exits at once with status 130, so a stuck process can still
/// be stopped. Elsewhere than unix the flag is never set and Ctrl-C keeps its default behavior.
pub fn interrupt_flag() -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        // Order matters: the exit is armed only once the flag is already set. A registration
        // failure only means Ctrl-C keeps its default behavior.
        let _ = signal_hook::flag::register_conditional_shutdown(
            signal_hook::consts::SIGINT,
            130,
            Arc::clone(&flag),
        );
        let _ = signal_hook::flag::register(signal_hook::consts::SIGINT, Arc::clone(&flag));
    }
    flag
}

/// Load the corpus directory into the app (errors are shown in the status line). Also records
/// what identifies each case. Reads the case files only: no spec is loaded and nothing runs.
pub fn load_corpus(app: &mut App) {
    match Corpus::open(app.opts.corpus_dir.clone()).list() {
        Ok(cases) => {
            let engine = engine(&app.opts);
            app.corpus_meta = cases
                .iter()
                .map(|case| {
                    let path = app.opts.corpus_dir.join(format!("{}.json", case.id));
                    let metadata = CaseMetadata {
                        sha256: read_document(&path)
                            .ok()
                            .map(|text| evidence_sha256(text.as_bytes())),
                        has_adapter: engine.resolve_adapter(&case.scenario.target).is_some(),
                        spec_present: case
                            .target_spec
                            .as_ref()
                            .map(|spec| Path::new(spec).is_file()),
                        path,
                    };
                    (case.id.clone(), metadata)
                })
                .collect();
            app.corpus_cases = cases;
        }
        Err(e) => app.status = format!("corpus: {e}"),
    }
}

/// Create the campaign's export directory, and only if nothing is there yet. An export never
/// overwrites: the existing entry may be an earlier export or a campaign file someone imported.
/// Creating the directory claims it atomically, so a file or link of that name also refuses.
fn claim_export_dir(out_dir: &Path, campaign_id: &str) -> Result<(), String> {
    let dir = out_dir.join(campaign_id);
    fs::create_dir_all(out_dir)
        .and_then(|()| fs::create_dir(&dir))
        .map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                format!(
                    "export refused: {} already exists; nothing was overwritten",
                    dir.display()
                )
            } else {
                format!("export failed: {error}")
            }
        })
}

/// Carry out a side effect requested by the UI. Returns a new event stream for [`Command::Rerun`].
pub fn execute(app: &mut App, cmd: Command) -> Option<Receiver<RunEvent>> {
    // A saved view never runs, exports or replays, even if a command were queued.
    if app.is_read_only() {
        app.status = READ_ONLY.into();
        return None;
    }
    match cmd {
        Command::Rerun => {
            app.reset_run();
            Some(start(app))
        }
        Command::Cancel => {
            app.cancel.store(true, Ordering::Relaxed);
            None
        }
        Command::Export => {
            if let Some(c) = &app.campaign {
                match claim_export_dir(&app.opts.out_dir, &c.id).and_then(|()| {
                    write_artifacts(c, &app.opts.out_dir).map_err(|e| format!("export failed: {e}"))
                }) {
                    Ok(a) => {
                        app.status = format!("exported to {}", a.dir.display());
                        app.artifacts = Some(a);
                    }
                    Err(message) => app.status = message,
                }
            }
            None
        }
        Command::ReplayCase(id) => {
            if let Some(case) = app.corpus_cases.iter().find(|c| c.id == id).cloned() {
                let r = replay_case(&engine(&app.opts), &case);
                app.status = format!("replayed {id}: {}", if r.ok { "PASS" } else { "FAIL" });
                app.corpus_results.insert(
                    id,
                    CaseOutcome {
                        ok: r.ok,
                        actual: r.actual,
                    },
                );
            }
            None
        }
    }
}

fn drain(app: &mut App, rx: &Receiver<RunEvent>) {
    loop {
        match rx.try_recv() {
            Ok(ev) => app.apply(ev),
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                if app.running {
                    app.running = false;
                    app.status = "runner stopped unexpectedly".into();
                }
                break;
            }
        }
    }
}

/// Render `app` at `width` x `height` into plain text (used for tests and `--snapshot`).
pub fn render_to_string(app: &App, width: u16, height: u16) -> String {
    // TestBackend's error type is `Infallible`, so these irrefutable patterns cannot fail.
    let Ok(mut terminal) = Terminal::new(TestBackend::new(width, height));
    let Ok(_) = terminal.draw(|f| ui::draw(f, app));
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..height {
        let mut line = String::new();
        for x in 0..width {
            line.push_str(buf[(x, y)].symbol());
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

/// Run the campaign to completion without a terminal and render one screen.
pub fn snapshot(opts: Options, screen: Screen, width: u16, height: u16) -> String {
    let mut app = App::new(opts);
    load_corpus(&mut app);
    let rx = start(&app);
    let t0 = Instant::now();
    while app.running {
        match rx.recv() {
            Ok(ev) => app.apply(ev),
            Err(_) => {
                app.running = false;
                app.status = "runner stopped unexpectedly".into();
            }
        }
    }
    app.elapsed = t0.elapsed();
    app.screen = screen;
    render_to_string(&app, width, height)
}

/// Render one screen of a saved campaign. Nothing runs and no corpus is read.
pub fn snapshot_saved(mut app: App, screen: Screen, width: u16, height: u16) -> String {
    app.screen = screen;
    render_to_string(&app, width, height)
}

/// Run the interactive TUI until the user quits. The terminal is always restored, including on
/// panic (ratatui installs a restoring panic hook) and on I/O errors.
pub fn run_interactive(opts: Options) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, opts);
    ratatui::restore();
    result
}

/// Show a saved campaign until the user quits. No campaign worker is started, and the same
/// terminal restoration applies as for a live session.
pub fn run_interactive_saved(app: App) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, app, None);
    ratatui::restore();
    result
}

fn event_loop(terminal: &mut ratatui::DefaultTerminal, opts: Options) -> io::Result<()> {
    let mut app = App::new(opts);
    load_corpus(&mut app);
    let rx = start(&app);
    run_loop(terminal, app, Some(rx))
}

/// The terminal loop. `rx` is the live campaign's event stream, absent for a saved view.
fn run_loop(
    terminal: &mut ratatui::DefaultTerminal,
    mut app: App,
    mut rx: Option<Receiver<RunEvent>>,
) -> io::Result<()> {
    let terminate = termination_flag();
    let mut t0 = Instant::now();
    #[cfg(feature = "fault-injection")]
    let mut frames = 0u32;
    loop {
        if terminate.load(Ordering::Relaxed) {
            return Ok(()); // SIGTERM/SIGHUP: leave the loop so the terminal is restored
        }
        if let Some(rx) = &rx {
            drain(&mut app, rx);
        }
        if app.running {
            app.elapsed = t0.elapsed();
        }
        terminal.draw(|f| ui::draw(f, &app))?;
        #[cfg(feature = "fault-injection")]
        {
            frames += 1;
            inject_fault(frames)?;
        }
        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => app.handle_key(k),
                // Resizes need no handling: the next draw lays out for the new size.
                _ => {}
            }
        }
        if let Some(cmd) = app.pending.take() {
            let rerun = matches!(cmd, Command::Rerun);
            if let Some(new_rx) = execute(&mut app, cmd) {
                rx = Some(new_rx);
            }
            if rerun {
                t0 = Instant::now();
            }
        }
        if app.should_quit {
            app.cancel.store(true, Ordering::Relaxed);
            return Ok(());
        }
    }
}

/// Test-only fault injection (feature `fault-injection`): fail on the third frame.
#[cfg(feature = "fault-injection")]
fn inject_fault(frames: u32) -> io::Result<()> {
    match std::env::var("TOKENSCOPE_TUI_FAULT").as_deref() {
        Ok("panic") if frames == 3 => panic!("injected panic"),
        Ok("error") if frames == 3 => Err(io::Error::other("injected error")),
        _ => Ok(()),
    }
}

/// A flag set when the process receives SIGTERM or SIGHUP (unix only). Registering uses
/// `signal-hook`'s safe API; the TUI polls the flag every 50 ms.
fn termination_flag() -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for signal in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGHUP] {
        // A registration failure only means the signal keeps its default behavior.
        let _ = signal_hook::flag::register(signal, Arc::clone(&flag));
    }
    flag
}
