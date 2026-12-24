/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.972051
+ Revised: 	2026/12/25 00:04:29.837375
*/

//! The sentence a person reads when the store refuses or fails: one per [`Refusal`] and [`StoreError`] variant, in
//! their language, worded as the Python app's `EventError` texts (the Python app's (1.5.0) `events/repository.py`)
//! inside its "Could not …" lines. Screens show these, never an error's own `Display` text, which is English and meant
//! for the log. A database failure's detail (SQLite's or the OS's English) is in no sentence: the code that meets the
//! error logs it, once, with its `error` field.

use std::cell::RefCell;

use timtapper_events::{COUNT_MAX, EVENT_NAME_MAX, OPPONENT_NAME_MAX, Refusal, STORE_MAX, StoreError};
use timtapper_i18n::{Translate, fill};

/// What went wrong with a change, as one translated sentence: "Could not save: `<reason>`".
#[must_use]
pub fn store_error_sentence(error: &StoreError, tr: Translate<'_>) -> String {
    match error {
        StoreError::Refused(refusal) => fill(
            &tr("Could not save: {error}"),
            &[("error", &refusal_reason(refusal, tr))],
        ),
        StoreError::Database(_) => tr("Could not save the change."),
        StoreError::Incompatible(_) => tr("timtapper could not open its database."),
        StoreError::Newer(_) => tr("Your data was saved by a newer version of timtapper. Update timtapper to open it."),
        StoreError::Stale => tr(
            "Your data changed in another tab, so this tab stopped saving. Reload this tab to see it; changes made here since are not kept.",
        ),
        StoreError::Older(revision) => fill(
            &tr(
                "Your data is from an old version of timtapper (revision {revision}). Open it once in timtapper 1.5 first, then here.",
            ),
            &[("revision", revision)],
        ),
    }
}

/// What went wrong reading the data, as one translated sentence. A failed read changed nothing, so it never reads
/// "Could not save the change"; the other failures read as [`store_error_sentence`] words them.
#[must_use]
pub fn read_error_sentence(error: &StoreError, tr: Translate<'_>) -> String {
    match error {
        StoreError::Database(_) => tr("Could not read the data."),
        other => store_error_sentence(other, tr),
    }
}

/// What went wrong opening the database, as one translated sentence. A database that couldn't be opened was never a
/// failed save, so it never reads "Could not save the change"; the other failures read as [`store_error_sentence`]
/// words them.
#[must_use]
pub fn open_error_sentence(error: &StoreError, tr: Translate<'_>) -> String {
    match error {
        StoreError::Database(_) => open_failed_with(OpenNextStep::for_target(), tr),
        other => store_error_sentence(other, tr),
    }
}

/// The sentence for a database that won't open, with the step the person can take next.
#[must_use]
pub fn open_failed_sentence(tr: Translate<'_>) -> String {
    open_failed_with(OpenNextStep::for_target(), tr)
}

/// What a person can do when the database won't open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenNextStep {
    /// Windows and Android: another copy of the app may hold the data.
    CloseOtherCopy,
    /// The web: the page is the thing to start again.
    ReloadPage,
}

impl OpenNextStep {
    /// The step for the platform this build runs on.
    #[must_use]
    pub fn for_target() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::ReloadPage
        } else {
            Self::CloseOtherCopy
        }
    }
}

/// "timtapper could not open its database." and the next step, as one notice.
fn open_failed_with(next: OpenNextStep, tr: Translate<'_>) -> String {
    let failed = tr("timtapper could not open its database.");
    let step = match next {
        OpenNextStep::CloseOtherCopy => tr("Close any other copy of Timtapper, then start it again."),
        OpenNextStep::ReloadPage => tr("Reload the page to try again."),
    };
    join_sentences(&failed, &step)
}

/// Two sentences told as one notice: the first gets a full stop when its wording has none (the error sentences don't
/// end in one), then a space and the second. Each part is already translated, so the joiner is the same in every
/// language.
#[must_use]
pub fn join_sentences(first: &str, second: &str) -> String {
    if first.ends_with('.') {
        format!("{first} {second}")
    } else {
        format!("{first}. {second}")
    }
}

