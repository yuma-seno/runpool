//! Shared CLI output contract: with `--json`, stdout carries JSON only (logs go to
//! stderr) and failures are `{"error":{"code","message","hint"}}`.
//!
//! Exit codes: 0 ok, 1 failure (including a failed `doctor`), 2 bad arguments or invalid
//! configuration, 3 not found / resident process not running / change saved but not applied, 4 authentication.

use serde_json::{json, Value};

pub const EXIT_FAILURE: i32 = 1;
pub const EXIT_BAD_ARGS: i32 = 2;
/// A named thing (repo, config key) or the resident process the command needs is absent.
pub const EXIT_NOT_FOUND: i32 = 3;
/// The change was saved to the config file but the resident process is not running to apply it.
pub const EXIT_NOT_APPLIED: i32 = 3;
pub const EXIT_AUTH: i32 = 4;

#[derive(Debug)]
pub struct CliError {
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    pub exit: i32,
}

impl CliError {
    pub fn new(code: &'static str, exit: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            exit,
            message: message.into(),
            hint: None,
        }
    }
    pub fn bad_args(message: impl Into<String>) -> Self {
        Self::new("bad_args", EXIT_BAD_ARGS, message)
    }
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new("not_found", EXIT_NOT_FOUND, message)
    }
    pub fn auth(message: impl Into<String>) -> Self {
        Self::new("auth", EXIT_AUTH, message)
    }
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
    pub fn to_json(&self) -> Value {
        json!({"error": {"code": self.code, "message": self.message, "hint": self.hint}})
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for CliError {}

/// Anything that is not already a `CliError` is a plain failure (exit 1).
pub fn classify(err: anyhow::Error) -> CliError {
    match err.downcast::<CliError>() {
        Ok(c) => c,
        Err(e) => CliError::new("failure", EXIT_FAILURE, format!("{e:#}")),
    }
}

pub fn print_error(json: bool, err: &CliError) {
    if json {
        println!("{}", err.to_json());
    } else {
        eprintln!("error: {}", err.message);
        if let Some(h) = &err.hint {
            eprintln!("hint: {h}");
        }
    }
}

/// Success output: the JSON value with `--json`, otherwise a human line.
pub fn print_ok(json: bool, value: &Value, human: &str) {
    if json {
        println!("{value}");
    } else {
        println!("{human}");
    }
}

/// A command's result: what to print and the exit code. A non-zero code with a value is a
/// report (a failed `doctor`), not an error.
pub struct Outcome {
    pub value: Value,
    pub human: String,
    pub exit: i32,
}

impl Outcome {
    pub fn ok(value: Value, human: impl Into<String>) -> Self {
        Self {
            value,
            human: human.into(),
            exit: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_json_shape() {
        let e = CliError::auth("nope").hint("do x");
        let v = e.to_json();
        assert_eq!(v["error"]["code"], "auth");
        assert_eq!(v["error"]["message"], "nope");
        assert_eq!(v["error"]["hint"], "do x");
        assert_eq!(e.exit, 4);
    }

    #[test]
    fn plain_errors_exit_1() {
        assert_eq!(classify(anyhow::anyhow!("boom")).exit, 1);
        assert_eq!(classify(CliError::bad_args("x").into()).exit, 2);
    }
}
