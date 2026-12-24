/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:45.877386
+ Revised: 	2026/12/25 00:04:28.137131
*/

//! Creating an event gathered from TCG+, finding it again, and merging a refresh into it: the fields and rounds the
//! person changed stay, everything else takes the refreshed value, and a merge marks nothing.

use timtapper_events::{
    EventChange, EventStore, GameChange, GameResult, Kind, NewRound, Refusal, RoundAt, RoundChange, Source, StoreError,
};
use timtapper_storage::SqliteStore;

use super::harness::{LEADER, OTHER, REFRESHED, TCG_ID, gathered, manual, round, row, store_in};

fn stored(store: &mut SqliteStore, rounds: u32) -> i64 {
    store.create_imported_event(&gathered(rounds)).expect("created").id
}

#[test]
fn a_gathered_event_is_created_whole_with_its_provenance() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let event = store.create_imported_event(&gathered(2)).expect("created");
    assert_eq!(event.source, timtapper_events::Source::TcgPlus);
    assert_eq!(event.tcg_plus_event_id, Some(TCG_ID));
    assert_eq!(event.refreshed_at.as_deref(), Some(REFRESHED));
    assert_eq!(event.leader.map(|l| l.code), Some(LEADER.to_owned()));
    assert!(event.user_set.is_empty(), "nothing is the person's yet");
    assert_eq!(event.rounds.len(), 2);
    let first = &event.rounds[0];
    assert_eq!(first.source, timtapper_events::Source::TcgPlus);
    assert_eq!(first.opponent, None, "leader to fill");
    assert_eq!(first.table_no.as_deref(), Some("1"));
    assert_eq!(first.opponent_name.as_deref(), Some("Sample Player"));
    assert_eq!(first.opponent_member.as_deref(), Some("1000001"));
    assert_eq!(first.games.len(), 1, "best of 1 holds one game");
    assert_eq!(first.games[0].result, Some(GameResult::Win));
}

#[test]
fn a_gathered_event_is_found_by_its_tcg_plus_id_and_a_manual_one_never_is() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 1);
    let found = store.event_by_tcg_plus_id(TCG_ID).expect("reads").expect("found");
    assert_eq!(found.id, id);
    assert!(store.event_by_tcg_plus_id(9).expect("reads").is_none());
    let typed = store.create_event(&manual()).expect("created");
    assert_eq!(typed.tcg_plus_event_id, None);
    assert_eq!(typed.source, timtapper_events::Source::Manual);
}

#[test]
fn the_same_tcg_plus_event_twice_is_refused_as_already_stored() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    stored(&mut store, 1);
    let error = store.create_imported_event(&gathered(1)).expect_err("refused");
    assert_eq!(error, StoreError::Refused(Refusal::AlreadyImported(TCG_ID)));
}

#[test]
fn a_refresh_writes_the_fields_the_person_did_not_change_and_keeps_the_rest() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 1);
    store
        .update_event(
            id,
            &EventChange {
                name: Some("My name for it".into()),
                ..EventChange::default()
            },
        )
        .expect("the person renames it");
    let mut incoming = gathered(1);
    incoming.name = "Name from TCG+".into();
    incoming.placement = Some(2);
    incoming.notes = "from TCG+".into();
    incoming.refreshed_at = "2026-12-21 09:00:00".into();
    let merged = store.merge_imported_event(id, &incoming).expect("merged");
    assert_eq!(merged.name, "My name for it", "the person's name stays");
    assert_eq!(merged.placement, Some(2), "TCG+'s placement is written");
    assert_eq!(merged.notes, "from TCG+", "an unmarked field takes the refreshed value");
    assert_eq!(merged.refreshed_at.as_deref(), Some("2026-12-21 09:00:00"));
    assert_eq!(merged.user_set.len(), 1, "the mark is kept");
}

