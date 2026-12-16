//! Scientific calculation engine module.
//!
//! # Public API
//! - [`evaluate`] evaluates an expression using default [`CalcContext`] (`RAD`, no `ans`).
//! - [`evaluate_with`] evaluates an expression with an explicit [`CalcContext`]
//!   supporting [`AngleMode`] (`Rad` / `Deg`) and the `ans` variable.

pub mod parser;

use std::fmt;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Trigonometric angle unit used by `sin`, `cos`, `tan`, `asin`, `acos`, and `atan`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AngleMode {
    /// Radians (default scientific mode).
    #[default]
    Rad,
    /// Degrees (360° per full rotation).
    Deg,
}

impl AngleMode {
    /// Returns the toggled angle mode (`Rad` ↔ `Deg`).
    pub fn toggled(self) -> Self {
        match self {
            Self::Rad => Self::Deg,
            Self::Deg => Self::Rad,
        }
    }

    /// Short uppercase label suitable for status bars.
    pub fn label(self) -> &'static str {
        match self {
            Self::Rad => "RAD",
            Self::Deg => "DEG",
        }
    }
}

impl fmt::Display for AngleMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Evaluation context passed into [`evaluate_with`].
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct CalcContext {
    /// Active trigonometric angle mode.
    pub angle_mode: AngleMode,
    /// Most recent successful result bound to the `ans` variable, if available.
    pub last_answer: Option<f64>,
}

/// Errors that can occur while parsing or evaluating an expression.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CalcError {
    /// Raised when the user submits an empty or whitespace-only expression.
    #[error("Expression is empty")]
    EmptyExpression,

    /// Raised when the expression references an unknown variable (such as `ans` before any result).
    #[error("Undefined variable: {0}")]
    UndefinedVariable(String),

    /// Raised when the expression cannot be parsed by the evaluator.
    #[error("Syntax error: {0}")]
    InvalidSyntax(String),

    /// Raised when evaluation yields NaN, infinity (e.g. division by zero), or overflow.
    #[error("Math error: {0}")]
    MathDomainError(String),
}

/// Successful evaluation output returned by the calculator engine.
#[derive(Debug, Clone, PartialEq)]
pub struct CalcOutput {
    /// Raw floating-point value from the scientific evaluator.
    pub value: f64,
    /// Optional exact decimal representation when cleanly convertible.
    pub decimal: Option<Decimal>,
    /// Human-readable formatted result string.
    pub formatted: String,
}

/// Evaluates a mathematical expression using default settings (`RAD`, no `ans`).
///
/// # Errors
/// Returns [`CalcError`] if the expression is empty, syntactically invalid,
/// references an undefined variable, or produces an undefined/infinite result.
pub fn evaluate(expr: &str) -> Result<CalcOutput, CalcError> {
    evaluate_with(expr, &CalcContext::default())
}

/// Evaluates a mathematical expression using an explicit [`CalcContext`].
///
/// # Errors
/// Returns [`CalcError`] if the expression is empty, syntactically invalid,
/// references an undefined variable (such as `ans` when `last_answer` is `None`),
/// or produces an undefined/infinite result.
pub fn evaluate_with(expr: &str, ctx: &CalcContext) -> Result<CalcOutput, CalcError> {
    parser::evaluate_expression_with(expr, ctx)
}
