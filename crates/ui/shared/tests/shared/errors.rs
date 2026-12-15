/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.487685
+ Revised: 	2026/12/15 14:04:37.664752
*/

//! Every refusal and store failure reads as a translated sentence, never the raw English error.

use timtapper_events::{Refusal, StoreError};
use timtapper_i18n::Lang;
use timtapper_ui_shared::{reason_text, refusal_reason, store_error_sentence};

fn every_refusal() -> Vec<Refusal> {
    vec![
        Refusal::NameRequired,
        Refusal::NameTooLong,
        Refusal::InvalidDate,
        Refusal::InvalidPlacement,
        Refusal::InvalidPlayers,
        Refusal::PlacementPastPlayers {
            placement: 9,
            players: 8,
        },
        Refusal::UnknownLeader("OP99-001".into()),
        Refusal::UnknownSet("OP-99".into()),
        Refusal::TooManyRounds,
        Refusal::InvalidBestOf,
        Refusal::ByeHasNoOpponent,
        Refusal::OpponentRequired,
        Refusal::ByeHasNoGames,
        Refusal::NoSuchGame { game_no: 3, best_of: 1 },
        Refusal::EventNotFound(7),
        Refusal::RoundNotFound {
            event_id: 7,
            round_no: 2,
        },
    ]
}

/// The text in Spanish and in Galician each differs from `english` and keeps no `{placeholder}` unfilled; `text`
/// makes it for a language.
fn assert_translated_in_each(label: &str, english: &str, text: impl Fn(Lang) -> String) {
    for lang in [Lang::Es, Lang::Gl] {
        let translated = text(lang);
        assert_ne!(translated, english, "{label} untranslated in {lang:?}");
        assert!(
            !translated.contains('{'),
            "{label} in {lang:?} keeps a placeholder: {translated}"
        );
    }
}

#[test]
fn every_refusal_is_translated_with_its_values_filled_in() {
    for refusal in every_refusal() {
        let english = refusal_reason(&refusal, &|s: &str| s.to_owned());
        assert_translated_in_each(&format!("{refusal:?}"), &english, |lang| {
            refusal_reason(&refusal, &|s: &str| lang.translate(s))
        });
        assert!(!english.contains('{'), "{english}");
    }
}

/// The store failures that are not a refusal, one of each kind a screen can meet.
fn store_failures() -> [StoreError; 3] {
    [
        StoreError::Refused(Refusal::NameRequired),
        StoreError::Database("disk I/O error".into()),
        StoreError::Incompatible("schema 0099".into()),
    ]
}

#[test]
fn every_store_failure_is_a_sentence_in_every_language() {
    for failure in &store_failures() {
        let english = store_error_sentence(failure, &|s: &str| s.to_owned());
        assert_ne!(english, failure.to_string(), "the raw error leaks: {english}");
        assert_translated_in_each(&format!("{failure:?}"), &english, |lang| {
            store_error_sentence(failure, &|s: &str| lang.translate(s))
        });
    }
}

/// Every reason the updater and the update installers give, as they give it.
const UPDATE_REASONS: &[&str] = &[
    "the check crashed",
    "the download stopped",
    "the download was cancelled",
    "no permission",
    "the update failed with administrator rights",
    "the update with administrator rights took too long, and may still finish on its own: restart timtapper later",
    "the folder isn't writable",
    "allow timtapper to install apps, then try again",
    "the update changed after it was checked",
    "the file couldn't be saved (Access is denied. (os error 5))",
    "the request timed out",
    "the server couldn't be found",
    "the connection failed",
    "the secure connection failed",
    "the download was too slow",
    "the file was too large",
    "the server answered 503",
];

#[test]
fn every_update_reason_is_translated_in_every_language() {
    for reason in UPDATE_REASONS {
        let english = reason_text(reason, &|s: &str| s.to_owned());
        assert_translated_in_each(reason, &english, |lang| {
            reason_text(reason, &|s: &str| lang.translate(s))
        });
    }
}

#[test]
fn an_unknown_update_reason_points_to_the_log_instead_of_leaking() {
    let raw = r"C:\Users\someone\AppData: os error 32";
    let text = reason_text(raw, &|s: &str| s.to_owned());
    assert_eq!(text, "this device reported an error (the details are in the log)");
    let saved = reason_text("the file couldn't be saved (os error 5)", &|s: &str| s.to_owned());
    assert_eq!(saved, "the file couldn't be saved");
}
