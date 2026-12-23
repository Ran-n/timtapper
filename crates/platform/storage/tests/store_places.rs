/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 04:20:00.000000
+ Revised: 	2026/12/23 04:20:00.000000
*/

//! The store places (item 55, schema revision 0011): an import with a place keeps it per store, a refresh replaces it,
//! an event without one keeps what is there, the centres count the person's own events, and a real 0009 database
//! (the 0009 shape, with the 0011 table taken away) upgrades with its rows and nothing lost.

#![cfg(not(target_arch = "wasm32"))] // files on disk; the browser's storage has its own test

use rusqlite::Connection;
use tempfile::TempDir;
use timtapper_events::{EventStore, ImportedEvent, Place};
use timtapper_storage::{SharedStore, SqliteStore};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const TCG_ID: i64 = 1_234_567;
const REFRESHED: &str = "2026-12-20 18:30:00";
const STORE: &str = "Sample Store";
const SOMEWHERE: Place = Place { lat: 41.5, lng: 2.25 };
const ELSEWHERE: Place = Place { lat: 40.0, lng: -3.5 };

fn file_in(dir: &TempDir) -> std::path::PathBuf {
    let path = dir.path().join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    path
}

/// A gathered event at `store` (with `place`, when given), its TCG+ id `tcg_id`.
fn gathered(tcg_id: i64, store: &str, place: Option<Place>) -> ImportedEvent {
    ImportedEvent {
        tcg_plus_event_id: tcg_id,
        refreshed_at: REFRESHED.into(),
        name: "Store Treasure Cup".into(),
        event_type: timtapper_events::EventType::from_key("store_treasure_cup").expect("a type"),
        date: "2026-12-20".into(),
        leader: None,
        notes: String::new(),
        store: store.into(),
        place,
        placement: Some(5),
        players: Some(24),
        dropped: false,
        finished: true,
        set_code: None,
        rounds: Vec::new(),
    }
}

fn revision_of(path: &std::path::Path) -> String {
    Connection::open(path)
        .expect("open")
        .query_row("SELECT version_num FROM alembic_version", [], |r| r.get(0))
        .expect("revision")
}

#[test]
fn an_import_with_a_place_keeps_it_per_store() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = SqliteStore::open(&file_in(&dir)).expect("opens");
    store
        .create_imported_event(&gathered(TCG_ID, STORE, Some(SOMEWHERE)))
        .expect("imports");
    let shared = SharedStore::new(store);
    let places = shared.store_places().expect("reads");
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].store, STORE);
    assert_eq!(places[0].place, SOMEWHERE);
    assert_eq!(places[0].last_seen, REFRESHED);
}

#[test]
fn a_refresh_without_a_place_keeps_the_one_kept() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = SqliteStore::open(&file_in(&dir)).expect("opens");
    let event = store
        .create_imported_event(&gathered(TCG_ID, STORE, Some(SOMEWHERE)))
        .expect("imports");
    store
        .merge_imported_event(event.id, &gathered(TCG_ID, STORE, None))
        .expect("refreshes without a place");
    let shared = SharedStore::new(store);
    assert_eq!(shared.store_places().expect("reads")[0].place, SOMEWHERE);
}

#[test]
fn an_event_without_a_store_name_keeps_no_place() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = SqliteStore::open(&file_in(&dir)).expect("opens");
    store
        .create_imported_event(&gathered(TCG_ID, "", Some(SOMEWHERE)))
        .expect("imports");
    let shared = SharedStore::new(store);
    assert!(shared.store_places().expect("reads").is_empty());
}

#[test]
fn the_centres_list_the_stores_played_most_first() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = SqliteStore::open(&file_in(&dir)).expect("opens");
    store
        .create_imported_event(&gathered(1, "Quiet Store", Some(ELSEWHERE)))
        .expect("imports");
    store
        .create_imported_event(&gathered(2, STORE, Some(SOMEWHERE)))
        .expect("imports");
    store
        .create_imported_event(&gathered(3, STORE, Some(SOMEWHERE)))
        .expect("imports");
    let centres = SharedStore::new(store).store_centres().expect("reads");
    let names: Vec<(&str, u32)> = centres.iter().map(|c| (c.store.as_str(), c.played)).collect();
    assert_eq!(names, vec![(STORE, 2), ("Quiet Store", 1)]);
    assert_eq!(centres[0].place, SOMEWHERE);
}

#[test]
fn a_real_0009_database_upgrades_to_0011_with_its_rows() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = file_in(&dir);
    drop(SqliteStore::open(&path).expect("the 0006 file upgrades to 0011"));
    // the 0009 shape: the same database without the 0011 table, at revision 0009
    {
        let conn = Connection::open(&path).expect("open");
        conn.execute_batch("DROP TABLE store_place; UPDATE alembic_version SET version_num = '0009';")
            .expect("rolled back to 0009");
    }
    assert_eq!(revision_of(&path), "0009");
    let mut store = SqliteStore::open(&path).expect("the 0009 file upgrades");
    assert_eq!(revision_of(&path), "0011");
    store
        .create_imported_event(&gathered(TCG_ID, STORE, Some(SOMEWHERE)))
        .expect("writes after the upgrade");
    assert_eq!(SharedStore::new(store).store_places().expect("reads").len(), 1);
}
