//! Binary entry point for `rus-calculator`: CLI flags, terminal lifecycle, persistence, and event loop.
//!
//! # Terminal Safety Order
//! 1. CLI-only modes (`--help`, `--version`, `--eval`) run without entering raw mode.
//! 2. [`install_panic_hook`] is registered *before* entering raw mode so any panic
//!    restores the terminal prior to printing the backtrace.
//! 3. [`TerminalGuard`] implements `Drop` to restore raw mode, alternate screen,
//!    and cursor visibility on every normal or error exit path.
//! 4. State (`angle_mode` + `history`) is loaded before starting the TUI and saved
//!    after `_guard` drops so any persistence warning prints cleanly.

use std::io::{self, Stdout};
use std::process::ExitCode;
use std::time::Duration;

use crossterm::cursor::Show;
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use rus_calculator::app::App;
use rus_calculator::calculator::{self, AngleMode, CalcContext};
use rus_calculator::storage::PersistedState;
use rus_calculator::{event, storage, ui};

#[derive(Debug, PartialEq, Eq)]
enum CliMode {
    Tui,
    Help,
    Version,
    Eval { expr: String, angle_mode: AngleMode },
}

/// RAII guard that restores the terminal when dropped, even on early return or panic.
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
    }
}

fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
        original_hook(panic_info);
    }));
}

fn parse_cli_args(args: &[String]) -> Result<CliMode, String> {
    let mut eval_expr: Option<String> = None;
    let mut angle_mode = AngleMode::Rad;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => return Ok(CliMode::Help),
            "-V" | "--version" => return Ok(CliMode::Version),
            "--deg" => angle_mode = AngleMode::Deg,
            "--rad" => angle_mode = AngleMode::Rad,
            "-e" | "--eval" => {
                i += 1;
                let expr = args
                    .get(i)
                    .ok_or_else(|| "Missing expression after --eval".to_string())?;
                eval_expr = Some(expr.clone());
            }
            flag if flag.starts_with('-') => {
                return Err(format!("Unknown option: {flag} (try --help)"));
            }
            positional => {
                if eval_expr.is_some() {
                    return Err(format!("Unexpected argument: {positional}"));
                }
                eval_expr = Some(positional.to_string());
            }
        }
        i += 1;
    }

    Ok(match eval_expr {
        Some(expr) => CliMode::Eval { expr, angle_mode },
        None => CliMode::Tui,
    })
}

fn print_help() {
    println!(
        "rus-calculator {}\n\
         Monokai-themed scientific terminal calculator\n\n\
         USAGE:\n\
         \x20 rus-calculator [OPTIONS] [EXPRESSION]\n\n\
         OPTIONS:\n\
         \x20 -e, --eval <EXPR>   Evaluate a single expression and exit\n\
         \x20     --deg           Use degrees for CLI evaluation\n\
         \x20     --rad           Use radians for CLI evaluation (default)\n\
         \x20 -h, --help          Print help information\n\
         \x20 -V, --version       Print version information\n\n\
         TUI SHORTCUTS:\n\
         \x20 Enter               Evaluate expression\n\
         \x20 F1 / ? / Ctrl+H     Toggle Help & Reference modal\n\
         \x20 F2 / Ctrl+D         Toggle RAD / DEG mode\n\
         \x20 Up / Down           Browse history (restores draft on Down)\n\
         \x20 Ctrl+A / Ctrl+E     Move cursor to start / end\n\
         \x20 Ctrl+W              Delete previous token\n\
         \x20 Ctrl+L / Alt+C      Clear input / Clear saved history\n\
         \x20 Esc / Ctrl+C        Close modal or quit",
        env!("CARGO_PKG_VERSION")
    );
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, app))?;
        let action = event::poll_action(Duration::from_millis(100))?;
        app.handle_action(action);
    }
    Ok(())
}

fn run_tui() -> io::Result<()> {
    let state_path = storage::default_history_path();
    let mut app = match storage::load_state(&state_path) {
        Ok(state) => App::with_state(state.angle_mode, state.history),
        Err(err) => {
            let mut fallback = App::new();
            fallback.error = Some(format!("History load warning: {err}"));
            fallback
        }
    };

    install_panic_hook();
    let guard = TerminalGuard::enter()?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    let run_res = run_loop(&mut terminal, &mut app);
    drop(guard);

    let persisted = PersistedState {
        angle_mode: app.angle_mode,
        history: app.history,
    };
    if let Err(err) = storage::save_state(&state_path, &persisted) {
        eprintln!(
            "Warning: could not save state to {}: {err}",
            state_path.display()
        );
    }

    run_res
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match parse_cli_args(&args) {
        Ok(mode) => mode,
        Err(err) => {
            eprintln!("Error: {err}");
            return ExitCode::from(2);
        }
    };

    match mode {
        CliMode::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        CliMode::Version => {
            println!("rus-calculator {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        CliMode::Eval { expr, angle_mode } => {
            let ctx = CalcContext {
                angle_mode,
                last_answer: None,
            };
            match calculator::evaluate_with(&expr, &ctx) {
                Ok(out) => {
                    println!("{}", out.formatted);
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("Error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        CliMode::Tui => match run_tui() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("Terminal error: {err}");
                ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn parses_cli_flags_and_positional_eval() {
        assert_eq!(parse_cli_args(&[]).unwrap(), CliMode::Tui);
        assert_eq!(parse_cli_args(&s(&["--help"])).unwrap(), CliMode::Help);
        assert_eq!(parse_cli_args(&s(&["-V"])).unwrap(), CliMode::Version);
        assert_eq!(
            parse_cli_args(&s(&["--deg", "-e", "sin(30)"])).unwrap(),
            CliMode::Eval {
                expr: "sin(30)".to_string(),
                angle_mode: AngleMode::Deg,
            }
        );
        assert_eq!(
            parse_cli_args(&s(&["2 + 2"])).unwrap(),
            CliMode::Eval {
                expr: "2 + 2".to_string(),
                angle_mode: AngleMode::Rad,
            }
        );
        assert!(parse_cli_args(&s(&["--unknown"])).is_err());
        assert!(parse_cli_args(&s(&["--eval"])).is_err());
    }
}
