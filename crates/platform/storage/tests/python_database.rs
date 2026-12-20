/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.772936
+ Revised: 	2026/12/20 12:27:07.921392
*/

//! The Rust app opens what the Python app left behind. `fixtures/python-0006.db` was built by the Python app's
//! own migrations and backup import (the synthetic golden v3 backup, 138 bundled leaders), so these tests read a
//! real Python-era file, never a hand-made imitation.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

use std::path::{Path, PathBuf};

use timtapper_events::{EventStore, EventType, GameResult, Kind, NewEvent, Record, StoreError};
use timtapper_storage::SqliteStore;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../model/backup/tests/golden");

/// A copy of the fixture in its own temp folder: opening in place must never touch the checked-in file.
fn copy_of_fixture(dir: &Path) -> PathBuf {
    let path = dir.join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    path
}

fn golden(version: u8) -> Vec<u8> {
    std::fs::read(format!("{GOLDEN}/v{version}.json")).expect("read a golden backup")
}

#[test]
fn a_python_database_opens_in_place_with_every_event() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = SqliteStore::open(&copy_of_fixture(dir.path())).expect("the 0006 database opens");
    let events = store.events().expect("events read");
    let names: Vec<&str> = events.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Heroines practice", "Sunday locals"], "newest first");
    let locals = &events[1];
    assert_eq!(locals.leader.as_ref().map(|l| l.code.as_str()), Some("OP01-001"));
    assert_ne!(
        locals.leader.as_ref().map(|l| l.name.as_str()),
        Some("OP01-001"),
        "the catalogue's name, not the code"
    );
    assert_eq!(
        (locals.placement, locals.players, locals.set_code.as_deref()),
        (Some(3), Some(32), Some("OP16"))
    );
    assert_eq!(locals.rounds.len(), 3);
    assert_eq!(locals.rounds[0].games[0].result, Some(GameResult::Win));
    assert_eq!(locals.rounds[2].kind, Kind::TopCut);
    assert_eq!(locals.record(), Record { wins: 1, losses: 1 });
}

#[test]
fn a_type_newer_than_the_python_app_joins_its_database_when_first_used() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of_fixture(dir.path());
    let cup = EventType::from_key("store_treasure_cup").expect("a type");
    let mut store = SqliteStore::open(&path).expect("opens");
    for day in ["2026-12-19", "2026-12-20"] {
        let new = NewEvent {
            name: "Store cup".into(),
            event_type: cup,
            date: day.into(),
            leader: None,
        };
        store.create_event(&new).expect("created");
    }
    drop(store);
    let events = SqliteStore::open(&path).expect("reopens").events().expect("reads");
    let cups = events.iter().filter(|e| e.event_type == cup).count();
    assert_eq!((events.len(), cups), (4, 2));
}

#[test]
fn the_same_bytes_open_in_memory_and_serialize_back() {
    let bytes = std::fs::read(FIXTURE).expect("read the fixture");
    let mut store = SqliteStore::from_bytes(&bytes).expect("opens from bytes");
    assert_eq!(store.events().expect("events").len(), 2);
    let bytes = store.to_bytes().expect("serializes");
    let again = SqliteStore::from_bytes(&bytes).expect("reopens");
    assert_eq!(again.events().expect("events"), store.events().expect("events"));
}

#[test]
fn another_schema_revision_is_refused_and_a_later_one_is_a_newer_versions() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of_fixture(dir.path());
    let set = |revision: &str| {
        let conn = rusqlite::Connection::open(&path).expect("open");
        conn.execute("UPDATE alembic_version SET version_num = ?1", [revision])
            .expect("set");
    };
    set("0007");
    assert!(matches!(SqliteStore::open(&path), Err(StoreError::Newer(r)) if r == "0007"));
    set("0005");
    // an older schema is told to be opened once in the Python app first
    assert!(matches!(SqliteStore::open(&path), Err(StoreError::Older(r)) if r == "0005"));
}

#[test]
fn a_file_that_is_no_timtapper_database_is_refused() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("other.db");
    rusqlite::Connection::open(&path)
        .expect("open")
        .execute_batch("CREATE TABLE x (y)")
        .expect("create");
    assert!(matches!(SqliteStore::open(&path), Err(StoreError::Incompatible(_))));
    let garbage = dir.path().join("garbage.db");
    std::fs::write(&garbage, b"not a database at all, not even close to one").expect("write");
    assert!(SqliteStore::open(&garbage).is_err());
}

