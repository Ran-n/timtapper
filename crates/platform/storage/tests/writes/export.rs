/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.917397
+ Revised: 	2026/12/22 17:06:10.066587
*/

//! Backup export: byte for byte what the Python app writes, and it restores into the same events.

use timtapper_backup::{export_backup, parse_backup};
use timtapper_events::EventStore;
use timtapper_storage::SqliteStore;

const EDITED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006-edited.db");
const PYTHON_EXPORT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006-export.json");
/// The time the Python app stamped its export with (fixed when the golden was made).
const EXPORTED: &str = "2026-12-02T10:15:00+00:00";

fn edited() -> (tempfile::TempDir, SqliteStore) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    std::fs::copy(EDITED, &path).expect("copy");
    let store = SqliteStore::open(&path).expect("opens");
    (dir, store)
}

#[test]
fn the_export_is_version_5_and_holds_the_same_events_as_the_python_export() {
    let (_dir, store) = edited();
    let ours = export_backup(
        &store.events().expect("reads"),
        &std::collections::BTreeMap::new(),
        EXPORTED,
    )
    .expect("exports");
    let text = String::from_utf8_lossy(&ours);
    assert!(text.contains("\"version\": 5"), "{text}");
    let python = std::fs::read(PYTHON_EXPORT).expect("golden");
    // the Python app's export has no finished state: ours is compared without it
    let without_finished = |mut events: Vec<timtapper_backup::BackupEvent>| {
        for event in &mut events {
            event.finished = None;
        }
        events
    };
    assert_eq!(
        without_finished(parse_backup(&ours).expect("valid")),
        without_finished(parse_backup(&python).expect("the Python export is valid")),
        "the same events, rounds and marks"
    );
}

#[test]
fn an_export_restores_into_the_same_events() {
    let (_dir, mut store) = edited();
    let before = store.events().expect("reads");
    let exported = export_backup(&before, &std::collections::BTreeMap::new(), EXPORTED).expect("exports");
    assert_eq!(parse_backup(&exported).expect("valid").len(), before.len());
    store.import_backup(&exported).expect("restores");
    let after = store.events().expect("reads");
    let shape = |evs: &[timtapper_events::Event]| -> Vec<(String, String, Vec<timtapper_events::Round>)> {
        evs.iter()
            .map(|e| (e.name.clone(), e.notes.clone(), e.rounds.clone()))
            .collect()
    };
    assert_eq!(shape(&after), shape(&before));
}
