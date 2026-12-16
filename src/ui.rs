//! Ratatui terminal rendering with a Monokai-inspired color palette.
//!
//! # Layout & Borrowing Contract
//! - [`render`] accepts `&App` (immutable borrow) so UI drawing cannot mutate state.
//! - Terminals smaller than `24x10` render a safe fallback message instead of clipping.
//! - When terminal width is at least 72 columns, the body splits into Recent History
//!   and Scientific Reference; narrower terminals show Recent History full-width.
//! - [`compute_input_viewport`] scrolls long input expressions horizontally so the
//!   cursor always stays inside the bordered input box.
//! - When `app.show_help` is true, a centered help overlay is drawn on top.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};

use crate::app::App;
use crate::calculator::AngleMode;

const MIN_WIDTH: u16 = 24;
const MIN_HEIGHT: u16 = 10;

/// Monokai color palette constants.
mod theme {
    use super::Color;

    pub const BG: Color = Color::Rgb(39, 40, 34);        // #272822
    pub const SURFACE: Color = Color::Rgb(30, 31, 28);   // #1E1F1C
    pub const BORDER: Color = Color::Rgb(73, 72, 62);    // #49483E
    pub const MUTED: Color = Color::Rgb(117, 113, 94);   // #75715E
    pub const FG: Color = Color::Rgb(248, 248, 242);     // #F8F8F2
    pub const YELLOW: Color = Color::Rgb(230, 219, 116); // #E6DB74
    pub const GREEN: Color = Color::Rgb(166, 226, 46);   // #A6E22E
    pub const CYAN: Color = Color::Rgb(102, 217, 239);   // #66D9EF
    pub const PINK: Color = Color::Rgb(249, 38, 114);    // #F92672
    pub const ORANGE: Color = Color::Rgb(253, 151, 31);  // #FD971F
    pub const PURPLE: Color = Color::Rgb(174, 129, 255); // #AE81FF
}

/// Computes the horizontally scrolled slice of `input` and the cursor's relative column.
///
/// Ensures the cursor column stays strictly within `0..available_width` when
/// `available_width > 0`. Assumes single-cell glyph width.
pub fn compute_input_viewport(
    input: &str,
    cursor_chars: usize,
    available_width: usize,
) -> (String, usize) {
    if available_width == 0 {
        return (String::new(), 0);
    }

    // Reserve the rightmost cell for the cursor when it sits at the end of a long expression.
    let scroll_offset = if cursor_chars >= available_width {
        cursor_chars - available_width + 1
    } else {
        0
    };

    let visible: String = input
        .chars()
        .skip(scroll_offset)
        .take(available_width)
        .collect();
    let rel_cursor = cursor_chars.saturating_sub(scroll_offset);
    (visible, rel_cursor)
}

/// Computes the vertical scroll offset (in newest-first display order) for the history panel.
pub fn compute_history_scroll(
    total_entries: usize,
    selected_chronological: Option<usize>,
    max_items: usize,
) -> usize {
    if max_items == 0 || total_entries == 0 {
        return 0;
    }
    let Some(orig_idx) = selected_chronological else {
        return 0;
    };
    let display_idx = total_entries.saturating_sub(1).saturating_sub(orig_idx);
    if display_idx >= max_items {
        display_idx - max_items + 1
    } else {
        0
    }
}

/// Renders the entire calculator interface for the current frame.
///
/// Borrowing `&App` immutably guarantees that UI rendering cannot mutate state.
pub fn render(frame: &mut Frame, app: &App) {
    let root = frame.area();

    // Paint the full terminal background in Monokai base color.
    let bg_block = Block::default().style(Style::default().bg(theme::BG).fg(theme::FG));
    frame.render_widget(bg_block, root);

    if root.width < MIN_WIDTH || root.height < MIN_HEIGHT {
        let msg = Paragraph::new(format!(
            "Terminal too small ({}x{})\nMinimum: {}x{}",
            root.width, root.height, MIN_WIDTH, MIN_HEIGHT
        ))
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme::ORANGE).bg(theme::BG))
        .wrap(Wrap { trim: true });
        frame.render_widget(msg, root);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Length(3), // Expression input
            Constraint::Length(4), // Result / Error display
            Constraint::Min(5),    // Recent history + Scientific reference
            Constraint::Length(1), // Footer key hints
        ])
        .split(root);

    render_header(frame, app, chunks[0]);
    render_input(frame, app, chunks[1]);
    render_output(frame, app, chunks[2]);
    render_body(frame, app, chunks[3]);
    render_footer(frame, chunks[4]);

    if app.show_help {
        render_help_modal(frame, root);
    }
}