#[test]
fn a_first_start_that_stopped_before_its_schema_is_created_on_the_next() {
    // the file SQLite makes on opening, with nothing in it yet (the app stopped before the schema was written)
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    drop(rusqlite::Connection::open(&path).expect("open"));
    assert!(path.exists());
    let store = SqliteStore::open_or_create(&path).expect("created on the next start");
    assert!(store.events().expect("events").is_empty());
    drop(store);
    assert!(SqliteStore::open(&path).is_ok(), "a whole 0006 database now");
}

#[test]
fn a_fresh_install_creates_the_python_schema() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    let store = SqliteStore::open_or_create(&path).expect("created");
    assert!(store.events().expect("events").is_empty());
    drop(store);
    assert!(SqliteStore::open(&path).is_ok(), "reopens as a 0006 database");
    let fixture = rusqlite::Connection::open(FIXTURE).expect("open fixture");
    let created = rusqlite::Connection::open(&path).expect("open created");
    let schema = |c: &rusqlite::Connection| -> Vec<String> {
        let mut stmt = c
            .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
            .expect("q");
        stmt.query_map([], |r| r.get(0))
            .expect("rows")
            .collect::<Result<_, _>>()
            .expect("sql")
    };
    assert_eq!(
        schema(&created),
        schema(&fixture),
        "the very same tables, keys and checks"
    );
}

#[test]
fn an_existing_database_is_opened_not_recreated() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = SqliteStore::open_or_create(&copy_of_fixture(dir.path())).expect("opens");
    assert_eq!(store.events().expect("events").len(), 2);
}

#[test]
fn every_python_backup_format_restores() {
    for (version, events) in [(1, 2), (2, 2), (3, 2)] {
        let mut store = SqliteStore::create_in_memory().expect("fresh");
        assert_eq!(
            store.import_backup(&golden(version)).expect("restores"),
            events,
            "v{version}"
        );
        let restored = store.events().expect("events");
        assert_eq!(restored.len(), events);
        let parsed = timtapper_backup::parse_backup(&golden(version)).expect("parses");
        // the same events, each with its name, date and number of rounds, whatever order the store lists them in
        let mut restored: Vec<(String, String, usize)> = restored
            .iter()
            .map(|e| (e.name.clone(), e.date.clone(), e.rounds.len()))
            .collect();
        let mut parsed: Vec<(String, String, usize)> = parsed
            .iter()
            .map(|e| (e.name.clone(), e.date.clone(), e.rounds.len()))
            .collect();
        restored.sort();
        parsed.sort();
        assert_eq!(restored, parsed, "v{version}: every event and round restored");
    }
}

#[test]
fn a_restore_fills_every_game_of_the_best_of() {
    let mut store = SqliteStore::create_in_memory().expect("fresh");
    store.import_backup(&golden(3)).expect("restores");
    for round in store.events().expect("events").iter().flat_map(|e| &e.rounds) {
        let expected = if round.kind == Kind::Bye {
            0
        } else {
            usize::from(round.best_of)
        };
        assert_eq!(round.games.len(), expected);
    }
}

#[test]
fn a_restore_replaces_the_events_and_adds_unknown_leaders() {
    let mut store = SqliteStore::create_in_memory().expect("fresh: no leaders at all");
    store.import_backup(&golden(3)).expect("restores");
    store.import_backup(&golden(3)).expect("restores again");
    let events = store.events().expect("events");
    assert_eq!(events.len(), 2, "replaced, not appended");
    let leader = events[1].leader.as_ref().expect("a leader");
    assert_eq!(
        leader.name, leader.code,
        "an unknown leader is a placeholder named after its code"
    );
}

#[test]
fn a_broken_backup_changes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = SqliteStore::open(&copy_of_fixture(dir.path())).expect("opens");
    let broken = br#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "x"}]}"#;
    assert!(matches!(
        store.import_backup(broken),
        Err(timtapper_storage::ImportError::Invalid(_))
    ));
    assert_eq!(store.events().expect("events").len(), 2);
}

#[test]
fn a_value_this_version_doesnt_know_is_an_error_not_a_guess() {
    for (change, said) in [
        (
            "UPDATE event_type SET \"key\" = 'league' WHERE id = (SELECT event_type_id FROM event LIMIT 1)",
            "unknown event type \"league\"",
        ),
        (
            "UPDATE \"match\" SET kind = 'bracket'",
            "unknown round kind \"bracket\"",
        ),
    ] {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = copy_of_fixture(dir.path());
        rusqlite::Connection::open(&path)
            .expect("open")
            .execute_batch(&format!(
                "PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON; {change}"
            ))
            .expect("change");
        let store = SqliteStore::open(&path).expect("opens");
        match store.events() {
            Err(StoreError::Database(text)) => assert!(text.contains(said), "{text}"),
            other => panic!("{change}: {other:?}"),
        }
    }
}
