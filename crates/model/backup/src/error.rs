/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.147988
+ Revised: 	2026/12/20 10:30:39.134394
*/

//! Why a file is not a valid backup: the Python app's message templates (`backup/json_backup.py`), with their
//! values apart so the message can be read in any language ([`BackupError::translated`]).

/// The file is not a valid timtapper backup; the message says which event, round or game is wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", fill(template, values))]
pub struct BackupError {
    /// The message with `{name}` placeholders, as the translation tables key it.
    pub template: String,
    /// Each placeholder's value.
    pub values: Vec<(String, String)>,
}

impl BackupError {
    /// A message with no values.
    #[must_use]
    pub fn new(template: &str) -> Self {
        Self::with(template, &[])
    }

    /// A message and its placeholders' values.
    #[must_use]
    pub fn with(template: &str, values: &[(&str, &str)]) -> Self {
        Self {
            template: template.to_owned(),
            values: values.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
        }
    }

    /// The message in the reader's language: `tr` looks up the template, the values are filled in after.
    #[must_use]
    pub fn translated(&self, tr: &dyn Fn(&str) -> String) -> String {
        fill(&tr(&self.template), &self.values)
    }
}

/// Fills the placeholders of `text` in one pass, so a value from the file that looks like one is shown as it is.
fn fill(text: &str, values: &[(String, String)]) -> String {
    let values: Vec<(&str, &str)> = values.iter().map(|(name, value)| (&**name, &**value)).collect();
    timtapper_i18n::fill(text, &values)
}

/// Where in the file a value sits: event, round and game numbers counted from 1.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct At {
    pub event: usize,
    pub round: Option<usize>,
    pub game: Option<usize>,
}

impl At {
    /// `what` (a template) said of this place, e.g. "event {event}, round {round}: expected an object".
    pub fn fail(self, what: &str, values: &[(&str, &str)]) -> BackupError {
        let round = if self.round.is_some() { ", round {round}" } else { "" };
        let game = if self.game.is_some() { ", game {game}" } else { "" };
        let mut error = BackupError::with(&format!("event {{event}}{round}{game}: {what}"), values);
        let place = [("event", Some(self.event)), ("round", self.round), ("game", self.game)];
        for (name, n) in place {
            if let Some(n) = n {
                error.values.push((name.to_owned(), n.to_string()));
            }
        }
        error
    }
}