#[test]
fn a_merge_keeps_a_round_the_person_marked_and_refreshes_its_table() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 1);
    let at = RoundAt {
        event_id: id,
        round_no: 1,
    };
    store
        .update_round(
            at,
            &RoundChange {
                opponent: Some(Some(OTHER.into())),
                ..RoundChange::default()
            },
        )
        .expect("the person picks the leader");
    store
        .update_game(
            at,
            1,
            &GameChange {
                result: Some(Some(GameResult::Loss)),
                ..GameChange::default()
            },
        )
        .expect("the person corrects the game");
    let mut incoming = gathered(1);
    incoming.rounds[0].games[0].result = Some(GameResult::Win);
    incoming.rounds[0].table_no = Some("77".into());
    store.merge_imported_event(id, &incoming).expect("merged");
    let kept = &store.event(id).expect("reads").rounds[0];
    assert_eq!(
        kept.opponent.as_ref().map(|l| l.code.as_str()),
        Some(OTHER),
        "the leader stays"
    );
    assert_eq!(kept.games[0].result, Some(GameResult::Loss), "the corrected game stays");
    assert_eq!(kept.table_no.as_deref(), Some("77"), "the table is TCG+'s");
}

#[test]
fn a_merge_adds_the_rounds_the_event_lacks() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 2);
    let merged = store.merge_imported_event(id, &gathered(4)).expect("merged");
    assert_eq!(merged.rounds.len(), 4);
    assert_eq!(merged.rounds[3].round_no, 4);
    assert_eq!(merged.rounds[3].source, timtapper_events::Source::TcgPlus);
}

#[test]
fn a_refresh_keeps_a_round_the_person_added_by_hand_even_where_tcg_plus_has_one() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 2);
    store
        .add_round(
            id,
            &NewRound {
                opponent: Some(OTHER.into()),
                kind: Kind::Swiss,
                best_of: None,
            },
        )
        .expect("the person adds round 3 by hand");
    let at = RoundAt {
        event_id: id,
        round_no: 3,
    };
    store
        .update_game(
            at,
            1,
            &GameChange {
                result: Some(Some(GameResult::Win)),
                ..GameChange::default()
            },
        )
        .expect("the person notes the game");
    store.merge_imported_event(id, &gathered(3)).expect("merged");
    let kept = &store.event(id).expect("reads").rounds[2];
    assert_eq!(kept.source, Source::Manual, "the round stays the person's");
    assert_eq!(kept.opponent.as_ref().map(|l| l.code.as_str()), Some(OTHER));
    assert_eq!(kept.games[0].result, Some(GameResult::Win), "the noted game stays");
    assert_eq!(kept.table_no, None, "no TCG+ table was written over it");
    assert_eq!(kept.opponent_name, None, "no TCG+ opponent was written over it");
}

#[test]
fn a_round_added_by_hand_after_gathered_rounds_with_a_gap_takes_the_next_number() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let mut event = gathered(0);
    event.rounds = vec![round(2), round(3), round(4)];
    let id = store.create_imported_event(&event).expect("created").id;
    let added = store
        .add_round(
            id,
            &NewRound {
                opponent: Some(OTHER.into()),
                kind: Kind::Swiss,
                best_of: None,
            },
        )
        .expect("added");
    assert_eq!(
        added.round_no, 5,
        "the number follows the last one, so nothing collides"
    );
    assert_eq!(store.event(id).expect("reads").rounds.len(), 4);
}

#[test]
fn a_merge_writes_no_marks_of_its_own() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 1);
    let before = store.event(id).expect("reads");
    let mut incoming = gathered(1);
    incoming.name = "Renamed by TCG+".into();
    incoming.rounds.push(round(2));
    let after = store.merge_imported_event(id, &incoming).expect("merged");
    assert_eq!(after.user_set, before.user_set);
    assert!(after.rounds.iter().all(|r| r.user_set.is_empty()));
}

#[test]
fn a_manual_event_is_never_merged_into() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let typed = store.create_event(&manual()).expect("created").id;
    let error = store.merge_imported_event(typed, &gathered(1)).expect_err("refused");
    assert_eq!(error, StoreError::Refused(Refusal::NotFromTcgPlus(typed)));
    assert_eq!(
        store.event(typed).expect("reads").name,
        "Typed by hand",
        "nothing was written"
    );
}

