use std::fs;

use rus_calculator::app::App;
use rus_calculator::calculator::{AngleMode, CalcContext, CalcError, evaluate, evaluate_with};
use rus_calculator::event::Action;
use rus_calculator::storage::{self, PersistedState};

#[test]
fn degree_and_radian_modes_match_mathematical_identities() {
    let rad = evaluate("sin(pi / 2)").expect("radian sin");
    assert_eq!(rad.formatted, "1");

    let deg_ctx = CalcContext {
        angle_mode: AngleMode::Deg,
        last_answer: None,
    };
    assert_eq!(evaluate_with("sin(30)", &deg_ctx).unwrap().formatted, "0.5");
    assert_eq!(evaluate_with("cos(60)", &deg_ctx).unwrap().formatted, "0.5");
    assert_eq!(evaluate_with("atan(1)", &deg_ctx).unwrap().formatted, "45");
}

#[test]
fn extended_scientific_functions_evaluate_correctly() {
    assert_eq!(evaluate("log10(100) + log2(8)").unwrap().formatted, "5");
    assert_eq!(evaluate("cbrt(64) + round(2.6)").unwrap().formatted, "7");
    assert_eq!(evaluate("round(τ / π)").unwrap().formatted, "2");
}

#[test]
fn ans_chains_across_app_evaluations() {
    let mut app = App::new();

    for ch in "10 + 5".chars() {
        app.handle_action(Action::InsertChar(ch));
    }
    app.handle_action(Action::Evaluate);
    assert_eq!(app.result.as_deref(), Some("15"));

    app.handle_action(Action::Clear);
    for ch in "ans * 2".chars() {
        app.handle_action(Action::InsertChar(ch));
    }
    app.handle_action(Action::Evaluate);
    assert_eq!(app.result.as_deref(), Some("30"));
}

#[test]
fn undefined_ans_returns_clear_error() {
    let err = evaluate("ans + 1").unwrap_err();
    assert!(matches!(err, CalcError::UndefinedVariable(_)));
}

#[test]
fn persists_and_recalls_app_state_across_sessions() {
    let dir = std::env::temp_dir().join(format!(
        "rus_calc_integration_{}",
        std::process::id()
    ));
    let file = dir.join("history.json");

    let mut session_one = App::new();
    session_one.handle_action(Action::ToggleAngleMode);
    for ch in "sin(30)".chars() {
        session_one.handle_action(Action::InsertChar(ch));
    }
    session_one.handle_action(Action::Evaluate);

    let saved = PersistedState {
        angle_mode: session_one.angle_mode,
        history: session_one.history,
    };
    storage::save_state(&file, &saved).expect("save session 1");

    let loaded = storage::load_state(&file).expect("load session 2");
    let mut session_two = App::with_state(loaded.angle_mode, loaded.history);
    assert_eq!(session_two.angle_mode, AngleMode::Deg);

    session_two.handle_action(Action::HistoryPrev);
    assert_eq!(session_two.input, "sin(30)");

    session_two.handle_action(Action::Evaluate);
    assert_eq!(session_two.result.as_deref(), Some("0.5"));

    let _ = fs::remove_dir_all(&dir);
}
