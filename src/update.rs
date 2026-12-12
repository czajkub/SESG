use crossterm::event::KeyEventKind;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::App;

pub fn update(app: &mut App, key_event: KeyEvent) {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') => app.quit(),
        KeyCode::Char('c') | KeyCode::Char('C') if key_event.modifiers == KeyModifiers::CONTROL => {
            app.quit()
        }
        KeyCode::Char('c') => { let _ = app.copy_to_clipboard(); },
        KeyCode::Char('a') => app.scroll_aspect(),
        KeyCode::Char('t') => app.scroll_time(),
        KeyCode::Char('i') => app.switch_sentence_type(),
        KeyCode::Char('s') => app.scroll_subject(),
        KeyCode::Char('o') => app.scroll_object(),
        KeyCode::Char('n') => app.switch_negative(),
        KeyCode::Char('m') => app.scroll_mood(),
        KeyCode::Char('j') => app.scroll_adjective_options(),
        KeyCode::Char('r') => app.switch_article(),
        KeyCode::Char('v') => app.switch_voice(),
        KeyCode::Enter if key_event.kind == KeyEventKind::Press => app.generate_sentence(),
        KeyCode::Up => app.sentence_state.select_previous(),
        KeyCode::Down => app.sentence_state.select_next(),
        _ => {}
    };
}