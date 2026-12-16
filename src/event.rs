//! Terminal and keyboard event polling mapped to application actions.
//!
//! # Keymap Contract
//! - `Enter`: [`Action::Evaluate`]
//! - `Up` / `Down`: [`Action::HistoryPrev`] / [`Action::HistoryNext`]
//! - `F1` / `?` / `Ctrl+H`: [`Action::ToggleHelp`]
//! - `F2` / `Ctrl+D`: [`Action::ToggleAngleMode`]
//! - `Alt+C`: [`Action::ClearHistory`]
//! - `Ctrl+L` / `Ctrl+U`: [`Action::Clear`]
//! - `Ctrl+W`: [`Action::DeleteWordBack`]
//! - `Ctrl+A` / `Home`, `Ctrl+E` / `End`: [`Action::MoveHome`] / [`Action::MoveEnd`]
//! - `Esc`: [`Action::CloseOrQuit`] (closes modal if open, otherwise quits)
//! - `Ctrl+C` / `Ctrl+Q`: [`Action::Quit`]
//! - Printable chars (without `Ctrl`/`Alt`): [`Action::InsertChar`]

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// High-level user intent derived from raw terminal events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    InsertChar(char),
    Backspace,
    Delete,
    DeleteWordBack,
    MoveLeft,
    MoveRight,
    MoveHome,
    MoveEnd,
    HistoryPrev,
    HistoryNext,
    ClearHistory,
    Evaluate,
    ToggleAngleMode,
    ToggleHelp,
    Clear,
    CloseOrQuit,
    Quit,
    None,
}

/// Polls terminal events for up to `timeout` and translates them into an [`Action`].
pub fn poll_action(timeout: Duration) -> io::Result<Action> {
    if !event::poll(timeout)? {
        return Ok(Action::None);
    }

    match event::read()? {
        Event::Key(key) => Ok(map_key_event(key)),
        _ => Ok(Action::None),
    }
}

/// Maps a Crossterm [`KeyEvent`] into an [`Action`].
pub fn map_key_event(key: KeyEvent) -> Action {
    // Ignore key-release events emitted by terminals supporting the kitty keyboard protocol.
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return Action::None;
    }

    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);

    match key.code {
        KeyCode::Esc => Action::CloseOrQuit,
        KeyCode::Char('c') | KeyCode::Char('q') if ctrl => Action::Quit,
        KeyCode::Char('h') if ctrl => Action::ToggleHelp,
        KeyCode::F(1) => Action::ToggleHelp,
        KeyCode::Char('?') if !ctrl && !alt => Action::ToggleHelp,
        KeyCode::Char('c') if alt && !ctrl => Action::ClearHistory,
        KeyCode::Char('l') | KeyCode::Char('u') if ctrl => Action::Clear,
        KeyCode::Char('w') if ctrl => Action::DeleteWordBack,
        KeyCode::Char('a') if ctrl => Action::MoveHome,
        KeyCode::Char('e') if ctrl => Action::MoveEnd,
        KeyCode::Char('d') if ctrl => Action::ToggleAngleMode,
        KeyCode::F(2) => Action::ToggleAngleMode,
        KeyCode::Up => Action::HistoryPrev,
        KeyCode::Down => Action::HistoryNext,
        KeyCode::Enter => Action::Evaluate,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::Delete => Action::Delete,
        KeyCode::Left => Action::MoveLeft,
        KeyCode::Right => Action::MoveRight,
        KeyCode::Home => Action::MoveHome,
        KeyCode::End => Action::MoveEnd,
        KeyCode::Char(c) if !ctrl && !alt => Action::InsertChar(c),
        _ => Action::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_quit_and_modal_keys() {
        let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        assert_eq!(map_key_event(esc), Action::CloseOrQuit);

        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(map_key_event(ctrl_c), Action::Quit);

        let f1 = KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE);
        assert_eq!(map_key_event(f1), Action::ToggleHelp);

        let qmark = KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE);
        assert_eq!(map_key_event(qmark), Action::ToggleHelp);
    }

    #[test]
    fn maps_editing_angle_mode_and_history_keys() {
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)),
            Action::ToggleAngleMode
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL)),
            Action::ToggleAngleMode
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL)),
            Action::MoveHome
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL)),
            Action::MoveEnd
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL)),
            Action::DeleteWordBack
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
            Action::HistoryPrev
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
            Action::HistoryNext
        );
        assert_eq!(
            map_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT)),
            Action::ClearHistory
        );
    }

    #[test]
    fn maps_character_and_enter_keys() {
        let ch = KeyEvent::new(KeyCode::Char('5'), KeyModifiers::NONE);
        assert_eq!(map_key_event(ch), Action::InsertChar('5'));

        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(map_key_event(enter), Action::Evaluate);
    }
}