/// Why a change was refused, translated, as the Python app words it (the reason alone, no "Could not save").
#[must_use]
pub fn refusal_reason(refusal: &Refusal, tr: Translate<'_>) -> String {
    let max = COUNT_MAX.to_string();
    match refusal {
        Refusal::NameRequired => tr("event name is required"),
        Refusal::NameTooLong | Refusal::OpponentNameTooLong | Refusal::StoreTooLong => name_length_reason(refusal, tr),
        Refusal::InvalidDate => tr("date must be a date"),
        Refusal::InvalidPlacement => fill(
            &tr("placement must be a whole number from 1 to {max}"),
            &[("max", &max)],
        ),
        Refusal::InvalidPlayers => fill(&tr("players must be a whole number from 1 to {max}"), &[("max", &max)]),
        Refusal::PlacementPastPlayers { placement, players } => fill(
            &tr("placement {placement} is past the {players} players"),
            &[("placement", &placement.to_string()), ("players", &players.to_string())],
        ),
        Refusal::UnknownLeader(code) => fill(&tr("unknown leader id {leader_id}"), &[("leader_id", code)]),
        Refusal::UnknownSet(code) => fill(&tr("unknown set {code!r}"), &[("code!r", &quoted(code))]),
        Refusal::TooManyRounds => fill(
            &tr("an event has at most {max} rounds"),
            &[("max", &timtapper_events::ROUNDS_MAX.to_string())],
        ),
        Refusal::InvalidBestOf => tr("best_of must be 1 or 3"),
        Refusal::ByeHasNoOpponent => tr("a bye has no opponent"),
        Refusal::NotedGamesWouldBeDropped => tr("the change drops games that hold a result or a turn order"),
        Refusal::OpponentRequired => tr("a played round needs an opponent"),
        Refusal::ByeHasNoGames => tr("a bye has no games"),
        Refusal::NoSuchGame { game_no, best_of } => fill(
            &tr("game {game_no} is not part of a best of {best_of}"),
            &[("game_no", &game_no.to_string()), ("best_of", &best_of.to_string())],
        ),
        Refusal::EventNotFound(id) => fill(&tr("event {event_id} not found"), &[("event_id", &id.to_string())]),
        Refusal::AlreadyImported(id) => event_refusal(&tr("event {event_id} from Bandai TCG+ is already stored"), *id),
        Refusal::NotFromTcgPlus(id) => event_refusal(&tr("event {event_id} was not gathered from Bandai TCG+"), *id),
        Refusal::RoundNotFound { round_no, .. } => fill(
            &tr("round {round_id} not found"),
            &[("round_id", &round_no.to_string())],
        ),
    }
}

/// The text of a name past its limit: the event's, the opponent's or the store's.
fn name_length_reason(refusal: &Refusal, tr: Translate<'_>) -> String {
    match refusal {
        Refusal::OpponentNameTooLong => fill(
            &tr("opponent's name is longer than {max} characters"),
            &[("max", &OPPONENT_NAME_MAX.to_string())],
        ),
        Refusal::StoreTooLong => fill(
            &tr("store is longer than {max} characters"),
            &[("max", &STORE_MAX.to_string())],
        ),
        _ => fill(
            &tr("event name is longer than {max} characters"),
            &[("max", &EVENT_NAME_MAX.to_string())],
        ),
    }
}

/// A refusal's text naming an event by its id.
fn event_refusal(text: &str, id: i64) -> String {
    fill(text, &[("event_id", &id.to_string())])
}

/// `text` in single quotes, as Python's `{value!r}` shows a string.
fn quoted(text: &str) -> String {
    format!("'{text}'")
}

#[cfg(test)]
mod tests {
    use timtapper_events::StoreError;

    use super::{
        OpenNextStep, join_sentences, open_error_sentence, open_failed_sentence, open_failed_with, read_error_sentence,
        store_error_sentence,
    };

