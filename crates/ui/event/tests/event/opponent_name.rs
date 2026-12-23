/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:59:36.443545
+ Revised: 	2026/12/23 00:59:36.443545
*/

//! The opponent's name in a round's editor (item 47): the field with the stored name and its TCG+ tag, the suggestions
//! the names stored make (most played first), the head showing a typed name, and an edit saved or kept as it was.
//! Names are fake.

use timtapper_events::{EventStore, Kind, NewRound, RoundChange};
use timtapper_prefs::OPEN_ROUNDS;
use timtapper_ui_shared::SettingsStore;
use timtapper_ui_shared::test_support::Setup;

use crate::harness::{after, page, stored, with_event};
use crate::opponent_head::{gathered, imported_with};

/// The part of `html` from the first element with test id `from` up to the first with test id `to`.
fn between<'a>(html: &'a str, from: &str, to: &str) -> &'a str {
    let start = html.find(&format!("data-testid=\"{from}\"")).expect("the element");
    let end = html.find(&format!("data-testid=\"{to}\"")).expect("the element");
    &html[start..end]
}

/// Keeps round `round_no` of event `id` open, as the page reads it on its first draw.
fn open(setup: &Setup, id: i64, round_no: u32) {
    setup
        .settings
        .set(OPEN_ROUNDS, &format!("{id}:{round_no}"))
        .expect("kept");
}

/// A manual event with a round per `names` (the opponent's name typed on each, none for `None`), round 1 open.
fn with_named_rounds(names: &[Option<&str>]) -> (Setup, i64) {
    let (setup, id) = with_event("Sunday locals");
    let mut store = setup.store.clone();
    for name in names {
        store
            .add_round(
                id,
                &NewRound {
                    opponent: Some("OP01-024".into()),
                    kind: Kind::Swiss,
                    best_of: None,
                },
            )
            .expect("round");
        let round_no = u32::try_from(store.event(id).expect("reads").rounds.len()).expect("a round count");
        if let Some(name) = name {
            store
                .update_round(
                    timtapper_events::RoundAt { event_id: id, round_no },
                    &RoundChange {
                        opponent_name: Some((*name).into()),
                        ..RoundChange::default()
                    },
                )
                .expect("named");
        }
    }
    open(&setup, id, 1);
    (setup, id)
}

#[test]
fn an_open_round_shows_its_stored_name_in_the_field_with_no_tag() {
    let (setup, id) = with_named_rounds(&[Some("Alex Tester")]);
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"opponent-name-field\""), "{html}");
    assert!(html.contains("value=\"Alex Tester\""), "{html}");
    assert!(
        !between(&html, "opponent-name-field", "opponent-name-input").contains("tcg-tag"),
        "{html}"
    );
}

#[test]
fn a_name_tcg_plus_gave_carries_its_tag_in_the_field() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    open(&setup, id, 1);
    let html = page(&setup, id);
    assert!(
        between(&html, "opponent-name-field", "opponent-name-input").contains("tcg-tag"),
        "{html}"
    );
}

#[test]
fn the_suggestions_list_the_stored_names_most_played_first() {
    let (setup, id) = with_named_rounds(&[Some("Sam Oak"), Some("Alex Tester"), Some("Alex Tester"), None]);
    open(&setup, id, 4);
    let html = page(&setup, id);
    let alex = html.find("<option value=\"Alex Tester\"").expect("offered");
    let sam = html.find("<option value=\"Sam Oak\"").expect("offered");
    assert!(alex < sam, "the name played twice comes first: {html}");
}

#[test]
fn each_round_has_its_own_suggestions_list() {
    let (setup, id) = with_named_rounds(&[None]);
    let html = page(&setup, id);
    assert!(html.contains("id=\"opponent-suggestions-1\""), "{html}");
    assert!(html.contains("list=\"opponent-suggestions-1\""), "{html}");
}

#[test]
fn the_head_shows_a_typed_name_as_the_round_title() {
    let (setup, id) = with_named_rounds(&[Some("Alex Tester")]);
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"named-opponent\""), "{html}");
    assert!(html.contains("data-testid=\"opponent-name\""), "{html}");
    assert!(html.contains("aria-label=\"Round 1, Alex Tester\""), "{html}");
}

#[test]
fn a_bye_has_no_name_field() {
    let (setup, id) = with_event("Sunday locals");
    let mut store = setup.store.clone();
    store
        .add_round(
            id,
            &NewRound {
                opponent: None,
                kind: Kind::Bye,
                best_of: None,
            },
        )
        .expect("bye");
    open(&setup, id, 1);
    let html = page(&setup, id);
    assert!(!html.contains("data-testid=\"opponent-name-field\""), "{html}");
}

#[test]
fn a_typed_name_is_saved_from_the_round_editor() {
    let (setup, id) = with_named_rounds(&[None]);
    let _ = after(&setup, id, |h| {
        assert!(h.edits.round_opponent_name(1, "  Typed Name "));
    });
    assert_eq!(
        stored(&setup, id).rounds[0].opponent_name.as_deref(),
        Some("Typed Name")
    );
}

#[test]
fn editing_a_tcg_plus_name_drops_its_tag_and_keeps_the_new_name() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    open(&setup, id, 1);
    let html = after(&setup, id, |h| {
        assert!(h.edits.round_opponent_name(1, "My Spelling"));
    });
    assert_eq!(
        stored(&setup, id).rounds[0].opponent_name.as_deref(),
        Some("My Spelling")
    );
    assert!(
        !between(&html, "opponent-name-field", "opponent-name-input").contains("tcg-tag"),
        "{html}"
    );
}
