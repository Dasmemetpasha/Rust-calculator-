//! Expression normalization, context-aware evaluation, and numeric formatting.
//!
//! # Responsibilities
//! - Normalizes common Unicode math symbols into ASCII before parsing.
//! - Builds a `meval::Context` honoring [`AngleMode`] (`Rad` / `Deg`), the
//!   `ans` variable from [`CalcContext`], and extended scientific functions
//!   (`log10`, `log2`, `cbrt`, `round`, `tau`).
//! - Converts `NaN` / `Infinity` into explicit [`CalcError::MathDomainError`] values.
//! - Formats normal-range numbers via `rust_decimal::Decimal` to eliminate binary
//!   floating-point display noise (e.g. `0.1 + 0.2 -> 0.3`).

use rust_decimal::Decimal;

use super::{AngleMode, CalcContext, CalcError, CalcOutput};

/// Normalizes user input before passing it to `meval`.
///
/// Converts common Unicode math symbols (`×`, `÷`, `−`, `π`, `τ`) into their
/// ASCII equivalents and trims surrounding whitespace.
pub fn normalize_expression(raw: &str) -> String {
    raw.trim()
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace('π', "pi")
        .replace('τ', "tau")
}

/// Evaluates an expression string with default context (`RAD`, no `ans`).
pub fn evaluate_expression(raw: &str) -> Result<CalcOutput, CalcError> {
    evaluate_expression_with(raw, &CalcContext::default())
}

/// Evaluates an expression string using the provided [`CalcContext`].
pub fn evaluate_expression_with(raw: &str, ctx: &CalcContext) -> Result<CalcOutput, CalcError> {
    let normalized = normalize_expression(raw);
    if normalized.is_empty() {
        return Err(CalcError::EmptyExpression);
    }

    let eval_ctx = build_meval_context(ctx);
    let value = meval::eval_str_with_context(&normalized, eval_ctx)
        .map_err(|err| map_meval_error(err, ctx))?;

    if value.is_nan() {
        return Err(CalcError::MathDomainError(
            "Undefined result (NaN)".to_string(),
        ));
    }
    if value.is_infinite() {
        return Err(CalcError::MathDomainError(
            "Division by zero or numeric overflow".to_string(),
        ));
    }

    let clean_value = if value == 0.0 { 0.0 } else { value };
    let decimal = to_clean_decimal(clean_value);
    let formatted = format_result(clean_value, decimal);

    Ok(CalcOutput {
        value: clean_value,
        decimal,
        formatted,
    })
}

/// Constructs a `meval::Context` with scientific extensions, `ans`, and angle-mode trig.
fn build_meval_context(ctx: &CalcContext) -> meval::Context<'static> {
    let mut meval_ctx = meval::Context::new();

    meval_ctx
        .var("tau", std::f64::consts::TAU)
        .func("log10", f64::log10)
        .func("log2", f64::log2)
        .func("cbrt", f64::cbrt)
        .func("round", f64::round);

    if let Some(ans) = ctx.last_answer {
        meval_ctx.var("ans", ans);
    }

    if ctx.angle_mode == AngleMode::Deg {
        meval_ctx
            .func("sin", deg_sin)
            .func("cos", deg_cos)
            .func("tan", deg_tan)
            .func("asin", |x| x.asin().to_degrees())
            .func("acos", |x| x.acos().to_degrees())
            .func("atan", |x| x.atan().to_degrees());
    }

    meval_ctx
}

fn deg_sin(deg: f64) -> f64 {
    if !deg.is_finite() {
        return deg.sin();
    }
    let norm = deg.rem_euclid(360.0);
    if norm == 0.0 || norm == 180.0 {
        0.0
    } else if norm == 90.0 {
        1.0
    } else if norm == 270.0 {
        -1.0
    } else {
        deg.to_radians().sin()
    }
}

fn deg_cos(deg: f64) -> f64 {
    if !deg.is_finite() {
        return deg.cos();
    }
    let norm = deg.rem_euclid(360.0);
    if norm == 90.0 || norm == 270.0 {
        0.0
    } else if norm == 0.0 {
        1.0
    } else if norm == 180.0 {
        -1.0
    } else {
        deg.to_radians().cos()
    }
}

fn deg_tan(deg: f64) -> f64 {
    if !deg.is_finite() {
        return deg.tan();
    }
    let norm = deg.rem_euclid(180.0);
    if norm == 0.0 {
        0.0
    } else if norm == 90.0 {
        // Vertical asymptote (tan 90° is undefined); surfaced as MathDomainError.
        f64::INFINITY
    } else {
        deg.to_radians().tan()
    }
}

fn map_meval_error(err: meval::Error, ctx: &CalcContext) -> CalcError {
    match err {
        meval::Error::UnknownVariable(name) => {
            if name == "ans" && ctx.last_answer.is_none() {
                CalcError::UndefinedVariable("ans (no previous result yet)".to_string())
            } else {
                CalcError::UndefinedVariable(name)
            }
        }
        other => CalcError::InvalidSyntax(other.to_string()),
    }
}

