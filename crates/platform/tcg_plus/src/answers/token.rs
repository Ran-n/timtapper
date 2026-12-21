/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:42.475830
+ Revised: 	2026/12/21 13:49:42.475830
*/

//! The session token a refresh answers (`register/refresh_token`).

use serde_json::Value;

use crate::error::TcgPlusError;

/// The new token in a refresh's `success`: the text itself, or the `token` field of an object.
///
/// # Errors
/// [`TcgPlusError::Unexpected`] when the answer holds no token text (the old token then stays in use).
pub(crate) fn token_of(success: &Value) -> Result<String, TcgPlusError> {
    let token = match success {
        Value::String(token) => Some(token.clone()),
        Value::Object(fields) => fields.get("token").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    };
    match token.filter(|token| !token.is_empty()) {
        Some(token) => Ok(token),
        None => Err(TcgPlusError::Unexpected("the refresh holds no token".into())),
    }
}
