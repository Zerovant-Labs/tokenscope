//! R3 B2: the keyboard and resize behaviour of the runtime record view.

use ratatui::{
    Terminal,
    backend::TestBackend,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use tokenscope_tui::r3::runtime::{Page, Viewer};

fn screen(view: &Viewer, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|f| view.draw(f)).unwrap();
    let cells = terminal.backend().buffer().content();
    cells.iter().map(|c| c.symbol()).collect()
}

fn press(view: &mut Viewer, code: KeyCode) {
    view.key(KeyEvent::new(code, KeyModifiers::NONE));
}

fn viewer() -> Viewer {
    let page = |title: &str, lines: usize| Page {
        title: title.to_owned(),
        lines: (0..lines).map(|n| format!("{title} line {n}.")).collect(),
    };
    Viewer::new(vec![page("Comparison", 30), page("left.json", 2)])
}

#[test]
fn pages_and_scrolls_from_the_keyboard_at_any_size() {
    let mut view = viewer();
    assert!(screen(&view, 80, 10).contains("1/2 Comparison"));
    press(&mut view, KeyCode::End);
    assert!(screen(&view, 80, 10).contains("Comparison line 29."));
    press(&mut view, KeyCode::Down);
    assert!(screen(&view, 80, 10).contains("Comparison line 29."));
    press(&mut view, KeyCode::Tab);
    assert!(screen(&view, 80, 10).contains("left.json line 0."));
    press(&mut view, KeyCode::Right);
    assert!(screen(&view, 80, 10).contains("Comparison line 0."));
    press(&mut view, KeyCode::Left);
    assert!(screen(&view, 80, 10).contains("2/2 left.json"));
    for (width, height) in [(0, 0), (1, 1), (12, 3), (200, 60)] {
        screen(&view, width, height);
    }
    assert!(!view.quit);
    press(&mut view, KeyCode::Esc);
    assert!(view.quit);
}

#[test]
fn an_empty_view_takes_keys_and_quits() {
    let mut view = Viewer::new(Vec::new());
    for code in [
        KeyCode::Tab,
        KeyCode::Down,
        KeyCode::End,
        KeyCode::Char('q'),
    ] {
        press(&mut view, code);
    }
    screen(&view, 20, 5);
    assert!(view.quit);
}
