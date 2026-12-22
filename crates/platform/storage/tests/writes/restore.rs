/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:16:46.949278
+ Revised: 	2026/12/22 19:47:45.697845
*/

//! A restore is one transaction: a database failure part way through changes nothing, and a damaged row fails the
//! read instead of showing a game as unplayed.

use rusqlite::Connection;
use timtapper_backup::export_backup;
use timtapper_events::{Event, EventChange, EventStore, EventType, Kind, LeaderRef, Round, StoreError};
use timtapper_storage::{ImportError, SqliteStore};

use crate::harness::{fresh, new_event, sample_event};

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
    let before = export_backup(
        &store.events().expect("reads"),
        &std::collections::BTreeMap::new(),
        EXPORTED,
    )
    .expect("exports");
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
    let after = export_backup(
        &store.events().expect("reads"),
        &std::collections::BTreeMap::new(),
        EXPORTED,
    )
    .expect("exports");
    assert!(after == before, "the events are as they were before the restore");
}

/// A 65-round event: the most an older database may hold, one more than the app adds.
fn sixty_five_rounds() -> Event {
    let round = |round_no| Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no,
        kind: Kind::Swiss,
        opponent: Some(LeaderRef {
            code: "OP01-001".into(),
            name: "Roronoa Zoro".into(),
        }),
        best_of: 1,
        notes: String::new(),
        games: Vec::new(),
    };
    Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 0,
        name: "Long event".into(),
        event_type: EventType::from_key("locals").expect("known"),
        date: "2026-10-05".into(),
        leader: None,
        notes: String::new(),
        store: String::new(),
        rounds: (1..=65).map(round).collect(),
        placement: None,
        players: None,
        dropped: false,
        finished: false,
        set_code: None,
    }
}

#[test]
fn a_backup_of_an_event_with_more_rounds_than_the_app_adds_restores_whole() {
    // an older database may hold 65 rounds (the app adds up to 64): its backup must restore, not be refused
    let (_dir, _path, mut store) = two_events();
    let long = sixty_five_rounds();
    let file = export_backup(
        std::slice::from_ref(&long),
        &std::collections::BTreeMap::new(),
        EXPORTED,
    )
    .expect("exports");
    store.import_backup(&file).expect("restores");
    let restored = store.events().expect("reads");
    let back = restored.iter().find(|e| e.name == "Long event").expect("restored");
    assert_eq!(back.rounds.len(), 65);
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

/// The backup of the golden version 4 file, which has no finished state: its events read finished by their date.
const V4: &[u8] = include_bytes!("../../../../model/backup/tests/golden/v4.json");

#[test]
fn a_reopened_hand_made_event_stays_open_through_a_backup_and_the_day_rule() {
    let (_dir, mut store) = fresh();
    let id = store
        .create_event(&new_event("Old", "locals", "2000-01-01", None))
        .expect("created")
        .id;
    store
        .update_event(
            id,
            &EventChange {
                finished: Some(true),
                ..EventChange::default()
            },
        )
        .expect("finished");
    store
        .update_event(
            id,
            &EventChange {
                finished: Some(false),
                ..EventChange::default()
            },
        )
        .expect("reopened");
    let file = export_backup(
        &store.events().expect("reads"),
        &std::collections::BTreeMap::new(),
        "2026-12-22T00:00:00Z",
    )
    .expect("exports");
    store.import_backup(&file).expect("restores");
    assert_eq!(
        store.finish_past_events("2026-12-22").expect("day rule"),
        0,
        "the reopened event is not closed again"
    );
    let restored = store.events().expect("reads");
    assert_eq!(restored.len(), 1);
    assert!(!restored[0].finished, "the restore keeps the reopen");
}

#[test]
fn a_version_4_backup_restores_its_events_finished_by_their_date() {
    let (_dir, mut store) = fresh();
    store.import_backup(V4).expect("the v4 golden restores");
    let today = timtapper_clock::today_local();
    let events = store.events().expect("reads");
    assert!(!events.is_empty());
    for event in &events {
        assert_eq!(
            event.finished,
            event.date < today,
            "{} is finished by its date",
            event.date
        );
    }
}
