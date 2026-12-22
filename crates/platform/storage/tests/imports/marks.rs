/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:45.643016
+ Revised: 	2026/12/22 17:46:28.752909
*/

//! The person's marks: a field is marked when a change really changes it, on a gathered row only, and never twice over.

use std::collections::BTreeSet;

use timtapper_events::{EventChange, EventField, EventStore, GameChange, GameResult, RoundAt, RoundChange, RoundField};
use timtapper_storage::SqliteStore;

use super::harness::{OTHER, gathered, manual, store_in};

fn stored(store: &mut SqliteStore) -> i64 {
    store.create_imported_event(&gathered(1)).expect("created").id
}

#[test]
fn a_change_to_a_gathered_event_marks_the_field_it_changes() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store);
    let renamed = store
        .update_event(
            id,
            &EventChange {
                name: Some("Mine".into()),
                ..EventChange::default()
            },
        )
        .expect("changed");
    assert_eq!(renamed.user_set, BTreeSet::from([EventField::Name]));
}

#[test]
fn a_change_that_keeps_the_value_marks_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store);
    let same = store
        .update_event(
            id,
            &EventChange {
                name: Some("Store Treasure Cup".into()),
                placement: Some(Some(5)),
                ..EventChange::default()
            },
        )
        .expect("saved");
    assert!(same.user_set.is_empty(), "the same values are not the person's edit");
}

#[test]
fn a_manual_event_is_never_marked() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let typed = store.create_event(&manual()).expect("created").id;
    let renamed = store
        .update_event(
            typed,
            &EventChange {
                name: Some("Renamed".into()),
                ..EventChange::default()
            },
        )
        .expect("changed");
    assert!(renamed.user_set.is_empty());
}

#[test]
fn a_round_change_marks_the_kind_opponent_and_games_it_changes() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store);
    let at = RoundAt {
        event_id: id,
        round_no: 1,
    };
    let picked = store
        .update_round(
            at,
            &RoundChange {
                opponent: Some(Some(OTHER.into())),
                ..RoundChange::default()
            },
        )
        .expect("picked");
    assert_eq!(picked.user_set, BTreeSet::from([RoundField::Opponent]));
    let game = store
        .update_game(
            at,
            1,
            &GameChange {
                result: Some(Some(GameResult::Loss)),
                ..GameChange::default()
            },
        )
        .expect("corrected");
    assert_eq!(
        game.user_set,
        BTreeSet::from([RoundField::Opponent, RoundField::Results(1)])
    );
}

#[test]
fn a_game_saved_with_its_own_value_marks_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store);
    let at = RoundAt {
        event_id: id,
        round_no: 1,
    };
    let saved = store
        .update_game(
            at,
            1,
            &GameChange {
                result: Some(Some(GameResult::Win)),
                ..GameChange::default()
            },
        )
        .expect("saved");
    assert!(saved.user_set.is_empty(), "W was already there");
}

#[test]
fn a_mark_goes_with_its_event_and_no_other() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let first = stored(&mut store);
    let second = store
        .create_imported_event(&{
            let mut other = gathered(1);
            other.tcg_plus_event_id = 7;
            other
        })
        .expect("created")
        .id;
    store
        .update_event(
            first,
            &EventChange {
                notes: Some("mine".into()),
                ..EventChange::default()
            },
        )
        .expect("marked");
    store
        .update_event(
            second,
            &EventChange {
                notes: Some("mine too".into()),
                ..EventChange::default()
            },
        )
        .expect("marked");
    store.delete_event(first).expect("deleted");
    let kept = store.event(second).expect("reads");
    assert_eq!(
        kept.user_set,
        BTreeSet::from([EventField::Notes]),
        "the other event keeps its mark"
    );
    assert!(store.event(first).is_err());
}
