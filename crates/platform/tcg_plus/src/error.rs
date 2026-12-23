/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:49:41.092441
+ Revised: 	2026/12/23 04:24:34.498480
*/

//! Why a TCG+ call gave no answer.

/// Why a TCG+ call gave no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TcgPlusError {
    /// TCG+ couldn't be reached (offline, the proxy refused, a timeout, no timer to pace the calls with).
    #[error("TCG+ couldn't be reached: {0}")]
    Network(String),
    /// The session token is no longer accepted: the player signs in again.
    #[error("the TCG+ sign-in has expired")]
    SignedOut,
    /// TCG+ refused the call, with its own message.
    #[error("TCG+ refused: {0}")]
    Refused(String),
    /// TCG+ refused because the player didn't play the event (or the live pairing is over): only the player's own
    /// events can be read.
    #[error("the player didn't play this event")]
    NotPlayed,
    /// TCG+'s firewall or rate limit refused a call. Every later call fails at once until the block is cleared, so
    /// the caller stops instead of hammering TCG+.
    #[error("TCG+ blocked the calls (its firewall or rate limit)")]
    Blocked,
    /// The event is one this client doesn't read yet (a battle royale).
    #[error("TCG+ answers this kind of event in a way the app doesn't read yet: {0}")]
    Unsupported(String),
    /// The answer isn't what the site's script reads.
    #[error("TCG+ answered something unexpected: {0}")]
    Unexpected(String),
    /// TCG+ turned a write (an entry or a withdrawal) down: its codes and the fields at fault, for the words.
    #[error("TCG+ turned the request down (HTTP {})", .0.status)]
    Declined(Declined),
}

/// A write TCG+ turned down: the HTTP status, its message codes (the part before any `|`, the values dropped) and the
/// fields it found fault with. Never TCG+'s sentences: a code is what the app words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declined {
    /// The HTTP status of the answer.
    pub status: u16,
    /// TCG+'s message codes, in the order sent.
    pub codes: Vec<String>,
    /// The fields TCG+ found fault with (`term_of_use`…), sorted.
    pub fields: Vec<String>,
}

impl Declined {
    /// The refusal in `json` (`{"error": …}`, or a top-level `exception` list), answered with `status`.
    #[must_use]
    pub fn of(status: u16, json: &serde_json::Value) -> Self {
        let error = json.get("error").unwrap_or(json);
        let mut messages = texts(error.get("alert"));
        messages.extend(texts(json.get("exception").or_else(|| error.get("exception"))));
        let mut fields = Vec::new();
        if let Some(serde_json::Value::Object(validations)) = error.get("validations") {
            for (field, of_field) in validations {
                fields.push(field.clone());
                messages.extend(texts(Some(of_field)));
            }
        }
        fields.sort();
        let codes = messages
            .iter()
            .map(|message| message.split('|').next().unwrap_or_default().to_owned())
            .collect();
        Self { status, codes, fields }
    }

    /// TCG+ has no route for the id (a 404 that names no field): a withdrawal then tries the next id.
    #[must_use]
    pub fn no_route(&self) -> bool {
        self.status == 404 && self.fields.is_empty()
    }
}

/// The message texts in a JSON value: a string, a list of strings, or the `message` of each object in a list.
fn texts(value: Option<&serde_json::Value>) -> Vec<String> {
    use serde_json::Value;
    match value {
        Some(Value::String(text)) if !text.is_empty() => vec![text.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(text) if !text.is_empty() => Some(text.clone()),
                Value::Object(_) => item.get("message").and_then(Value::as_str).map(str::to_owned),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}
