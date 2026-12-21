/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:57:48.085492
+ Revised: 	2026/12/21 14:44:00.027829
*/

//! The answer a sign-in window gives: one JSON line, the same on Windows (the child process's stdout) and Android
//! (the Kotlin side's poll). Its `outcome` is one of `token`, `cancelled`, `engine_missing`, `failed`.

use serde::{Deserialize, Serialize};

use crate::error::SignInError;
use crate::token::Token;

/// What the window answered.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// The person signed in; the token is the session's.
    Token(Token),
    /// The window was closed before the sign-in finished.
    Cancelled,
    /// The window's web engine is missing.
    EngineMissing,
    /// The window failed; `detail` says why, and never holds a token.
    Failed(String),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
enum Wire {
    Token { token: String },
    Cancelled,
    EngineMissing,
    Failed { detail: String },
}

impl Answer {
    /// The answer as one JSON line, newline included (the Windows window writes it).
    #[cfg(any(windows, test))]
    #[must_use]
    pub fn line(&self) -> String {
        let wire = match self {
            Self::Token(token) => Wire::Token {
                token: token.as_str().to_owned(),
            },
            Self::Cancelled => Wire::Cancelled,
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
            Wire::Token { token } if token.is_empty() => return Err("the answer has an empty token".to_owned()),
            Wire::Token { token } => Self::Token(Token::new(token)),
            Wire::Cancelled => Self::Cancelled,
            Wire::EngineMissing => Self::EngineMissing,
            Wire::Failed { detail } => Self::Failed(detail),
        })
    }

    /// The answer as the sign-in's result.
    ///
    /// # Errors
    /// The [`SignInError`] the answer stands for.
    pub fn into_result(self) -> Result<Token, SignInError> {
        match self {
            Self::Token(token) => Ok(token),
            Self::Cancelled => Err(SignInError::Cancelled),
            Self::EngineMissing => Err(SignInError::EngineMissing),
            Self::Failed(detail) => Err(SignInError::Failed(detail)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_line_round_trips_and_ends_with_newline() {
        let line = Answer::Token(Token::new("abc".into())).line();
        assert!(line.ends_with('\n'));
        assert_eq!(Answer::parse(&line), Ok(Answer::Token(Token::new("abc".into()))));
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
            Answer::Token(Token::new("t".into()))
                .into_result()
                .map(|t| t.as_str().to_owned()),
            Ok("t".into())
        );
    }
}
