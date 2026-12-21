/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:10:03.717457
+ Revised: 	2026/12/21 14:27:57.145814
*/

//! The store every screen shares: each call reaches the one database, every clone sees the same one, and the test
//! probes (`test-probes`, on for this crate's own tests) fail a queued write and count catalogue reads.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

use std::collections::BTreeMap;

use tempfile::TempDir;
use timtapper_catalog::{LeaderRecord, LeaderStore, Upserted};
use timtapper_events::{
    EventChange, EventStore, EventType, GameChange, GameResult, Kind, NewEvent, NewRound, RoundAt, RoundChange,
    StoreError,
};
use timtapper_storage::{SharedStore, SqliteStore, Write};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const LEADER: &str = "EB01-001";
const OPPONENT: &str = "EB01-021";

/// A shared store on a copy of the fixture, without events; the folder lives as long as the store is used.
fn shared() -> (TempDir, SharedStore) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    let mut store = SqliteStore::open(&path).expect("opens");
    for event in store.events().expect("reads") {
        store.delete_event(event.id).expect("deletes");
    }
    (dir, SharedStore::new(store))
}

fn locals(name: &str) -> NewEvent {
    NewEvent {
        name: name.into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-10-05".into(),
        leader: Some(LEADER.into()),
    }
}

fn swiss() -> NewRound {
    NewRound {
        opponent: Some(OPPONENT.into()),
        kind: Kind::Swiss,
        best_of: Some(3),
    }
}

#[test]
fn every_event_call_reaches_the_one_database_and_every_clone_sees_it() {
    let (_dir, mut store) = shared();
    let other = store.clone();
    let event = store.create_event(&locals("Sunday locals")).expect("created");
    assert_eq!(other.events().expect("reads"), vec![event.clone()]);
    assert_eq!(other.event(event.id).expect("reads"), event);
    let renamed = EventChange {
        name: Some("Monday locals".into()),
        ..EventChange::default()
    };
    store.update_event(event.id, &renamed).expect("renamed");
    let kind = event.event_type;
    assert_eq!(
        other.names_of_type(kind, None).expect("reads"),
        vec!["Monday locals".to_owned()]
    );
    assert_eq!(
        other.names_of_type(kind, Some(event.id)).expect("reads"),
        Vec::<String>::new()
    );
    assert_eq!(
        other.last_used_leader().expect("reads").map(|l| l.code),
        Some(LEADER.to_owned())
    );
    store.delete_event(event.id).expect("deleted");
    assert!(other.events().expect("reads").is_empty());
}

#[test]
fn every_round_call_reaches_the_one_database_and_every_clone_sees_it() {
    let (_dir, mut store) = shared();
    let other = store.clone();
    let event = store.create_event(&locals("Sunday locals")).expect("created");
    let round = store.add_round(event.id, &swiss()).expect("added");
    assert_eq!((round.round_no, round.best_of), (1, 3));
    let at = RoundAt {
        event_id: event.id,
        round_no: 1,
    };
    let noted = RoundChange {
        notes: Some("close one".into()),
        ..RoundChange::default()
    };
    assert_eq!(store.update_round(at, &noted).expect("noted").notes, "close one");
    let won = GameChange {
        result: Some(Some(GameResult::Win)),
        ..GameChange::default()
    };
    let round = store.update_game(at, 1, &won).expect("won");
    assert_eq!(round.games[0].result, Some(GameResult::Win));
    assert_eq!(other.event(event.id).expect("reads").rounds, vec![round]);
    store.delete_round(at).expect("deleted");
    assert!(other.event(event.id).expect("reads").rounds.is_empty());
}

#[test]
fn every_catalogue_call_reaches_the_one_database() {
    let (_dir, mut store) = shared();
    let record = LeaderRecord {
        code: "OP99-001".into(),
        name: "Future Leader".into(),
        set_code: "OP99".into(),
        set_name: Some("The Future".into()),
        colors: vec!["Purple".into()],
    };
    assert_eq!(
        store.upsert_leaders(&[record]).expect("upserts"),
        Upserted { added: 1, updated: 0 }
    );
    let days = BTreeMap::from([("OP99".to_owned(), "2030-01-01".to_owned())]);
    assert_eq!(store.set_releases(&days).expect("dated"), 1);
    let stored = store.release_dates().expect("reads");
    assert_eq!(stored.get("OP99").map(String::as_str), Some("2030-01-01"));
    assert!(stored.len() > 1, "the fixture's own sets are dated too");
    assert!(store.leaders().expect("reads").iter().any(|l| l.code == "OP99-001"));
}

#[test]
fn a_backup_replaces_the_events_and_says_how_many() {
    let (_dir, mut source) = shared();
    let events: Vec<_> = ["One", "Two"]
        .iter()
        .map(|name| source.create_event(&locals(name)).expect("created"))
        .collect();
    let backup = timtapper_backup::export_backup(&events, &std::collections::BTreeMap::new(), "2026-12-08T00:00:00Z")
        .expect("exported");
    let (_other_dir, target) = shared();
    assert_eq!(target.import_backup(&backup).expect("imported"), 2);
    let names: Vec<_> = target.events().expect("reads").into_iter().map(|e| e.name).collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"One".to_owned()) && names.contains(&"Two".to_owned()));
}

#[test]
fn a_queued_failure_fails_only_the_next_write_of_its_kind() {
    let (_dir, mut store) = shared();
    store.fail_next(Write::UpdateEvent, StoreError::Database("disk full".into()));
    let event = store
        .create_event(&locals("Sunday locals"))
        .expect("another kind of write goes through");
    let renamed = EventChange {
        name: Some("Monday locals".into()),
        ..EventChange::default()
    };
    let refused = store.clone().update_event(event.id, &renamed);
    assert!(
        matches!(&refused, Err(StoreError::Database(why)) if why == "disk full"),
        "clones share the queue: {refused:?}"
    );
    store.update_event(event.id, &renamed).expect("only the next one fails");
    for write in [
        Write::CreateEvent,
        Write::DeleteEvent,
        Write::AddRound,
        Write::DeleteRound,
    ] {
        store.fail_next(write, StoreError::Database(format!("{write:?}")));
    }
    assert!(store.create_event(&locals("Refused")).is_err());
    assert!(store.add_round(event.id, &swiss()).is_err());
    store.add_round(event.id, &swiss()).expect("added");
    let at = RoundAt {
        event_id: event.id,
        round_no: 1,
    };
    store.fail_next(Write::UpdateRound, StoreError::Database("round".into()));
    store.fail_next(Write::UpdateGame, StoreError::Database("game".into()));
    assert!(store.update_round(at, &RoundChange::default()).is_err());
    assert!(store.update_game(at, 1, &GameChange::default()).is_err());
    assert!(store.delete_round(at).is_err());
    assert!(store.delete_event(event.id).is_err());
    store.delete_event(event.id).expect("the queue is empty again");
}

#[test]
fn catalogue_reads_are_counted_across_clones() {
    let (_dir, store) = shared();
    assert_eq!(store.leader_reads(), 0);
    store.leaders().expect("reads");
    store.clone().leaders().expect("reads");
    assert_eq!(store.leader_reads(), 2);
}
