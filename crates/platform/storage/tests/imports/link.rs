/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:59:00.000000
+ Revised: 	2026/12/25 00:04:28.103078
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

#[test]
fn a_merge_keeps_what_the_person_entered_on_the_copy() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let copy = store.create_imported_event(&gathered(2)).expect("copy").id;
    let placed = EventChange {
        placement: Some(Some(3)),
        ..EventChange::default()
    };
    store.update_event(copy, &placed).expect("placed");
    lost_and_noted(&mut store, copy);
    let manual_id = typed(&mut store, 1);

    let merged = store.merge_into_manual(copy, manual_id).expect("merged");
    assert_eq!(merged.placement, Some(3), "the hand-made event had none");
    assert_eq!(merged.rounds[0].notes, "tight game");
    // and a refresh leaves all of it: TCG+ says 5th, and a win in round 1
    let refreshed = store.merge_imported_event(manual_id, &gathered(2)).expect("refreshed");
    assert_eq!(refreshed.placement, Some(3));
    assert_eq!(refreshed.rounds[0].notes, "tight game");
    assert_eq!(refreshed.rounds[0].games[0].result, Some(GameResult::Loss));
    assert_eq!(refreshed.rounds[1].games[0].result, Some(GameResult::Win));
}

#[test]
fn a_link_keeps_the_opponents_name_typed_on_a_hand_made_round() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = typed(&mut store, 1);
    let at = RoundAt {
        event_id: id,
        round_no: 1,
    };
    let named = RoundChange {
        opponent_name: Some("Sam".into()),
        ..RoundChange::default()
    };
    store.update_round(at, &named).expect("named");
    let linked = store.link_imported_event(id, &gathered(1)).expect("linked");
    assert_eq!(linked.rounds[0].opponent_name.as_deref(), Some("Sam"));
    assert_eq!(linked.rounds[0].opponent_member.as_deref(), Some("1000001"));
}

#[test]
fn a_round_added_by_hand_on_the_copy_stays_the_persons_after_a_merge() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let copy = store.create_imported_event(&gathered(1)).expect("copy").id;
    let by_hand = NewRound {
        opponent: Some(OTHER.into()),
        kind: Kind::Swiss,
        best_of: Some(1),
    };
    store.add_round(copy, &by_hand).expect("added");
    let manual_id = typed(&mut store, 0);
    store.merge_into_manual(copy, manual_id).expect("merged");
    // TCG+ publishes a round 2 of its own
    let refreshed = store.merge_imported_event(manual_id, &gathered(2)).expect("refreshed");
    let second = &refreshed.rounds[1];
    assert_eq!(second.source, Source::Manual);
    assert_eq!(second.opponent.as_ref().map(|l| l.code.as_str()), Some(OTHER));
}

#[test]
fn a_merge_keeps_the_notes_of_both_events() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let copy = store.create_imported_event(&gathered(1)).expect("copy").id;
    let noted = EventChange {
        notes: Some("the copy's notes".into()),
        ..EventChange::default()
    };
    store.update_event(copy, &noted).expect("noted");
    let manual_id = typed(&mut store, 0);
    let merged = store.merge_into_manual(copy, manual_id).expect("merged");
    assert_eq!(merged.notes, "my notes\nthe copy's notes");
}

/// Regression: the copy's rounds were a number too low after one was deleted, so round 3's opponent went onto round 2,
/// and the next refresh made four rounds of three.
#[test]
fn a_copy_with_a_deleted_round_merges_onto_the_rounds_with_the_same_opponents() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let mut event = gathered(3);
    for (round, name) in event.rounds.iter_mut().zip(["Ana", "Bea", "Cid"]) {
        round.opponent_name = Some(name.into());
        round.opponent_member = Some(format!("member {name}"));
    }
    let copy = store.create_imported_event(&event).expect("copy").id;
    store
        .replace_standings(copy, 3, &[row(1, 1, "After 3")])
        .expect("saved");
    let manual_id = typed(&mut store, 3);
    for (round_no, name) in [(1, "ana"), (2, "bea"), (3, "cid")] {
        let named = RoundChange {
            opponent_name: Some(name.into()),
            notes: Some(format!("against {name}")),
            ..RoundChange::default()
        };
        let event_id = manual_id;
        store
            .update_round(RoundAt { event_id, round_no }, &named)
            .expect("named");
    }
    let second = RoundAt {
        event_id: copy,
        round_no: 2,
    };
    store.delete_round(second).expect("deleted");
    let merged = store.merge_into_manual(copy, manual_id).expect("merged");
    let members = |event: &timtapper_events::Event| -> Vec<Option<String>> {
        event.rounds.iter().map(|r| r.opponent_member.clone()).collect()
    };
    let member = |name: &str| Some(format!("member {name}"));
    assert_eq!(members(&merged), [member("Ana"), None, member("Cid")]);
    assert_eq!(store.standings(manual_id, 3).expect("standings").len(), 1);

    let refreshed = store.merge_imported_event(manual_id, &event).expect("refreshed");
    assert_eq!(refreshed.rounds.len(), 3);
    let notes: Vec<_> = refreshed.rounds.iter().map(|r| r.notes.as_str()).collect();
    assert_eq!(notes, ["against ana", "against bea", "against cid"]);
}