#[test]
fn a_refresh_keeps_the_opponent_name_the_person_typed_and_takes_tcg_plus_s_otherwise() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = stored(&mut store, 2);
    let typed = RoundAt {
        event_id: id,
        round_no: 1,
    };
    store
        .update_round(
            typed,
            &RoundChange {
                opponent_name: Some("My Own Spelling".into()),
                ..RoundChange::default()
            },
        )
        .expect("the person types the name");
    let mut incoming = gathered(2);
    incoming.rounds[0].opponent_name = Some("TCG Spelling".into());
    incoming.rounds[0].table_no = Some("77".into());
    incoming.rounds[1].opponent_name = Some("TCG Spelling 2".into());
    store.merge_imported_event(id, &incoming).expect("merged");
    let rounds = store.event(id).expect("reads").rounds;
    assert_eq!(
        rounds[0].opponent_name.as_deref(),
        Some("My Own Spelling"),
        "the typed name stays"
    );
    assert_eq!(rounds[0].table_no.as_deref(), Some("77"), "the table is TCG+'s");
    assert_eq!(
        rounds[1].opponent_name.as_deref(),
        Some("TCG Spelling 2"),
        "an unmarked name is TCG+'s"
    );
}

/// Four gathered rounds, each against an opponent of its own.
fn four_opponents() -> timtapper_events::ImportedEvent {
    let mut event = gathered(4);
    for round in &mut event.rounds {
        round.opponent_name = Some(format!("Player {}", round.round_no));
        round.opponent_member = Some(format!("100000{}", round.round_no));
    }
    event
}

fn at(event_id: i64, round_no: u32) -> RoundAt {
    RoundAt { event_id, round_no }
}

/// Each round's number, opponent and notes.
fn told(store: &SqliteStore, id: i64) -> Vec<(u32, String, String)> {
    let rounds = store.event(id).expect("reads").rounds;
    rounds
        .into_iter()
        .map(|r| (r.round_no, r.opponent_name.unwrap_or_default(), r.notes))
        .collect()
}

#[test]
fn a_refresh_after_a_deleted_round_keeps_each_note_with_its_opponent() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = store.create_imported_event(&four_opponents()).expect("imported").id;
    let note = RoundChange {
        notes: Some("note on 3".into()),
        ..RoundChange::default()
    };
    store.update_round(at(id, 3), &note).expect("noted");
    for number in 1..=4 {
        let table = [row(1, 1, &format!("After {number}"))];
        store.replace_standings(id, number, &table).expect("saved");
    }
    store.delete_round(at(id, 2)).expect("deleted");
    let table = |store: &SqliteStore, number| -> Vec<String> {
        let rows = store.standings(id, number).expect("reads");
        rows.into_iter().map(|r| r.player_name).collect()
    };
    assert_eq!(table(&store, 2), ["After 3"], "the tables follow their rounds");
    assert!(table(&store, 4).is_empty(), "no table is left for a round that is gone");

    store.merge_imported_event(id, &four_opponents()).expect("refreshed");
    let want: Vec<_> = (1..=4)
        .map(|n| {
            let notes = if n == 3 { "note on 3" } else { "" };
            (n, format!("Player {n}"), notes.to_owned())
        })
        .collect();
    assert_eq!(told(&store, id), want);
    assert_eq!(table(&store, 3), ["After 3"]);
    assert!(table(&store, 2).is_empty(), "round 2's own table went with it");
}

/// Round `number` of event `id` gets a note that names it.
fn note(store: &mut SqliteStore, id: i64, number: u32) {
    let change = RoundChange {
        notes: Some(format!("note {number}")),
        ..RoundChange::default()
    };
    store.update_round(at(id, number), &change).expect("noted");
}

fn notes(store: &SqliteStore, id: i64) -> Vec<String> {
    told(store, id).into_iter().map(|(_, _, notes)| notes).collect()
}

#[test]
fn a_bye_or_a_rematch_after_a_deleted_round_moves_with_the_rest() {
    let mut with_bye = four_opponents();
    with_bye.rounds[3] = timtapper_events::ImportedRound {
        kind: Kind::Bye,
        games: Vec::new(),
        opponent_name: None,
        opponent_member: None,
        ..with_bye.rounds[3].clone()
    };
    let mut with_rematch = four_opponents();
    with_rematch.rounds[3].opponent_name = Some("Player 1".into());
    with_rematch.rounds[3].opponent_member = Some("1000001".into());
    for event in [with_bye, with_rematch] {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut store = store_in(dir.path());
        let id = store.create_imported_event(&event).expect("imported").id;
        note(&mut store, id, 3);
        note(&mut store, id, 4);
        store.delete_round(at(id, 2)).expect("deleted");
        store.merge_imported_event(id, &event).expect("refreshed");
        assert_eq!(notes(&store, id), ["", "", "note 3", "note 4"]);
    }
}