    fn english(s: &str) -> String {
        s.to_owned()
    }

    #[test]
    fn two_sentences_are_joined_with_a_full_stop_unless_the_first_has_one() {
        assert_eq!(
            join_sentences("Could not read the data.", "The name stays as it is."),
            "Could not read the data. The name stays as it is."
        );
        assert_eq!(join_sentences("Done.", "Next."), "Done. Next.");
    }

    #[test]
    fn a_failed_read_is_not_worded_as_a_failed_save() {
        let database = StoreError::Database("disk gone".into());
        assert_eq!(read_error_sentence(&database, &english), "Could not read the data.");
        assert_eq!(store_error_sentence(&database, &english), "Could not save the change.");
    }

    #[test]
    fn a_database_that_will_not_open_is_not_worded_as_a_failed_save() {
        let database = StoreError::Database("disk gone".into());
        assert_eq!(
            open_error_sentence(&database, &english),
            open_failed_with(OpenNextStep::CloseOtherCopy, &english)
        );
        assert_eq!(
            open_error_sentence(&StoreError::Stale, &english),
            store_error_sentence(&StoreError::Stale, &english)
        );
    }

    #[test]
    fn a_database_that_will_not_open_says_the_next_step() {
        assert_eq!(
            open_failed_with(OpenNextStep::CloseOtherCopy, &english),
            "timtapper could not open its database. Close any other copy of Timtapper, then start it again."
        );
        assert_eq!(
            open_failed_with(OpenNextStep::ReloadPage, &english),
            "timtapper could not open its database. Reload the page to try again."
        );
        let database = StoreError::Database("disk gone".into());
        assert_eq!(open_error_sentence(&database, &english), open_failed_sentence(&english));
    }

    #[test]
    fn other_read_failures_keep_their_sentence() {
        let incompatible = StoreError::Incompatible("v9".into());
        assert_eq!(
            read_error_sentence(&incompatible, &english),
            store_error_sentence(&incompatible, &english)
        );
    }
}

/// The last read failure a screen logged. A screen draws again on every write, so a read that keeps failing is logged
/// once: [`FailureOnce::record`] says whether a failed read is a new failure (not the same error as the last one), and
/// a read that worked clears it, so the next failure is new. Its cell is not a signal: nothing redraws on it.
#[derive(Debug, Default)]
pub struct FailureOnce(RefCell<Option<String>>);

impl FailureOnce {
    /// The error of `read` when it is a new failure, else `None`; a successful read clears the last failure.
    #[must_use]
    pub fn record<'a, T>(&self, read: &'a Result<T, StoreError>) -> Option<&'a StoreError> {
        let Err(error) = read else {
            *self.0.borrow_mut() = None;
            return None;
        };
        let text = error.to_string();
        let mut last = self.0.borrow_mut();
        if last.as_deref() == Some(text.as_str()) {
            return None;
        }
        *last = Some(text);
        Some(error)
    }
}

#[cfg(test)]
mod failure_once_tests {
    use timtapper_events::StoreError;

    use super::FailureOnce;

    fn failed(text: &str) -> Result<u8, StoreError> {
        Err(StoreError::Database(text.into()))
    }

    #[test]
    fn the_same_failure_again_is_not_new() {
        let memory = FailureOnce::default();
        assert!(memory.record(&failed("locked")).is_some());
        assert!(memory.record(&failed("locked")).is_none());
        assert!(memory.record(&failed("locked")).is_none());
    }

    #[test]
    fn a_different_failure_is_new() {
        let memory = FailureOnce::default();
        assert!(memory.record(&failed("locked")).is_some());
        assert!(memory.record(&failed("no such table")).is_some());
    }

    #[test]
    fn a_good_read_clears_the_failure_so_the_next_one_is_new() {
        let memory = FailureOnce::default();
        assert!(memory.record(&failed("locked")).is_some());
        assert!(memory.record(&Ok(1)).is_none());
        assert!(memory.record(&failed("locked")).is_some());
    }
}
