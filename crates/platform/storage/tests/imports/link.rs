/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:59:00.000000
+ Revised: 	2026/12/22 23:59:00.000000
*/

//! Linking a hand-made event to the TCG+ event it is (item 48) and merging a TCG+ copy into a hand-made one (item 49):
//! the person's fields and round parts stay and are marked, TCG+'s values fill the rest, TCG+'s result wins a conflict,
//! hand-made rounds TCG+ lacks stay, the id is kept, a refresh leaves what the person had, and an undo puts it all back.

use timtapper_events::{
    EventChange, EventStore, GameChange, GameResult, Kind, NewRound, Refusal, RoundAt, RoundChange, Source, StoreError,
};
use timtapper_storage::SqliteStore;

use super::harness::{LEADER, OTHER, REFRESHED, TCG_ID, gathered, manual, row, store_in};

/// A hand-made event on the TCG+ event's day, with `rounds` rounds of its own (the first one a loss, the leader's notes
/// written, and a store named by the person).
fn typed(store: &mut SqliteStore, rounds: u32) -> i64 {
    let id = store.create_event(&manual()).expect("created").id;
    store
        .update_event(
            id,
            &EventChange {
                date: Some("2026-12-20".into()),
                notes: Some("my notes".into()),
                leader: Some(Some(OTHER.into())),
                ..EventChange::default()
            },
        )
        .expect("updated");
    for _ in 0..rounds {
        store
            .add_round(
                id,
                &NewRound {
                    opponent: Some(OTHER.into()),
                    kind: Kind::Swiss,
                    best_of: Some(1),
                },
            )
            .expect("round added");
    }
    id
}

#[test]
fn a_link_keeps_the_persons_fields_and_fills_the_rest() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 0);
    let linked = store.link_imported_event(id, &gathered(0)).expect("linked");
    assert_eq!(linked.id, id, "the id is kept");
    assert_eq!(linked.source, Source::TcgPlus);
    assert_eq!(linked.tcg_plus_event_id, Some(TCG_ID));
    assert_eq!(linked.refreshed_at.as_deref(), Some(REFRESHED));
    assert_eq!(linked.notes, "my notes", "the notes the person wrote stay");
    assert_eq!(
        linked.leader.map(|l| l.code),
        Some(OTHER.to_owned()),
        "the leader the person picked stays"
    );
    assert_eq!(linked.placement, Some(5), "an empty field takes TCG+'s value");
    assert_eq!(linked.players, Some(24));
    assert!(linked.user_set.contains(&timtapper_events::EventField::Notes));
    assert!(linked.user_set.contains(&timtapper_events::EventField::Leader));
    assert!(!linked.user_set.contains(&timtapper_events::EventField::Placement));
}

/// Round 1 of event `id` has the person's opponent and notes, and a loss the person entered.
fn lost_and_noted(store: &mut SqliteStore, id: i64) {
    store
        .update_round(
            RoundAt {
                event_id: id,
                round_no: 1,
            },
            &RoundChange {
                opponent: Some(Some(OTHER.into())),
                notes: Some("tight game".into()),
                ..RoundChange::default()
            },
        )
        .expect("round changed");
    store
        .update_game(
            RoundAt {
                event_id: id,
                round_no: 1,
            },
            1,
            &GameChange {
                result: Some(Some(GameResult::Loss)),
                ..GameChange::default()
            },
        )
        .expect("game changed");
}

#[test]
fn a_link_converts_matching_rounds_and_tcg_plus_wins_a_result_conflict() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 1);
    lost_and_noted(&mut store, id);
    let linked = store.link_imported_event(id, &gathered(2)).expect("linked");
    let first = &linked.rounds[0];
    assert_eq!(first.source, Source::TcgPlus, "the round becomes TCG+'s");
    assert_eq!(first.table_no.as_deref(), Some("1"), "the table is TCG+'s");
    assert_eq!(first.opponent_name.as_deref(), Some("Sample Player"));
    assert_eq!(
        first.opponent.as_ref().map(|l| l.code.as_str()),
        Some(OTHER),
        "the opponent the person picked stays"
    );
    assert_eq!(first.notes, "tight game");
    assert_eq!(
        first.games[0].result,
        Some(GameResult::Win),
        "TCG+'s result wins the conflict"
    );
    assert_eq!(linked.rounds.len(), 2, "TCG+'s missing round is added");
    assert_eq!(linked.rounds[1].source, Source::TcgPlus);
}

#[test]
fn hand_made_rounds_tcg_plus_lacks_stay_as_the_persons() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 3);
    let linked = store.link_imported_event(id, &gathered(2)).expect("linked");
    assert_eq!(linked.rounds.len(), 3);
    assert_eq!(
        linked.rounds[2].source,
        Source::Manual,
        "an extra round typed by hand stays the person's"
    );
}

#[test]
fn a_refresh_after_a_link_writes_nothing_the_person_had() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 0);
    store.link_imported_event(id, &gathered(0)).expect("linked");
    let mut changed = gathered(0);
    changed.notes = "from TCG+".into();
    changed.leader = Some(LEADER.into());
    changed.name = "Renamed at TCG+".into();
    let after = store.merge_imported_event(id, &changed).expect("refreshed");
    assert_eq!(after.notes, "my notes");
    assert_eq!(after.leader.map(|l| l.code), Some(OTHER.to_owned()));
    assert_eq!(after.name, "Typed by hand", "the name the person typed stays");
}

#[test]
fn a_link_refuses_an_event_already_from_tcg_plus() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    store.create_imported_event(&gathered(0)).expect("created");
    let id = typed(&mut store, 0);
    let error = store.link_imported_event(id, &gathered(0)).expect_err("refused");
    assert_eq!(error, StoreError::Refused(Refusal::AlreadyImported(TCG_ID)));
}

#[test]
fn an_undo_puts_the_event_back_exactly_with_its_standings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 1);
    store
        .replace_standings(id, 1, &[row(1, 1, "Alpha")])
        .expect("standings saved");
    let before = store.snapshot(id).expect("snapshot");
    store.link_imported_event(id, &gathered(2)).expect("linked");
    store.restore(std::slice::from_ref(&before)).expect("restored");
    assert_eq!(store.event(id).expect("event"), before.event);
    assert_eq!(store.standings(id, 1).expect("standings").len(), 1);
    assert_eq!(store.event_by_tcg_plus_id(TCG_ID).expect("reads"), None);
}

#[test]
fn a_merge_into_a_hand_made_event_deletes_the_copy_and_undo_brings_both_back() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let existing = store.events().expect("events").len();
    let copy = store.create_imported_event(&gathered(2)).expect("copy").id;
    let manual_id = typed(&mut store, 0);
    let before = [
        store.snapshot(manual_id).expect("snap"),
        store.snapshot(copy).expect("snap"),
    ];
    let merged = store.merge_into_manual(copy, manual_id).expect("merged");
    assert_eq!(merged.id, manual_id);
    assert_eq!(
        store.events().expect("events").len(),
        existing + 1,
        "one event, counted once"
    );
    store.restore(&before).expect("restored");
    assert_eq!(store.events().expect("events").len(), existing + 2);
    assert_eq!(store.event(copy).expect("copy").source, Source::TcgPlus);
}
