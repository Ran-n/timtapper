/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.287950
+ Revised: 	2026/12/05 22:26:54.326418
*/

//! Typed reads of one JSON value, each failing with the sentence that names its place in the file.

use serde_json::Value;
use timtapper_events::GameResult;

use crate::error::{At, BackupError};

/// Whether a value may be absent (or `null`, or for text blank).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    Required,
    Optional,
}

/// What a v1 file written before draws were dropped may hold: a draw, restored as a loss.
const LEGACY_DRAW: &str = "D";

/// The JSON spelling of a value, as Python's `repr` would quote it in the message.
pub fn shown(value: &Value) -> String {
    match value {
        Value::String(s) => format!("'{s}'"),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Null => "None".into(),
        other => other.to_string(),
    }
}

/// `true`/`false`/`null` (or absent).
pub fn opt_bool(value: Option<&Value>, at: At, what: &str) -> Result<Option<bool>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(other) => Err(at.fail(
            &format!("{what} must be true/false/null, not {{value!r}}"),
            &[("value!r", &shown(other))],
        )),
    }
}

/// A whole number from 1 to [`crate::COUNT_MAX`], or `null`.
pub fn opt_count(value: Option<&Value>, at: At, what: &str) -> Result<Option<u32>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n))
            if n.as_u64()
                .is_some_and(|v| (1..=u64::from(crate::COUNT_MAX)).contains(&v)) =>
        {
            Ok(n.as_u64().and_then(|v| u32::try_from(v).ok()))
        }
        Some(other) => Err(at.fail(
            &format!("{what} must be a whole number from 1 to {{max}}, not {{value!r}}"),
            &[("max", &crate::COUNT_MAX.to_string()), ("value!r", &shown(other))],
        )),
    }
}

/// Text; absent or `null` reads as empty unless [`Need::Required`], which also refuses blank text.
pub fn text(value: Option<&Value>, at: At, what: &str, need: Need) -> Result<String, BackupError> {
    let required = need == Need::Required;
    match value {
        Some(Value::String(s)) if !(required && s.trim().is_empty()) => Ok(s.clone()),
        None | Some(Value::Null) if !required => Ok(String::new()),
        other => Err(at.fail(
            &format!("{what} must be text, not {{value!r}}"),
            &[("value!r", &other.map_or("None".into(), shown))],
        )),
    }
}

/// A code passing `valid`; absent or `null` is `None` unless [`Need::Required`].
pub fn code(
    value: Option<&Value>,
    at: At,
    what: &str,
    rule: (fn(&str) -> bool, Need),
) -> Result<Option<String>, BackupError> {
    let (valid, need) = rule;
    let required = need == Need::Required;
    match value {
        Some(Value::String(s)) if valid(s) => Ok(Some(s.clone())),
        None | Some(Value::Null) if !required => Ok(None),
        other => Err(at.fail(
            &format!("{what}, not {{value!r}}"),
            &[("value!r", &other.map_or("None".into(), shown))],
        )),
    }
}

/// `"W"`, `"L"` or `null`; a legacy `"D"` restores as a loss.
pub fn result(value: Option<&Value>, at: At) -> Result<Option<GameResult>, BackupError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s == LEGACY_DRAW => Ok(Some(GameResult::Loss)),
        Some(Value::String(s)) if GameResult::from_letter(s).is_some() => Ok(GameResult::from_letter(s)),
        Some(other) => Err(at.fail("invalid result {value!r}", &[("value!r", &shown(other))])),
    }
}