/// Attempts to build a clean `Decimal` for values in normal decimal range.
///
/// Rounds to 12 decimal places before parsing with `rust_decimal` and calling
/// `.normalize()`, which strips trailing zeroes and suppresses binary float
/// artifacts such as `0.1 + 0.2 -> 0.30000000000000004`.
fn to_clean_decimal(value: f64) -> Option<Decimal> {
    let abs = value.abs();
    if abs != 0.0 && !(1e-9..1e12).contains(&abs) {
        return None;
    }

    let rounded = format!("{value:.12}");
    rounded.parse::<Decimal>().ok().map(|d| d.normalize())
}

/// Formats the evaluated number for terminal display.
fn format_result(value: f64, decimal: Option<Decimal>) -> String {
    if value == 0.0 {
        return "0".to_string();
    }

    if let Some(dec) = decimal {
        let text = dec.to_string();
        if text == "-0" {
            return "0".to_string();
        }
        return text;
    }

    format!("{value:.8e}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_basic_arithmetic_and_precedence() {
        let out = evaluate_expression("2 + 3 * 4").expect("valid expression");
        assert_eq!(out.value, 14.0);
        assert_eq!(out.formatted, "14");
    }

    #[test]
    fn avoids_float_noise_in_formatted_output() {
        let out = evaluate_expression("0.1 + 0.2").expect("valid expression");
        assert_eq!(out.formatted, "0.3");
    }

    #[test]
    fn evaluates_scientific_and_extended_functions() {
        assert_eq!(evaluate_expression("sqrt(16) + 2^3").unwrap().formatted, "12");
        assert_eq!(evaluate_expression("sin(0) + cos(0)").unwrap().formatted, "1");
        assert_eq!(evaluate_expression("log10(1000)").unwrap().formatted, "3");
        assert_eq!(evaluate_expression("log2(1024)").unwrap().formatted, "10");
        assert_eq!(evaluate_expression("cbrt(27)").unwrap().formatted, "3");
        assert_eq!(evaluate_expression("round(3.6)").unwrap().formatted, "4");
        assert_eq!(evaluate_expression("sinh(0) + cosh(0)").unwrap().formatted, "1");
        assert_eq!(evaluate_expression("round(tau / pi)").unwrap().formatted, "2");
    }

    #[test]
    fn evaluates_degree_trigonometry_accurately() {
        let ctx = CalcContext {
            angle_mode: AngleMode::Deg,
            last_answer: None,
        };
        assert_eq!(evaluate_expression_with("sin(90)", &ctx).unwrap().formatted, "1");
        assert_eq!(evaluate_expression_with("cos(90)", &ctx).unwrap().formatted, "0");
        assert_eq!(evaluate_expression_with("cos(180)", &ctx).unwrap().formatted, "-1");
        assert_eq!(evaluate_expression_with("asin(1)", &ctx).unwrap().formatted, "90");

        let tan_90 = evaluate_expression_with("tan(90)", &ctx).unwrap_err();
        assert!(matches!(tan_90, CalcError::MathDomainError(_)));
    }

    #[test]
    fn binds_and_validates_ans_variable() {
        let without_ans = CalcContext::default();
        let err = evaluate_expression_with("ans + 1", &without_ans).unwrap_err();
        assert!(matches!(err, CalcError::UndefinedVariable(_)));

        let with_ans = CalcContext {
            angle_mode: AngleMode::Rad,
            last_answer: Some(5.0),
        };
        let out = evaluate_expression_with("ans * 4", &with_ans).unwrap();
        assert_eq!(out.formatted, "20");
    }

    #[test]
    fn normalizes_unicode_operators() {
        let out = evaluate_expression("6 × 7 ÷ 2 − 1").expect("valid unicode ops");
        assert_eq!(out.formatted, "20");
    }

    #[test]
    fn rejects_empty_input() {
        let err = evaluate_expression("   ").unwrap_err();
        assert_eq!(err, CalcError::EmptyExpression);
    }

    #[test]
    fn rejects_syntax_errors() {
        let err = evaluate_expression("2 + * 3").unwrap_err();
        assert!(matches!(err, CalcError::InvalidSyntax(_)));
    }

    #[test]
    fn rejects_domain_errors_and_overflow() {
        assert!(matches!(
            evaluate_expression("1 / 0").unwrap_err(),
            CalcError::MathDomainError(_)
        ));
        assert!(matches!(
            evaluate_expression("sqrt(-1)").unwrap_err(),
            CalcError::MathDomainError(_)
        ));
        assert!(matches!(
            evaluate_expression("log10(0)").unwrap_err(),
            CalcError::MathDomainError(_)
        ));
        assert!(matches!(
            evaluate_expression("10^1000").unwrap_err(),
            CalcError::MathDomainError(_)
        ));
    }
}
