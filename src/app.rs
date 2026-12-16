//! Application state and state-transition logic.
//!
//! # Invariants
//! - `App::cursor` is always a byte index `<= self.input.len()` positioned on a
//!   valid UTF-8 character boundary.
//! - `App::history_cursor`, when `Some(idx)`, is always `< self.history.entries().len()`.
//! - This module is decoupled from terminal rendering (`ratatui`), raw event
//!   codes (`crossterm`), and filesystem I/O (`storage`).

use crate::calculator::{self, AngleMode, CalcContext};
use crate::event::Action;
use crate::history::History;

/// Holds the mutable state of the calculator TUI.
#[derive(Debug, Default)]
pub struct App {
    /// Current expression text in the input bar.
    pub input: String,
    /// Byte offset of the cursor inside `input` (always aligned to a UTF-8 char boundary).
    pub cursor: usize,
    /// Active trigonometric angle mode (`RAD` or `DEG`).
    pub angle_mode: AngleMode,
    /// Most recent successful calculation `(numeric_value, formatted_text)` bound to `ans`.
    pub last_answer: Option<(f64, String)>,
    /// Most recent formatted calculation result shown in the output pane.
    pub result: Option<String>,
    /// Most recent calculation error or non-fatal status message.
    pub error: Option<String>,
    /// In-memory history of successful calculations.
    pub history: History,
    /// Selected index in `history.entries()` while browsing with Up/Down arrows.
    pub history_cursor: Option<usize>,
    /// Unsubmitted input saved before entering history navigation.
    draft_input: String,
    /// Controls visibility of the F1 / `?` help modal.
    pub show_help: bool,
    /// Signals the main loop to exit cleanly.
    pub should_quit: bool,
}

impl App {
    /// Creates a new [`App`] with empty input, empty history, and default `RAD` mode.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an [`App`] pre-populated with previously persisted [`History`].
    pub fn with_history(history: History) -> Self {
        Self::with_state(AngleMode::default(), history)
    }

    /// Creates an [`App`] pre-populated with persisted [`AngleMode`] and [`History`].
    pub fn with_state(angle_mode: AngleMode, history: History) -> Self {
        Self {
            angle_mode,
            history,
            ..Self::default()
        }
    }

    /// Applies a single [`Action`] to mutate application state.
    pub fn handle_action(&mut self, action: Action) {
        if self.show_help {
            match action {
                Action::ToggleHelp | Action::CloseOrQuit => self.show_help = false,
                Action::Quit => self.should_quit = true,
                _ => {}
            }
            return;
        }

        match action {
            Action::InsertChar(c) => self.insert_char(c),
            Action::Backspace => self.backspace(),
            Action::Delete => self.delete_at_cursor(),
            Action::DeleteWordBack => self.delete_word_back(),
            Action::MoveLeft => self.move_left(),
            Action::MoveRight => self.move_right(),
            Action::MoveHome => self.cursor = 0,
            Action::MoveEnd => self.cursor = self.input.len(),
            Action::HistoryPrev => self.history_prev(),
            Action::HistoryNext => self.history_next(),
            Action::ClearHistory => self.clear_history(),
            Action::Evaluate => self.evaluate(),
            Action::ToggleAngleMode => self.angle_mode = self.angle_mode.toggled(),
            Action::ToggleHelp => self.show_help = true,
            Action::Clear => self.clear(),
            Action::CloseOrQuit | Action::Quit => self.should_quit = true,
            Action::None => {}
        }
    }

    /// Returns the visual character offset (number of Unicode scalar values before `cursor`).
    pub fn cursor_char_index(&self) -> usize {
        self.input[..self.cursor].chars().count()
    }

    /// Returns the formatted `ans` string if a previous calculation succeeded.
    pub fn last_answer_label(&self) -> Option<&str> {
        self.last_answer.as_ref().map(|(_, text)| text.as_str())
    }