fn render_header(frame: &mut Frame, app: &App, area: Rect) {
    let mode_color = match app.angle_mode {
        AngleMode::Rad => theme::ORANGE,
        AngleMode::Deg => theme::GREEN,
    };

    let mut spans = vec![
        Span::styled(
            " rus-calculator ",
            Style::default()
                .fg(theme::CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            concat!("v", env!("CARGO_PKG_VERSION"), " "),
            Style::default().fg(theme::MUTED),
        ),
        Span::styled("│ ", Style::default().fg(theme::BORDER)),
        Span::styled(
            app.angle_mode.label(),
            Style::default()
                .fg(mode_color)
                .add_modifier(Modifier::BOLD),
        ),
    ];

    if let Some(ans) = app.last_answer_label() {
        spans.push(Span::styled(" │ ", Style::default().fg(theme::BORDER)));
        spans.push(Span::styled("ans = ", Style::default().fg(theme::MUTED)));
        spans.push(Span::styled(
            ans,
            Style::default()
                .fg(theme::PURPLE)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let header = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::BORDER))
            .style(Style::default().bg(theme::SURFACE)),
    );
    frame.render_widget(header, area);
}

fn render_input(frame: &mut Frame, app: &App, area: Rect) {
    let prompt = "> ";
    let inner_width = area.width.saturating_sub(2) as usize;
    let text_width = inner_width.saturating_sub(prompt.len());
    let (visible_input, rel_cursor) =
        compute_input_viewport(&app.input, app.cursor_char_index(), text_width);

    let line = Line::from(vec![
        Span::styled(
            prompt,
            Style::default()
                .fg(theme::PINK)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(visible_input, Style::default().fg(theme::FG)),
    ]);

    let input_box = Paragraph::new(line).block(
        Block::default()
            .title(Span::styled(
                " Expression ",
                Style::default()
                    .fg(theme::YELLOW)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::CYAN))
            .style(Style::default().bg(theme::SURFACE)),
    );
    frame.render_widget(input_box, area);

    if !app.show_help {
        // Position the hardware cursor inside the bordered input box.
        let max_offset = inner_width.saturating_sub(1);
        let cursor_offset = (prompt.len() + rel_cursor).min(max_offset) as u16;
        let cursor_x = area.x + 1 + cursor_offset;
        let cursor_y = area.y + 1;
        frame.set_cursor_position(Position::new(cursor_x, cursor_y));
    }
}

fn render_output(frame: &mut Frame, app: &App, area: Rect) {
    let (title, title_color, content) = if let Some(err) = &app.error {
        (
            " Error ",
            theme::PINK,
            Line::from(Span::styled(
                err.as_str(),
                Style::default()
                    .fg(theme::PINK)
                    .add_modifier(Modifier::BOLD),
            )),
        )
    } else if let Some(res) = &app.result {
        (
            " Result ",
            theme::GREEN,
            Line::from(vec![
                Span::styled("= ", Style::default().fg(theme::MUTED)),
                Span::styled(
                    res.as_str(),
                    Style::default()
                        .fg(theme::GREEN)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
        )
    } else {
        (
            " Result ",
            theme::MUTED,
            Line::from(Span::styled(
                "Type an expression or press F1/? for help",
                Style::default().fg(theme::MUTED),
            )),
        )
    };

    let output = Paragraph::new(content)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(Span::styled(
                    title,
                    Style::default()
                        .fg(title_color)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::BORDER))
                .style(Style::default().bg(theme::SURFACE)),
        );
    frame.render_widget(output, area);
}

fn render_body(frame: &mut Frame, app: &App, area: Rect) {
    if area.width >= 72 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
            .split(area);
        render_history_preview(frame, app, cols[0]);
        render_reference(frame, cols[1]);
    } else {
        render_history_preview(frame, app, area);
    }
}

fn render_history_preview(frame: &mut Frame, app: &App, area: Rect) {
    let max_items = area.height.saturating_sub(2) as usize;
    let total = app.history.entries().len();

    let items: Vec<ListItem> = if total == 0 {
        vec![ListItem::new(Span::styled(
            "  No calculations yet",
            Style::default().fg(theme::MUTED),
        ))]
    } else {
        let scroll = compute_history_scroll(total, app.history_cursor, max_items);
        app.history
            .iter_newest_first()
            .skip(scroll)
            .take(max_items)
            .map(|(orig_idx, entry)| {
                let is_selected = app.history_cursor == Some(orig_idx);
                let marker = if is_selected { "▸ " } else { "  " };
                let marker_style = if is_selected {
                    Style::default()
                        .fg(theme::YELLOW)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme::MUTED)
                };

                let mut item = ListItem::new(Line::from(vec![
                    Span::styled(marker, marker_style),
                    Span::styled(&entry.expression, Style::default().fg(theme::FG)),
                    Span::styled(" = ", Style::default().fg(theme::MUTED)),
                    Span::styled(&entry.result, Style::default().fg(theme::GREEN)),
                ]));

                if is_selected {
                    item = item.style(Style::default().bg(theme::BORDER));
                }
                item
            })
            .collect()
    };

    let title = format!(" History ({total}) ");
    let list = List::new(items).block(
        Block::default()
            .title(Span::styled(
                title,
                Style::default()
                    .fg(theme::PURPLE)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme::BORDER))
            .style(Style::default().bg(theme::SURFACE)),
    );
    frame.render_widget(list, area);
}

fn render_reference(frame: &mut Frame, area: Rect) {
    let lines = vec![
        Line::from(vec![
            Span::styled("Ops:   ", Style::default().fg(theme::MUTED)),
            Span::styled("+ - * / ^ %", Style::default().fg(theme::PINK)),
        ]),
        Line::from(vec![
            Span::styled("Trig:  ", Style::default().fg(theme::MUTED)),
            Span::styled(
                "sin cos tan asin acos atan",
                Style::default().fg(theme::YELLOW),
            ),
        ]),
        Line::from(vec![
            Span::styled("Hyp:   ", Style::default().fg(theme::MUTED)),
            Span::styled("sinh cosh tanh", Style::default().fg(theme::YELLOW)),
        ]),
        Line::from(vec![
            Span::styled("Math:  ", Style::default().fg(theme::MUTED)),
            Span::styled(
                "sqrt cbrt abs ln log10 log2 exp floor ceil round",
                Style::default().fg(theme::YELLOW),
            ),
        ]),
        Line::from(vec![
            Span::styled("Vars:  ", Style::default().fg(theme::MUTED)),
            Span::styled("ans  pi  e  tau", Style::default().fg(theme::PURPLE)),
        ]),
    ];

    let reference = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(Span::styled(
                    " Scientific Reference ",
                    Style::default()
                        .fg(theme::CYAN)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::BORDER))
                .style(Style::default().bg(theme::SURFACE)),
        );
    frame.render_widget(reference, area);
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let hints = Line::from(vec![
        Span::styled("Enter", Style::default().fg(theme::GREEN).add_modifier(Modifier::BOLD)),
        Span::styled(": Eval  ", Style::default().fg(theme::MUTED)),
        Span::styled("↑/↓", Style::default().fg(theme::PURPLE).add_modifier(Modifier::BOLD)),
        Span::styled(": Hist  ", Style::default().fg(theme::MUTED)),
        Span::styled("F2/Ctrl+D", Style::default().fg(theme::ORANGE).add_modifier(Modifier::BOLD)),
        Span::styled(": DEG/RAD  ", Style::default().fg(theme::MUTED)),
        Span::styled("F1/?", Style::default().fg(theme::CYAN).add_modifier(Modifier::BOLD)),
        Span::styled(": Help  ", Style::default().fg(theme::MUTED)),
        Span::styled("Esc", Style::default().fg(theme::PINK).add_modifier(Modifier::BOLD)),
        Span::styled(": Quit", Style::default().fg(theme::MUTED)),
    ]);

    frame.render_widget(Paragraph::new(hints), area);
}

fn render_help_modal(frame: &mut Frame, root: Rect) {
    let width = root.width.saturating_sub(4).min(66);
    let height = root.height.saturating_sub(4).min(18);
    let area = centered_rect(width, height, root);

    frame.render_widget(Clear, area);

    let lines = vec![
        Line::from(Span::styled(
            "Keyboard Shortcuts",
            Style::default()
                .fg(theme::YELLOW)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("  Enter           ", Style::default().fg(theme::GREEN)),
            Span::styled("Evaluate expression", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  ↑ / ↓           ", Style::default().fg(theme::PURPLE)),
            Span::styled("Browse history (restores draft on ↓)", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  F2 / Ctrl+D     ", Style::default().fg(theme::ORANGE)),
            Span::styled("Toggle RAD / DEG angle mode", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+A / Ctrl+E ", Style::default().fg(theme::CYAN)),
            Span::styled("Jump to start / end of input", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+W          ", Style::default().fg(theme::CYAN)),
            Span::styled("Delete previous token", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  Ctrl+L / Alt+C  ", Style::default().fg(theme::YELLOW)),
            Span::styled("Clear input / Clear saved history", Style::default().fg(theme::FG)),
        ]),
        Line::from(vec![
            Span::styled("  F1 / ? / Esc    ", Style::default().fg(theme::PINK)),
            Span::styled("Toggle or close this help modal", Style::default().fg(theme::FG)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Supported Extras",
            Style::default()
                .fg(theme::YELLOW)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  Unicode: × ÷ − π τ   Vars: ans, pi, e, tau",
            Style::default().fg(theme::FG),
        )),
        Line::from(Span::styled(
            "  Funcs:   sin/cos/tan, asin/acos/atan, sinh/cosh/tanh,",
            Style::default().fg(theme::FG),
        )),
        Line::from(Span::styled(
            "           sqrt, cbrt, abs, ln, log10, log2, exp, floor, ceil, round",
            Style::default().fg(theme::FG),
        )),
    ];

    let modal = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(Span::styled(
                    " Help & Reference (Esc to close) ",
                    Style::default()
                        .fg(theme::CYAN)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::YELLOW))
                .style(Style::default().bg(theme::SURFACE)),
        );
    frame.render_widget(modal, area);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height)
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use crate::event::Action;

    use super::*;

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        let buf = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn scrolls_horizontally_when_cursor_exceeds_viewport() {
        let (visible, rel) = compute_input_viewport("1234567890", 10, 6);
        assert_eq!(visible, "67890");
        assert_eq!(rel, 5);

        let (visible_mid, rel_mid) = compute_input_viewport("1234567890", 3, 6);
        assert_eq!(visible_mid, "123456");
        assert_eq!(rel_mid, 3);
    }

    #[test]
    fn scrolls_history_to_keep_selected_entry_visible() {
        assert_eq!(compute_history_scroll(5, Some(4), 3), 0);
        assert_eq!(compute_history_scroll(5, Some(2), 3), 0);
        assert_eq!(compute_history_scroll(5, Some(1), 3), 1);
        assert_eq!(compute_history_scroll(5, Some(0), 3), 2);
    }

    #[test]
    fn renders_wide_narrow_tiny_and_help_modal_without_panicking() {
        let mut app = App::new();
        app.handle_action(Action::ToggleAngleMode);
        for ch in "sin(90)".chars() {
            app.handle_action(Action::InsertChar(ch));
        }
        app.handle_action(Action::Evaluate);

        // Wide layout (split history + scientific reference)
        let mut wide = Terminal::new(TestBackend::new(100, 24)).unwrap();
        wide.draw(|f| render(f, &app)).unwrap();
        let wide_text = buffer_text(&wide);
        assert!(wide_text.contains("DEG"));
        assert!(wide_text.contains("ans = 1"));
        assert!(wide_text.contains("Scientific Reference"));

        // Narrow layout (single body pane)
        let mut narrow = Terminal::new(TestBackend::new(50, 18)).unwrap();
        narrow.draw(|f| render(f, &app)).unwrap();
        let narrow_text = buffer_text(&narrow);
        assert!(narrow_text.contains("History (1)"));
        assert!(!narrow_text.contains("Scientific Reference"));

        // Tiny terminal fallback
        let mut tiny = Terminal::new(TestBackend::new(18, 6)).unwrap();
        tiny.draw(|f| render(f, &app)).unwrap();
        let tiny_text = buffer_text(&tiny);
        assert!(tiny_text.contains("Terminal too small"));

        // Help modal overlay
        app.handle_action(Action::ToggleHelp);
        wide.draw(|f| render(f, &app)).unwrap();
        let help_text = buffer_text(&wide);
        assert!(help_text.contains("Help & Reference"));
        assert!(help_text.contains("Keyboard Shortcuts"));
    }
}