/// Regression: a rematch right after the deleted round took the shift of the round before it (none), so its note
/// landed on the deleted round's opponent.
#[test]
fn a_rematch_or_a_second_bye_right_after_the_deleted_round_keeps_its_note() {
    let mut rematch = gathered(5);
    for (round, who) in rematch.rounds.iter_mut().zip([1, 2, 3, 1, 5]) {
        round.opponent_name = Some(format!("Player {who}"));
        round.opponent_member = Some(format!("100000{who}"));
    }
    let mut byes = rematch.clone();
    for index in [0, 3] {
        byes.rounds[index].kind = Kind::Bye;
        byes.rounds[index].games = Vec::new();
        byes.rounds[index].opponent_name = None;
        byes.rounds[index].opponent_member = None;
    }
    for event in [rematch, byes] {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut store = store_in(dir.path());
        let id = store.create_imported_event(&event).expect("imported").id;
        note(&mut store, id, 4);
        note(&mut store, id, 5);
        store.delete_round(at(id, 3)).expect("deleted");
        store.merge_imported_event(id, &event).expect("refreshed");
        assert_eq!(notes(&store, id), ["", "", "", "note 4", "note 5"]);
    }
}

#[test]
fn a_round_added_by_hand_after_a_deleted_one_moves_with_the_rest() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let mut event = four_opponents();
    event.rounds.truncate(3);
    let id = store.create_imported_event(&event).expect("imported").id;
    let by_hand = NewRound {
        opponent: Some(OTHER.into()),
        kind: Kind::Swiss,
        best_of: Some(1),
    };
    store.add_round(id, &by_hand).expect("added");
    note(&mut store, id, 3);
    note(&mut store, id, 4);
    store.delete_round(at(id, 2)).expect("deleted");
    store.merge_imported_event(id, &event).expect("refreshed");
    assert_eq!(notes(&store, id), ["", "", "note 3", "note 4"]);
    let last = &store.event(id).expect("reads").rounds[3];
    assert_eq!(last.source, Source::Manual);
}

/// Regression: a round the person made a bye was taken for TCG+'s later one, and moved there with its notes.
#[test]
fn a_round_the_person_made_a_bye_is_not_taken_for_tcg_plus_s_own_bye() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let mut event = four_opponents();
    event.rounds.truncate(2);
    event.rounds[1].kind = Kind::Bye;
    event.rounds[1].games = Vec::new();
    event.rounds[1].opponent_name = None;
    event.rounds[1].opponent_member = None;
    let mut first = event.clone();
    first.rounds.truncate(1);
    let id = store.create_imported_event(&first).expect("imported").id;
    let bye = RoundChange {
        kind: Some(Kind::Bye),
        drop_noted: true, // its won game goes
        ..RoundChange::default()
    };
    store.update_round(at(id, 1), &bye).expect("made a bye");
    note(&mut store, id, 1);
    store.merge_imported_event(id, &event).expect("refreshed");
    assert_eq!(notes(&store, id), ["note 1", ""]);
}

/// Regression: 2.7.0 left the saved tables on TCG+'s numbers when a round was deleted, and the first refresh after an
/// update moved them up once more.
#[test]
fn tables_left_on_tcg_plus_s_numbers_by_an_older_version_stay_there() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = store.create_imported_event(&four_opponents()).expect("imported").id;
    store.delete_round(at(id, 2)).expect("deleted");
    // as 2.7.0 left them: after the deletion, still under 1 to 4
    for number in 1..=4 {
        let table = [row(1, 1, &format!("After {number}"))];
        store.replace_standings(id, number, &table).expect("saved");
    }
    store.merge_imported_event(id, &four_opponents()).expect("refreshed");
    for number in 1..=4 {
        let rows = store.standings(id, number).expect("reads");
        assert_eq!(rows[0].player_name, format!("After {number}"));
    }
}

#[test]
fn rounds_that_do_not_line_up_are_never_guessed_at() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    // the same opponent in every round: nothing tells which one was deleted
    let id = store.create_imported_event(&gathered(3)).expect("imported").id;
    store.delete_round(at(id, 1)).expect("deleted");
    store.merge_imported_event(id, &gathered(3)).expect("refreshed");
    let numbers: Vec<u32> = told(&store, id).into_iter().map(|(n, ..)| n).collect();
    assert_eq!(numbers, [1, 2, 3]);
}
