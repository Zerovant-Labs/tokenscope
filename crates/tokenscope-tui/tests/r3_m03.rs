//! R3 M03: the job view, driven by keys over synthetic snapshots and drawn into a test terminal.

use std::time::{Duration, Instant};

use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use serde_json::{Value, json};
use tokenscope_tui::r3::dashboard::{Action, Dashboard, Failure};

fn job(id: &str, state: &str, controls: &[&str]) -> Value {
    json!({
        "latest": {"job_id": id, "kind": "campaign", "target_id": "demo-escrow-corrected",
            "attempt": 1, "state": state, "stage": "execution", "elapsed_ms": "2500",
            "message": null, "error": null,
            "metrics": [{"name": "cases", "value": "3", "total": "40"},
                {"name": "findings", "value": null, "total": null}]},
        "controls": controls, "checkpoint": null, "result": null, "partial": false,
    })
}

fn screen(view: &Dashboard, width: u16, height: u16, now: Instant) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| view.draw(f, now)).unwrap();
    let cells = terminal.backend().buffer().content();
    cells
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

fn press(view: &mut Dashboard, code: KeyCode) -> Option<(Value, Action)> {
    view.key(KeyEvent::new(code, KeyModifiers::NONE))
}

#[test]
fn cancel_needs_a_confirmation_and_only_offered_controls_exist() {
    let now = Instant::now();
    let mut view = Dashboard::default();
    view.show(
        vec![
            job("aaaaaaaa-1", "running", &["cancel", "checkpoint"]),
            job("bbbbbbbb-2", "completed", &[]),
        ],
        now,
    );
    let text = screen(&view, 100, 30, now);
    for part in [
        "aaaaaaaa",
        "bbbbbbbb",
        "cases: 3 of 40",
        "findings: unavailable",
        "elapsed 2.5s",
        "Pause at checkpoint",
    ] {
        assert!(text.contains(part), "{part} missing:\n{text}");
    }
    assert!(!text.contains("Resume job"));

    press(&mut view, KeyCode::Tab);
    assert!(screen(&view, 100, 30, now).contains("[Cancel job]"));
    assert_eq!(press(&mut view, KeyCode::Enter), None);
    assert!(screen(&view, 100, 30, now).contains("Cancel this job?"));
    assert_eq!(press(&mut view, KeyCode::Esc), None);
    press(&mut view, KeyCode::Enter);
    let (sent, action) = press(&mut view, KeyCode::Enter).unwrap();
    assert_eq!(
        (sent["latest"]["job_id"].as_str(), action),
        (Some("aaaaaaaa-1"), Action::Cancel)
    );
    press(&mut view, KeyCode::Right);
    press(&mut view, KeyCode::Right);
    assert_eq!(press(&mut view, KeyCode::Enter).unwrap().1, Action::Pause);

    // An ended job has no control, so neither Tab nor Enter reaches one.
    press(&mut view, KeyCode::Esc);
    press(&mut view, KeyCode::Down);
    press(&mut view, KeyCode::Tab);
    assert_eq!(press(&mut view, KeyCode::Enter), None);
    assert!(!screen(&view, 100, 30, now).contains("Cancel job"));
    press(&mut view, KeyCode::Char('q'));
    assert!(view.quit);
}

#[test]
fn a_pending_confirmation_never_moves_to_another_job() {
    let now = Instant::now();
    let mut view = Dashboard::default();
    view.show(vec![job("aaaaaaaa-1", "running", &["cancel"])], now);
    press(&mut view, KeyCode::Tab);
    press(&mut view, KeyCode::Enter);
    view.show(vec![job("bbbbbbbb-2", "running", &["cancel"])], now);
    assert_eq!(press(&mut view, KeyCode::Enter), None);
    assert!(screen(&view, 100, 30, now).contains("Cancel this job?"));
}

#[test]
fn the_selection_follows_its_job_and_the_connection_is_not_a_state() {
    let now = Instant::now();
    let mut view = Dashboard::default();
    let old = job("aaaaaaaa-1", "running", &["cancel"]);
    view.show(vec![old.clone()], now);
    let newer = job("cccccccc-3", "queued", &["cancel"]);
    view.show(vec![newer, old.clone()], now);
    assert!(screen(&view, 100, 30, now).contains("> aaaaaaaa"));

    let later = now + Duration::from_secs(15);
    let stale = screen(&view, 100, 30, later);
    assert!(stale.contains("State running STALE"), "{stale}");

    view.failed(Failure::Unreachable("refused".into()));
    let lost = screen(&view, 100, 30, now);
    assert!(lost.contains("Disconnected, showing the last answer") && lost.contains("running"));
    view.show(vec![old], later);
    assert!(screen(&view, 100, 30, later).contains("Live"));

    view.failed(Failure::Ended("session missing or expired".into()));
    let ended = screen(&view, 100, 30, later);
    assert!(ended.contains("Session ended") && !ended.contains("aaaaaaaa"));
}

#[test]
fn a_result_is_a_reference_and_every_size_draws() {
    let now = Instant::now();
    let mut view = Dashboard::default();
    let mut done = job("aaaaaaaa-1", "failed", &[]);
    done["partial"] = json!(true);
    done["latest"]["error"] =
        json!({"code": "incomplete-evidence", "message": "One case is missing."});
    done["result"] =
        json!({"format": "tokenscope.campaign", "digest": "ab".repeat(32), "size_bytes": "9"});
    view.show(vec![done], now);
    let text = screen(&view, 120, 30, now);
    assert!(text.contains("State failed (partial)"), "{text}");
    assert!(text.contains("Error incomplete-evidence: One case is missing."));
    assert!(text.contains("no route that returns the result"));
    for (width, height) in [(1, 1), (10, 3), (20, 8), (200, 60)] {
        screen(&view, width, height, now);
        screen(&Dashboard::default(), width, height, now);
    }
}
