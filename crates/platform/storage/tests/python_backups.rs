/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:46.624165
+ Revised: 	2026/12/21 14:27:46.624165
*/

//! Restoring the Python app's backups: every format it wrote, and the restores that replace events or refuse a broken
//! file. Each runs on a copy of `fixtures/python-0006.db`, never the checked-in file.

#![cfg(not(target_arch = "wasm32"))] // files on disk

use std::path::{Path, PathBuf};

use timtapper_events::{EventStore, Kind};
use timtapper_storage::SqliteStore;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../model/backup/tests/golden");

fn copy_of_fixture(dir: &Path) -> PathBuf {
    let path = dir.join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    path
}

fn golden(version: u8) -> Vec<u8> {
    std::fs::read(format!("{GOLDEN}/v{version}.json")).expect("read a golden backup")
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
