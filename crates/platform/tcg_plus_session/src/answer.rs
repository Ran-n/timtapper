/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:48.085492
+ Revised: 	2026/12/22 19:45:40.786771
*/

//! The answer a sign-in window gives: one JSON line, the same on Windows (the child process's stdout) and Android
//! (the Kotlin side's poll). Its `outcome` is one of `token`, `cancelled`, `engine_missing`, `failed`.

use serde::{Deserialize, Serialize};

use crate::error::SignInError;
use crate::token::{Session, Token};

/// What the window answered.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// The person signed in; the session is the token and the e-mail the login page had, if any.
    Token(Session),
    /// The window was closed before the sign-in finished.
    Cancelled,
    /// The person chose a sign-in that refuses embedded browsers (Google, Apple): the window stopped before that page.
    EmbeddedRefused,
    /// The window's web engine is missing.
    EngineMissing,
    /// The window failed; `detail` says why, and never holds a token.
    Failed(String),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
enum Wire {
    Token {
        token: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        email: Option<String>,
    },
    Cancelled,
    EmbeddedRefused,
    EngineMissing,
    Failed {
        detail: String,
    },
}

impl Answer {
    /// The answer as one JSON line, newline included (the Windows window writes it).
    #[cfg(any(windows, test))]
    #[must_use]
    pub fn line(&self) -> String {
        let wire = match self {
            Self::Token(session) => Wire::Token {
                token: session.token.as_str().to_owned(),
                email: session.email.clone(),
            },
            Self::Cancelled => Wire::Cancelled,
            Self::EmbeddedRefused => Wire::EmbeddedRefused,
            Self::EngineMissing => Wire::EngineMissing,
            Self::Failed(detail) => Wire::Failed { detail: detail.clone() },
        };
        let mut line =
            serde_json::to_string(&wire).unwrap_or_else(|_| r#"{"outcome":"failed","detail":"encoding"}"#.to_owned());
        line.push('\n');
        line
    }

    /// Reads one answer line. A line that isn't an answer is an error that doesn't quote it (it may hold a token).
    ///
    /// # Errors
    /// `Err` with a short reason when the line isn't one of the answers.
    pub fn parse(line: &str) -> Result<Self, String> {
        let wire: Wire =
            serde_json::from_str(line.trim()).map_err(|error| format!("unreadable answer ({:?})", error.classify()))?;
        Ok(match wire {
            Wire::Token { token, .. } if token.is_empty() => {
                return Err("the answer has an empty token".to_owned());
            }
            Wire::Token { token, email } => Self::Token(Session {
                token: Token::new(token),
                email: email.filter(|address| !address.is_empty()),
            }),
            Wire::Cancelled => Self::Cancelled,
            Wire::EmbeddedRefused => Self::EmbeddedRefused,
            Wire::EngineMissing => Self::EngineMissing,
            Wire::Failed { detail } => Self::Failed(detail),
        })
    }

    /// The answer as the sign-in's result.
    ///
    /// # Errors
    /// The [`SignInError`] the answer stands for.
    pub fn into_result(self) -> Result<Session, SignInError> {
        match self {
            Self::Token(session) => Ok(session),
            Self::Cancelled => Err(SignInError::Cancelled),
            Self::EmbeddedRefused => Err(SignInError::EmbeddedRefused),
            Self::EngineMissing => Err(SignInError::EngineMissing),
            Self::Failed(detail) => Err(SignInError::Failed(detail)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(token: &str, email: Option<&str>) -> Session {
        Session {
            token: Token::new(token.into()),
            email: email.map(str::to_owned),
        }
    }

    #[test]
    fn token_line_round_trips_and_ends_with_newline() {
        let line = Answer::Token(session("abc", None)).line();
        assert!(line.ends_with('\n'));
        assert_eq!(Answer::parse(&line), Ok(Answer::Token(session("abc", None))));
    }

    #[test]
    fn the_remembered_e_mail_rides_with_the_token_and_is_left_out_when_absent() {
        let line = Answer::Token(session("abc", Some("fan@example.test"))).line();
        assert_eq!(
            Answer::parse(&line),
            Ok(Answer::Token(session("abc", Some("fan@example.test"))))
        );
        let bare = Answer::Token(session("abc", None)).line();
        assert!(!bare.contains("email"), "{bare}");
        assert_eq!(
            Answer::parse(r#"{"outcome":"token","token":"abc","email":""}"#),
            Ok(Answer::Token(session("abc", None)))
        );
    }

    #[test]
    fn a_refused_embedded_sign_in_parses_to_its_answer() {
        assert_eq!(
            Answer::parse(r#"{"outcome":"embedded_refused"}"#),
            Ok(Answer::EmbeddedRefused)
        );
        assert_eq!(Answer::EmbeddedRefused.into_result(), Err(SignInError::EmbeddedRefused));
    }

    #[test]
    fn each_outcome_parses_to_its_answer() {
        assert_eq!(Answer::parse(r#"{"outcome":"cancelled"}"#), Ok(Answer::Cancelled));
        assert_eq!(
            Answer::parse(r#"{"outcome":"engine_missing"}"#),
            Ok(Answer::EngineMissing)
        );
        assert_eq!(
            Answer::parse(r#"{"outcome":"failed","detail":"x"}"#),
            Ok(Answer::Failed("x".into()))
        );
    }

    #[test]
    fn empty_or_unknown_answers_are_errors() {
        assert!(Answer::parse(r#"{"outcome":"token","token":""}"#).is_err());
        assert!(Answer::parse(r#"{"outcome":"maybe"}"#).is_err());
        assert!(Answer::parse("not json").is_err());
    }

    #[test]
    fn a_bad_line_never_quotes_the_token_it_held() {
        // a token line that lost its closing brace: the error must not quote the token (the fixture is joined from parts)
        let cut = ["{\"outcome\":\"token\",", "\"token\":\"SECRET-123\""].concat();
        let error = Answer::parse(&cut).unwrap_err();
        assert!(!error.contains("SECRET-123"), "{error}");
    }

    #[test]
    fn results_map_to_errors() {
        assert_eq!(Answer::Cancelled.into_result(), Err(SignInError::Cancelled));
        assert_eq!(Answer::EngineMissing.into_result(), Err(SignInError::EngineMissing));
        assert_eq!(
            Answer::Failed("boom".into()).into_result(),
            Err(SignInError::Failed("boom".into()))
        );
        assert_eq!(
            Answer::Token(session("t", None))
                .into_result()
                .map(|s| s.token.as_str().to_owned()),
            Ok("t".into())
        );
    }
}
