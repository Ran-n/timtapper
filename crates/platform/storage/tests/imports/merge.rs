/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:45.877386
+ Revised: 	2026/12/23 00:59:24.471419
*/

//! Creating an event gathered from TCG+, finding it again, and merging a refresh into it: the fields and rounds the
//! person changed stay, everything else takes the refreshed value, and a merge marks nothing.

use timtapper_events::{
    EventChange, EventStore, GameChange, GameResult, Kind, NewRound, Refusal, RoundAt, RoundChange, Source, StoreError,
};
use timtapper_storage::SqliteStore;

use super::harness::{LEADER, OTHER, REFRESHED, TCG_ID, gathered, manual, round, store_in};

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
