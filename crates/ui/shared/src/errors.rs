/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.972051
+ Revised: 	2026/12/19 23:22:43.121341
*/

//! The sentence a person reads when the store refuses or fails: one per [`Refusal`] and [`StoreError`] variant, in
//! their language, worded as the Python app's `EventError` texts (the Python app's (1.5.0) `events/repository.py`)
//! inside its "Could not …" lines. Screens show these, never an error's own `Display` text, which is English and meant
//! for the log.

use timtapper_events::{COUNT_MAX, EVENT_NAME_MAX, Refusal, StoreError};
use timtapper_i18n::{Translate, fill};

/// What went wrong with a change, as one translated sentence: "Could not save: `<reason>`".
#[must_use]
pub fn store_error_sentence(error: &StoreError, tr: Translate<'_>) -> String {
    match error {
        StoreError::Refused(refusal) => fill(
            &tr("Could not save: {error}"),
            &[("error", &refusal_reason(refusal, tr))],
        ),
        StoreError::Database(detail) => fill(&tr("Could not save the change ({error})"), &[("error", detail)]),
        StoreError::Incompatible(detail) => fill(
            &tr("timtapper could not open its database: {error}"),
            &[("error", detail)],
        ),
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
        StoreError::Database(detail) => fill(&tr("Could not read the data ({error})"), &[("error", detail)]),
        other => store_error_sentence(other, tr),
    }
}

/// What went wrong opening the database, as one translated sentence. A database that couldn't be opened was never a
/// failed save, so it never reads "Could not save the change"; the other failures read as [`store_error_sentence`]
/// words them.
#[must_use]
pub fn open_error_sentence(error: &StoreError, tr: Translate<'_>) -> String {
    match error {
        StoreError::Database(detail) => fill(
            &tr("timtapper could not open its database: {error}"),
            &[("error", detail)],
        ),
        other => store_error_sentence(other, tr),
    }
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
        Refusal::NameTooLong => fill(
            &tr("event name is longer than {max} characters"),
            &[("max", &EVENT_NAME_MAX.to_string())],
        ),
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
        Refusal::RoundNotFound { round_no, .. } => fill(
            &tr("round {round_id} not found"),
            &[("round_id", &round_no.to_string())],
        ),
    }
}

/// `text` in single quotes, as Python's `{value!r}` shows a string.
fn quoted(text: &str) -> String {
    format!("'{text}'")
}

#[cfg(test)]
mod tests {
    use timtapper_events::StoreError;

    use super::{join_sentences, open_error_sentence, read_error_sentence, store_error_sentence};

    fn english(s: &str) -> String {
        s.to_owned()
    }

    #[test]
    fn two_sentences_are_joined_with_a_full_stop_unless_the_first_has_one() {
        assert_eq!(
            join_sentences("Could not read the data (names gone)", "The name stays as it is."),
            "Could not read the data (names gone). The name stays as it is."
        );
        assert_eq!(join_sentences("Done.", "Next."), "Done. Next.");
    }

    #[test]
    fn a_failed_read_is_not_worded_as_a_failed_save() {
        let database = StoreError::Database("disk gone".into());
        assert_eq!(
            read_error_sentence(&database, &english),
            "Could not read the data (disk gone)"
        );
        assert_eq!(
            store_error_sentence(&database, &english),
            "Could not save the change (disk gone)"
        );
    }

    #[test]
    fn a_database_that_will_not_open_is_not_worded_as_a_failed_save() {
        let database = StoreError::Database("disk gone".into());
        assert_eq!(
            open_error_sentence(&database, &english),
            "timtapper could not open its database: disk gone"
        );
        assert_eq!(
            open_error_sentence(&StoreError::Stale, &english),
            store_error_sentence(&StoreError::Stale, &english)
        );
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
