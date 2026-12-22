/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.772936
+ Revised: 	2026/12/22 17:06:08.293985
*/

//! The Rust app opens what the Python app left behind. `fixtures/python-0006.db` was built by the Python app's
//! own migrations and backup import (the synthetic golden v3 backup, 138 bundled leaders), so these tests read a
//! real Python-era file, never a hand-made imitation.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

use std::path::{Path, PathBuf};

use timtapper_events::{EventStore, EventType, GameResult, Kind, NewEvent, Record, StoreError};
use timtapper_storage::SqliteStore;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");

/// A copy of the fixture in its own temp folder: opening in place must never touch the checked-in file.
fn copy_of_fixture(dir: &Path) -> PathBuf {
    let path = dir.join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    path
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
    set("0009");
    assert!(matches!(SqliteStore::open(&path), Err(StoreError::Newer(r)) if r == "0009"));
    set("0008");
    assert!(SqliteStore::open(&path).is_ok(), "the current revision opens");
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
    assert!(SqliteStore::open(&path).is_ok(), "reopens at the current revision");
    // the fixture upgraded in place: a fresh install is upgraded the same way, so the two must match exactly
    let other = tempfile::tempdir().expect("temp dir");
    let upgraded = copy_of_fixture(other.path());
    drop(SqliteStore::open(&upgraded).expect("the fixture upgrades"));
    let fixture = rusqlite::Connection::open(&upgraded).expect("open upgraded fixture");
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
        "the very same tables, keys and checks as a migrated 0006 database"
    );
}

#[test]
fn an_existing_database_is_opened_not_recreated() {
    let dir = tempfile::tempdir().expect("temp dir");
    let store = SqliteStore::open_or_create(&copy_of_fixture(dir.path())).expect("opens");
    assert_eq!(store.events().expect("events").len(), 2);
}

#[test]
fn a_row_the_rules_refuse_stops_the_upgrade_and_changes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of_fixture(dir.path());
    rusqlite::Connection::open(&path)
        .expect("open")
        .execute_batch(
            "PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON; UPDATE \"match\" SET kind = 'bracket';",
        )
        .expect("damage");
    match SqliteStore::open(&path) {
        Err(StoreError::Database(text)) => {
            assert!(
                text.contains("ck_match_kind") && text.contains("nothing changed"),
                "{text}"
            );
        }
        Ok(_) => panic!("the upgrade should refuse the row"),
        Err(other) => panic!("the upgrade should refuse the row with a database error: {other:?}"),
    }
    let revision: String = rusqlite::Connection::open(&path)
        .expect("open")
        .query_row("SELECT version_num FROM alembic_version", [], |r| r.get(0))
        .expect("revision");
    assert_eq!(revision, "0006", "the file stays at the old revision");
}

#[test]
fn an_unknown_event_type_is_an_error_when_read_not_a_guess() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of_fixture(dir.path());
    rusqlite::Connection::open(&path)
        .expect("open")
        .execute_batch(
            "PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON;
             UPDATE event_type SET \"key\" = 'league' WHERE id = (SELECT event_type_id FROM event LIMIT 1);",
        )
        .expect("change");
    let store = SqliteStore::open(&path).expect("opens: the upgrade has no rule about event types");
    match store.events() {
        Err(StoreError::Database(text)) => assert!(text.contains("unknown event type \"league\""), "{text}"),
        other => panic!("an unknown type is an error: {other:?}"),
    }
}
