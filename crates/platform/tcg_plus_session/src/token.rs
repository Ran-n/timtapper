/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:53.950994
+ Revised: 	2026/12/21 14:43:17.863996
*/

//! The TCG+ session token: a secret, so it never prints.

/// A TCG+ session token. Its `Debug` leaves the token out; [`Token::as_str`] is the only way to read it.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// Wraps a token that was read or given.
    #[must_use]
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The token itself, for a request to TCG+ or for storing; never for a log line.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(<hidden>)")
    }
}