    fn insert_char(&mut self, c: char) {
        self.input.insert(self.cursor, c);
        self.cursor += c.len_utf8();
        self.reset_history_browsing();
        self.error = None;
    }

    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        // Find the start byte index of the character immediately preceding `cursor`.
        if let Some((prev_idx, _)) = self.input[..self.cursor].char_indices().next_back() {
            self.input.remove(prev_idx);
            self.cursor = prev_idx;
            self.reset_history_browsing();
            self.error = None;
        }
    }

    fn delete_at_cursor(&mut self) {
        if self.cursor >= self.input.len() {
            return;
        }
        self.input.remove(self.cursor);
        self.reset_history_browsing();
        self.error = None;
    }

    fn delete_word_back(&mut self) {
        if self.cursor == 0 {
            return;
        }

        // First skip trailing whitespace before cursor, then delete back to the
        // next whitespace/delimiter boundary (or at least one character).
        let prefix = &self.input[..self.cursor];
        let mut new_cursor = prefix.trim_end().len();
        if new_cursor > 0 {
            let trimmed = &prefix[..new_cursor];
            let stop_at = trimmed
                .char_indices()
                .rev()
                .find(|(_, ch)| ch.is_whitespace() || matches!(ch, '+' | '-' | '*' | '/' | '(' | ','))
                .map(|(idx, ch)| {
                    if idx + ch.len_utf8() == new_cursor {
                        idx
                    } else {
                        idx + ch.len_utf8()
                    }
                })
                .unwrap_or(0);
            new_cursor = stop_at;
        }

        self.input.drain(new_cursor..self.cursor);
        self.cursor = new_cursor;
        self.reset_history_browsing();
        self.error = None;
    }

    fn move_left(&mut self) {
        if self.cursor == 0 {
            return;
        }
        if let Some((prev_idx, _)) = self.input[..self.cursor].char_indices().next_back() {
            self.cursor = prev_idx;
        }
    }

    fn move_right(&mut self) {
        if self.cursor >= self.input.len() {
            return;
        }
        if let Some(ch) = self.input[self.cursor..].chars().next() {
            self.cursor += ch.len_utf8();
        }
    }

    fn history_prev(&mut self) {
        let len = self.history.entries().len();
        if len == 0 {
            return;
        }

        let next_idx = match self.history_cursor {
            None => {
                self.draft_input = self.input.clone();
                len - 1
            }
            Some(0) => 0,
            Some(idx) => idx - 1,
        };

        self.history_cursor = Some(next_idx);
        self.apply_history_entry(next_idx);
    }

    fn history_next(&mut self) {
        let len = self.history.entries().len();
        let Some(idx) = self.history_cursor else {
            return;
        };

        if idx + 1 < len {
            let next_idx = idx + 1;
            self.history_cursor = Some(next_idx);
            self.apply_history_entry(next_idx);
        } else {
            self.history_cursor = None;
            self.input = std::mem::take(&mut self.draft_input);
            self.cursor = self.input.len();
            self.error = None;
        }
    }

    fn apply_history_entry(&mut self, idx: usize) {
        if let Some(entry) = self.history.entries().get(idx) {
            self.input = entry.expression.clone();
            self.cursor = self.input.len();
            self.error = None;
        }
    }

    fn clear_history(&mut self) {
        self.history.clear();
        self.reset_history_browsing();
    }

    fn reset_history_browsing(&mut self) {
        self.history_cursor = None;
        self.draft_input.clear();
    }

    fn evaluate(&mut self) {
        let ctx = CalcContext {
            angle_mode: self.angle_mode,
            last_answer: self.last_answer.as_ref().map(|(val, _)| *val),
        };

        match calculator::evaluate_with(&self.input, &ctx) {
            Ok(output) => {
                self.history.push(self.input.trim(), &output.formatted);
                self.last_answer = Some((output.value, output.formatted.clone()));
                self.result = Some(output.formatted);
                self.error = None;
                self.reset_history_browsing();
            }
            Err(err) => {
                self.error = Some(err.to_string());
            }
        }
    }

    fn clear(&mut self) {
        self.input.clear();
        self.cursor = 0;
        self.result = None;
        self.error = None;
        self.reset_history_browsing();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_text(app: &mut App, text: &str) {
        for ch in text.chars() {
            app.handle_action(Action::InsertChar(ch));
        }
    }

    #[test]
    fn edits_utf8_input_and_evaluates() {
        let mut app = App::new();
        type_text(&mut app, "2 × 3");
        assert_eq!(app.cursor_char_index(), 5);

        app.handle_action(Action::Evaluate);
        assert_eq!(app.result.as_deref(), Some("6"));
        assert_eq!(app.last_answer_label(), Some("6"));
        assert!(app.error.is_none());
        assert_eq!(app.history.entries().len(), 1);
    }

    #[test]
    fn toggles_angle_mode_and_chains_ans_after_clear() {
        let mut app = App::new();
        assert_eq!(app.angle_mode, AngleMode::Rad);

        app.handle_action(Action::ToggleAngleMode);
        assert_eq!(app.angle_mode, AngleMode::Deg);

        type_text(&mut app, "sin(90)");
        app.handle_action(Action::Evaluate);
        assert_eq!(app.result.as_deref(), Some("1"));

        // Clearing the input bar preserves `ans` for follow-up calculations.
        app.handle_action(Action::Clear);
        type_text(&mut app, "ans + 41");
        app.handle_action(Action::Evaluate);
        assert_eq!(app.result.as_deref(), Some("42"));
    }

    #[test]
    fn deletes_word_backward_and_handles_help_modal() {
        let mut app = App::new();
        type_text(&mut app, "12 + sqrt");
        app.handle_action(Action::DeleteWordBack);
        assert_eq!(app.input, "12 + ");

        app.handle_action(Action::ToggleHelp);
        assert!(app.show_help);

        // Input edits are ignored while help modal is open; Esc closes modal without quitting.
        app.handle_action(Action::InsertChar('9'));
        assert_eq!(app.input, "12 + ");

        app.handle_action(Action::CloseOrQuit);
        assert!(!app.show_help);
        assert!(!app.should_quit);

        // Esc when help is closed exits the application.
        app.handle_action(Action::CloseOrQuit);
        assert!(app.should_quit);
    }

    #[test]
    fn navigates_history_and_restores_draft_on_down() {
        let mut app = App::new();
        type_text(&mut app, "1 + 1");
        app.handle_action(Action::Evaluate);
        app.handle_action(Action::Clear);

        type_text(&mut app, "2 + 2");
        app.handle_action(Action::Evaluate);
        app.handle_action(Action::Clear);

        // User starts typing a draft before browsing history.
        type_text(&mut app, "9 *");
        app.handle_action(Action::HistoryPrev);
        assert_eq!(app.input, "2 + 2");
        assert_eq!(app.history_cursor, Some(1));

        app.handle_action(Action::HistoryPrev);
        assert_eq!(app.input, "1 + 1");
        assert_eq!(app.history_cursor, Some(0));

        // Moving past oldest stays at index 0.
        app.handle_action(Action::HistoryPrev);
        assert_eq!(app.history_cursor, Some(0));

        // Moving down returns to newer entry, then restores the draft.
        app.handle_action(Action::HistoryNext);
        assert_eq!(app.input, "2 + 2");
        assert_eq!(app.history_cursor, Some(1));

        app.handle_action(Action::HistoryNext);
        assert_eq!(app.input, "9 *");
        assert_eq!(app.history_cursor, None);
    }

    #[test]
    fn clears_history_and_resets_cursor() {
        let mut app = App::new();
        type_text(&mut app, "3 + 3");
        app.handle_action(Action::Evaluate);
        app.handle_action(Action::HistoryPrev);
        assert_eq!(app.history_cursor, Some(0));

        app.handle_action(Action::ClearHistory);
        assert!(app.history.entries().is_empty());
        assert_eq!(app.history_cursor, None);
    }

    #[test]
    fn moves_cursor_and_deletes_safely() {
        let mut app = App::new();
        type_text(&mut app, "12+4");
        app.handle_action(Action::MoveLeft);
        app.handle_action(Action::Backspace);
        app.handle_action(Action::InsertChar('*'));
        assert_eq!(app.input, "12*4");

        app.handle_action(Action::Evaluate);
        assert_eq!(app.result.as_deref(), Some("48"));
    }

    #[test]
    fn records_error_without_pushing_history() {
        let mut app = App::new();
        type_text(&mut app, "1/0");
        app.handle_action(Action::Evaluate);
        assert!(app.error.is_some());
        assert!(app.history.entries().is_empty());
    }
}
