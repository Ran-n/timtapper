/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.949278
+ Revised: 	2026/12/15 12:49:58.857197
*/

//! A restore is one transaction: a database failure part way through changes nothing, and a damaged row fails the
//! read instead of showing a game as unplayed.

use rusqlite::Connection;
use timtapper_backup::export_backup;
use timtapper_events::{EventStore, StoreError};
use timtapper_storage::{ImportError, SqliteStore};

use crate::harness::{new_event, sample_event};

const EXPORTED: &str = "2026-12-02T10:15:00+00:00";

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/python-0006.db");

/// A database file (a copy of the fixture, with its leaders) holding two events, its open store, and the path to it.
fn two_events() -> (tempfile::TempDir, std::path::PathBuf, SqliteStore) {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("timtapper.db");
    std::fs::copy(FIXTURE, &path).expect("copy the fixture");
    let mut store = SqliteStore::open(&path).expect("opens");
    for ev in store.events().expect("reads") {
        store.delete_event(ev.id).expect("deletes");
    }
    sample_event(&mut store);
    store
        .create_event(&new_event("Second", "locals", "2026-10-06", None))
        .expect("second event");
    (dir, path, store)
}

#[test]
fn a_database_failure_midway_through_a_restore_rolls_everything_back() {
    let (_dir, path, mut store) = two_events();
    let before = export_backup(&store.events().expect("reads"), EXPORTED).expect("exports");
    // the second event's insert fails once the first has been written: the restore's delete and first insert must
    // both be undone
    Connection::open(&path)
        .and_then(|raw| {
            raw.execute_batch(
                "CREATE TRIGGER fail_second_event BEFORE INSERT ON event
                 WHEN (SELECT COUNT(*) FROM event) >= 1
                 BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
            )
        })
        .expect("the failure is injected");
    let outcome = store.import_backup(&before);
    assert!(matches!(outcome, Err(ImportError::Store(_))), "{outcome:?}");
    let after = export_backup(&store.events().expect("reads"), EXPORTED).expect("exports");
    assert!(after == before, "the events are as they were before the restore");
}

#[test]
fn a_game_result_that_is_no_result_fails_the_read() {
    let (_dir, path, store) = two_events();
    Connection::open(&path)
        // the schema's CHECK refuses such a letter, so the damage is made with the check switched off for this connection
        .and_then(|raw| {
            raw.execute_batch(
                "PRAGMA ignore_check_constraints = ON;
                 UPDATE game SET result = 'X' WHERE rowid = (SELECT MIN(rowid) FROM game);",
            )
        })
        .expect("damaged");
    let outcome = store.events();
    assert!(
        matches!(&outcome, Err(StoreError::Database(text)) if text.contains("game result")),
        "a damaged game row is a database error naming the result, not an unplayed game: {outcome:?}"
    );
}
