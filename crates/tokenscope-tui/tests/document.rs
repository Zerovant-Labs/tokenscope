//! The assessment view is read-only and its keys only change the page or the scroll.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use tokenscope_tui::{App, DocumentPage, Screen, snapshot_saved};

fn app() -> App {
    let page = |n: &str, t: &str| DocumentPage {
        name: n.into(),
        text: t.into(),
    };
    App::from_documents(
        "test".into(),
        vec![
            page("One", "first\u{1b}[31m page"),
            page("Two", "second page"),
        ],
    )
}

fn key(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

#[test]
fn pages_change_by_key_and_scroll_resets() {
    let mut a = app();
    assert!(a.is_read_only());
    key(&mut a, KeyCode::Down);
    assert_eq!(a.scroll, 1);
    key(&mut a, KeyCode::Tab);
    assert_eq!(a.document.as_ref().unwrap().page, 1);
    assert_eq!(a.scroll, 0);
    key(&mut a, KeyCode::Char('1'));
    assert_eq!(a.document.as_ref().unwrap().page, 0);
    key(&mut a, KeyCode::Char('9'));
    assert_eq!(a.document.as_ref().unwrap().page, 0);
    key(&mut a, KeyCode::BackTab);
    assert_eq!(a.document.as_ref().unwrap().page, 1);
}

#[test]
fn nothing_runs_exports_or_replays() {
    let mut a = app();
    for c in ['r', 'e', 'p', 'x', 't', 'c'] {
        key(&mut a, KeyCode::Char(c));
    }
    assert!(a.pending.is_none());
    assert!(!a.running);
    assert!(!a.should_quit);
    key(&mut a, KeyCode::Char('q'));
    assert!(a.should_quit);
}

#[test]
fn control_characters_in_a_page_are_escaped() {
    let page = snapshot_saved(app(), Screen::Dashboard, 80, 12);
    assert!(!page.contains('\u{1b}'));
    assert!(page.contains("\\x1b"));
}
