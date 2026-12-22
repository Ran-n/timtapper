/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:53.950994
+ Revised: 	2026/12/22 19:45:41.252469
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

/// A signed-in session: the token, and the e-mail the person typed on the login page, when the window saw one. The
/// e-mail is kept only if the person chose to remember it (the app decides). `Debug` hides both.
#[derive(Clone, PartialEq, Eq)]
pub struct Session {
    /// The session token.
    pub token: Token,
    /// The e-mail the login page had, if any.
    pub email: Option<String>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Session(<hidden>)")
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(<hidden>)")
    }
}
