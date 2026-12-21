/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:46.103388
+ Revised: 	2026/12/21 14:27:46.103388
*/

//! A version 4 backup carries what TCG+ gathered (provenance, marks, standings) and restores it whole; a restore leaves
//! no mark or standing behind from the events it replaces.

use timtapper_backup::export_backup;
use timtapper_events::{Event, EventChange, EventStore, RoundAt, RoundChange};
use timtapper_storage::SqliteStore;

use super::harness::{OTHER, TCG_ID, gathered, manual, own, row, store_in};

/// The events with their ids cleared: a restore gives new ids, so only the content is compared.
fn content(events: Vec<Event>) -> Vec<Event> {
    events
        .into_iter()
        .map(|mut e| {
            e.id = 0;
            e
        })
        .collect()
}

/// A store with one gathered event (two rounds: round 1 with the person's leader and a noted field, a saved table for
/// round 2) and one typed by hand. Returns the store and the gathered event's id.
fn seeded(dir: &std::path::Path) -> (SqliteStore, i64) {
    let mut store = store_in(dir);
    let id = store.create_imported_event(&gathered(2)).expect("created").id;
    store
        .update_event(
            id,
            &EventChange {
                notes: Some("mine".into()),
                ..EventChange::default()
            },
        )
        .expect("marked");
    store
        .update_round(
            RoundAt {
                event_id: id,
                round_no: 1,
            },
            &RoundChange {
                opponent: Some(Some(OTHER.into())),
                ..RoundChange::default()
            },
        )
        .expect("picked");
    store
        .replace_standings(id, 2, &[own(1, 1, "Sample Player"), row(2, 2, "Other")])
        .expect("saved");
    store.create_event(&manual()).expect("typed");
    (store, id)
}

#[test]
fn a_version_4_backup_restores_the_provenance_marks_and_standings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (store, gathered_id) = seeded(dir.path());
    let events = store.events().expect("reads");
    let file = export_backup(
        &events,
        &store.all_standings().expect("reads"),
        "2026-12-21T10:00:00+00:00",
    )
    .expect("exports");

    let other_dir = tempfile::tempdir().expect("temp dir");
    let mut restored = store_in(other_dir.path());
    restored.import_backup(&file).expect("restores");
    assert_eq!(content(restored.events().expect("reads")), content(events.clone()));
    let new_id = restored
        .event_by_tcg_plus_id(TCG_ID)
        .expect("reads")
        .expect("the gathered event")
        .id;
    assert_eq!(
        restored.standings(new_id, 2).expect("reads"),
        store.standings(gathered_id, 2).expect("reads"),
        "the saved table comes back in its order"
    );
}

/// The mark rows of the database file in `dir`, read directly.
fn mark_rows(dir: &std::path::Path) -> i64 {
    let conn = rusqlite::Connection::open(dir.join("timtapper.db")).expect("open");
    conn.query_row("SELECT count(*) FROM user_edit", [], |r| r.get(0))
        .expect("count")
}

#[test]
fn restoring_the_same_backup_twice_leaves_no_mark_or_standing_behind() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (store, _) = seeded(dir.path());
    let file = export_backup(
        &store.events().expect("reads"),
        &store.all_standings().expect("reads"),
        "2026-12-21T10:00:00+00:00",
    )
    .expect("exports");
    let other_dir = tempfile::tempdir().expect("temp dir");
    let mut restored: SqliteStore = store_in(other_dir.path());
    restored.import_backup(&file).expect("first restore");
    restored.import_backup(&file).expect("second restore");
    assert_eq!(
        mark_rows(other_dir.path()),
        2,
        "the two marks of the gathered event (notes, round 1), no leftovers"
    );
    let standing_rows: usize = restored.all_standings().expect("reads").values().map(Vec::len).sum();
    assert_eq!(standing_rows, 2, "the one saved table, and no leftovers");
}
