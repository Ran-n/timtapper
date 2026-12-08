/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:27.011542
+ Revised: 	2026/12/02 21:15:27.102937
*/

//! A store to write to, and the Python tests' `sample_event`.

use tempfile::TempDir;
use timtapper_events::{
    Event, EventStore, EventType, GameChange, GameResult, NewEvent, NewRound, Refusal, RoundAt, StoreError,
};
use timtapper_storage::SqliteStore;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");

/// A store on a copy of the fixture, without events; the folder lives as long as the store is used.
pub fn fresh() -> (TempDir, SqliteStore) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    let mut store = SqliteStore::open(&path).expect("opens");
    for ev in store.events().expect("reads") {
        store.delete_event(ev.id).expect("deletes");
    }
    (dir, store)
}

/// The first six leaders by card code, as the Python tests' `leader_ids`.
pub const LEADERS: [&str; 6] = ["EB01-001", "EB01-021", "EB01-040", "EB02-010", "EB03-001", "EB04-001"];

pub fn kind(key: &str) -> EventType {
    EventType::from_key(key).expect("known")
}

pub fn new_event(name: &str, key: &str, date: &str, leader: Option<&str>) -> NewEvent {
    NewEvent {
        name: name.into(),
        event_type: kind(key),
        date: date.into(),
        leader: leader.map(Into::into),
    }
}

pub fn played(opponent: &str) -> NewRound {
    NewRound {
        opponent: Some(opponent.into()),
        kind: timtapper_events::Kind::Swiss,
        best_of: None,
    }
}

pub fn result(result: Option<GameResult>) -> GameChange {
    GameChange {
        result: Some(result),
        ..GameChange::default()
    }
}

pub fn at(event: &Event, round_no: u32) -> RoundAt {
    RoundAt {
        event_id: event.id,
        round_no,
    }
}

/// Locals with three decided rounds (won going first, lost going second, won in an unknown order) and one pending.
pub fn sample_event(store: &mut SqliteStore) -> Event {
    let ev = store
        .create_event(&new_event("Sunday locals", "locals", "2026-10-05", Some(LEADERS[0])))
        .expect("created");
    for opponent in [LEADERS[1], LEADERS[2], LEADERS[1], LEADERS[3]] {
        store.add_round(ev.id, &played(opponent)).expect("round added");
    }
    let game = |result, went_first, chose_turn| GameChange {
        result: Some(result),
        went_first: Some(went_first),
        chose_turn: Some(chose_turn),
    };
    let w = Some(GameResult::Win);
    let l = Some(GameResult::Loss);
    store
        .update_game(at(&ev, 1), 1, &game(w, Some(true), Some(true)))
        .expect("game 1");
    store
        .update_game(at(&ev, 2), 1, &game(l, Some(false), Some(false)))
        .expect("game 2");
    store.update_game(at(&ev, 3), 1, &result(w)).expect("game 3");
    store.event(ev.id).expect("reads")
}

/// The refusal in `outcome`, failing the test on anything else.
pub fn refusal<T: std::fmt::Debug>(outcome: Result<T, StoreError>) -> Refusal {
    match outcome {
        Err(StoreError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}
