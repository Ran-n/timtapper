/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:48:25.727033
+ Revised: 	2026/12/23 04:00:46.889137
*/

//! The upgrade to 0010 (item 47's `opponent_name` mark), from a real 0008 file and from a real 0009 file: a file keeps
//! every mark and every row of the kept TCG+ list, takes the new match field, and its deleted-marks triggers still
//! remove a deleted round's marks.

use std::path::{Path, PathBuf};

use timtapper_storage::SqliteStore;

use super::{FIXTURE, copy_of, dump, raw};

/// The 0007 rebuild and the 0008 changes applied by hand to a copy of the 0006 fixture (as `migrate` runs them), with
/// a few marks of each kind seeded: a file at revision 0008.
fn a_0008_file(dir: &Path) -> PathBuf {
    let path = copy_of(FIXTURE, dir);
    let conn = raw(&path);
    conn.pragma_update(None, "foreign_keys", false)
        .expect("foreign keys off");
    conn.execute_batch(include_str!("../../src/migrate_0007.sql"))
        .expect("the 0007 rebuild applies to the 0006 fixture");
    conn.execute_batch(include_str!("../../src/migrate_0008.sql"))
        .expect("the 0008 changes apply to the 0007 file");
    conn.execute_batch(
        "INSERT INTO user_edit (entity, entity_id, field) SELECT 'match', id, 'notes' FROM \"match\" ORDER BY id LIMIT 1;
         INSERT INTO user_edit (entity, entity_id, field) SELECT 'match', id, 'results:1' FROM \"match\" ORDER BY id LIMIT 1;
         INSERT INTO user_edit (entity, entity_id, field) SELECT 'event', id, 'finished' FROM event ORDER BY id LIMIT 1;",
    )
    .expect("marks seeded");
    path
}

/// The 0009 changes (the kept TCG+ list's two tables) applied by hand to a 0008 file, with a listing row seeded: a file
/// at revision 0009, as `migrate::to_0009` leaves it.
fn a_0009_file(dir: &Path) -> PathBuf {
    let path = a_0008_file(dir);
    let conn = raw(&path);
    conn.pragma_update(None, "foreign_keys", false)
        .expect("foreign keys off");
    conn.execute_batch(include_str!("../../src/migrate_0009.sql"))
        .expect("the 0009 tables apply to the 0008 file");
    conn.execute_batch(
        "INSERT INTO tcg_plus_listing (tab, tcg_id, position, series_title) VALUES (1, 9001, 0, 'Sample Series');
         INSERT INTO tcg_plus_listing_tab (tab, total, refreshed_at) VALUES (1, 1, '2026-12-23 10:00');",
    )
    .expect("listing seeded");
    path
}

fn revision(path: &Path) -> String {
    raw(path)
        .query_row("SELECT version_num FROM alembic_version", [], |row| row.get(0))
        .expect("the revision")
}

#[test]
fn a_0008_file_upgrades_through_0009_and_0010_to_0011_and_keeps_every_mark() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = a_0008_file(dir.path());
    assert_eq!(revision(&path), "0008");
    let before = dump(&raw(&path), "user_edit", None);
    assert!(!before.is_empty(), "the seeded marks are there");
    drop(SqliteStore::open(&path).expect("the 0008 file upgrades"));
    assert_eq!(revision(&path), "0011");
    assert_eq!(
        dump(&raw(&path), "user_edit", None),
        before,
        "every mark survives unchanged"
    );
}

#[test]
fn a_0009_file_upgrades_to_0011_and_keeps_its_marks_and_its_listing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = a_0009_file(dir.path());
    assert_eq!(revision(&path), "0009");
    let marks = dump(&raw(&path), "user_edit", None);
    let listing = dump(&raw(&path), "tcg_plus_listing", None);
    let tabs = dump(&raw(&path), "tcg_plus_listing_tab", None);
    assert!(!listing.is_empty() && !tabs.is_empty(), "the seeded listing is there");
    drop(SqliteStore::open(&path).expect("the 0009 file upgrades"));
    assert_eq!(revision(&path), "0011");
    assert_eq!(
        dump(&raw(&path), "user_edit", None),
        marks,
        "every mark survives unchanged"
    );
    assert_eq!(
        dump(&raw(&path), "tcg_plus_listing", None),
        listing,
        "the listing survives"
    );
    assert_eq!(
        dump(&raw(&path), "tcg_plus_listing_tab", None),
        tabs,
        "its tab facts survive"
    );
}

#[test]
fn the_opponent_name_mark_is_accepted_after_the_upgrade_and_unknown_ones_still_are_not() {
    for path_of in [a_0008_file, a_0009_file] {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = path_of(dir.path());
        drop(SqliteStore::open(&path).expect("upgrades"));
        raw(&path)
            .execute(
                "INSERT INTO user_edit (entity, entity_id, field) SELECT 'match', id, 'opponent_name' FROM \"match\" LIMIT 1",
                [],
            )
            .expect("the opponent's name is a known round field");
        let refused = raw(&path).execute(
            "INSERT INTO user_edit (entity, entity_id, field) SELECT 'match', id, 'nope' FROM \"match\" LIMIT 1",
            [],
        );
        assert!(refused.is_err(), "an unknown round field is still refused");
    }
}

#[test]
fn a_deleted_round_takes_its_marks_with_it_after_the_upgrade() {
    for path_of in [a_0008_file, a_0009_file] {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = path_of(dir.path());
        drop(SqliteStore::open(&path).expect("upgrades"));
        let conn = raw(&path);
        let round: i64 = conn
            .query_row("SELECT id FROM \"match\" ORDER BY id LIMIT 1", [], |row| row.get(0))
            .expect("a round");
        conn.execute(
            "INSERT INTO user_edit (entity, entity_id, field) VALUES ('match', ?1, 'opponent_name')",
            [round],
        )
        .expect("the mark");
        conn.execute("DELETE FROM \"match\" WHERE id = ?1", [round])
            .expect("the round is deleted");
        let left: i64 = conn
            .query_row(
                "SELECT count(*) FROM user_edit WHERE entity = 'match' AND entity_id = ?1",
                [round],
                |row| row.get(0),
            )
            .expect("the count");
        assert_eq!(left, 0, "the deleted round's marks go with it");
    }
}
