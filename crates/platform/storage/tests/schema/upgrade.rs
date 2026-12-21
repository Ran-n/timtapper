/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:47.570699
+ Revised: 	2026/12/21 14:27:47.570699
*/

//! The upgrade from 0006 to 0007: every row of every table survives with its values, the new columns take their
//! defaults, a row the new rules refuse stops the upgrade and changes nothing, and a long round list is kept.

use rusqlite::Connection;
use timtapper_events::{EventStore, StoreError};
use timtapper_storage::SqliteStore;

use super::{EDITED, FIXTURE, copy_of, count, dump, raw};

/// The tables the 0006 schema has, each with its 0006 column count (the new columns come after them).
const TABLES: [(&str, usize); 8] = [
    ("color", 2),
    ("card_set", 4),
    ("leader", 4),
    ("leader_color", 2),
    ("event_type", 2),
    ("game", 6),
    ("match", 7),
    ("event", 11),
];

fn snapshot(path: &std::path::Path) -> Vec<(&'static str, Vec<Vec<String>>)> {
    let conn = raw(path);
    TABLES.iter().map(|(t, n)| (*t, dump(&conn, t, Some(*n)))).collect()
}

#[test]
fn every_row_of_the_python_fixtures_survives_the_upgrade_unchanged() {
    for fixture in [FIXTURE, EDITED] {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = copy_of(fixture, dir.path());
        let before = snapshot(&path);
        drop(SqliteStore::open(&path).expect("the 0006 file upgrades"));
        let conn = raw(&path);
        for (table, rows) in before {
            let after = dump(&conn, table, Some(rows.first().map_or(0, Vec::len)));
            assert_eq!(after, rows, "table {table} keeps its rows and values");
        }
        let revision: String = conn
            .query_row("SELECT version_num FROM alembic_version", [], |r| r.get(0))
            .expect("revision");
        assert_eq!(revision, "0007");
        let mut stmt = conn.prepare("PRAGMA foreign_key_check").expect("prepare");
        let dangling = stmt.query([]).expect("query").next().expect("row").is_some();
        assert!(!dangling, "no reference is left dangling");
    }
}

#[test]
fn the_new_columns_take_their_defaults_on_the_old_rows() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of(EDITED, dir.path());
    drop(SqliteStore::open(&path).expect("upgrades"));
    let conn = raw(&path);
    let not_manual: i64 = conn
        .query_row(
            "SELECT (SELECT count(*) FROM event WHERE source <> 'manual' OR tcg_plus_event_id IS NOT NULL
                 OR refreshed_at IS NOT NULL)
                  + (SELECT count(*) FROM \"match\" WHERE source <> 'manual' OR table_no IS NOT NULL
                 OR opponent_name IS NOT NULL OR opponent_member IS NOT NULL)
                  + (SELECT count(*) FROM user_edit) + (SELECT count(*) FROM standing)",
            [],
            |r| r.get(0),
        )
        .expect("count");
    assert_eq!(not_manual, 0, "every old row is manual, unmarked and without standings");
}

#[test]
fn a_row_the_new_rules_refuse_stops_the_upgrade_and_changes_nothing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of(FIXTURE, dir.path());
    let before = snapshot(&path);
    raw(&path)
        .execute(
            "INSERT INTO event (name, event_type_id, date) VALUES (?1, 2, '2026-12-20')",
            [&"x".repeat(121)],
        )
        .expect("0006 accepts a 121-character name: it had no such rule");
    let refused_at = match SqliteStore::open(&path) {
        Err(StoreError::Database(text)) => text,
        other => panic!("the upgrade should refuse the name: {:?}", other.map(|_| ())),
    };
    assert!(refused_at.contains("ck_event_name_length"), "{refused_at}");
    assert!(refused_at.contains("nothing changed"), "{refused_at}");
    let conn = raw(&path);
    let revision: String = conn
        .query_row("SELECT version_num FROM alembic_version", [], |r| r.get(0))
        .expect("revision");
    assert_eq!(revision, "0006", "the file stays at the old revision");
    assert_eq!(
        count(&conn, "event"),
        i64::try_from(before[7].1.len()).expect("a row count") + 1,
        "the row is still there"
    );
}

#[test]
fn a_long_round_list_from_the_python_app_is_kept_whole_by_the_upgrade() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of(FIXTURE, dir.path());
    {
        let conn: Connection = Connection::open(&path).expect("open");
        conn.execute_batch(
            "INSERT INTO event (name, event_type_id, date) VALUES ('Long', 2, '2026-12-20');
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 70)
             INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of)
             SELECT (SELECT max(id) FROM event), i, 'swiss', (SELECT min(id) FROM leader), 1 FROM n;",
        )
        .expect("the 0006 database holds 70 rounds");
    }
    let store = SqliteStore::open(&path).expect("upgrades");
    let long = store
        .events()
        .expect("reads")
        .into_iter()
        .find(|e| e.name == "Long")
        .expect("the event");
    assert_eq!(long.rounds.len(), 70, "no round is dropped by the upgrade");
}

#[test]
fn a_fresh_install_and_an_upgraded_fixture_have_the_same_schema() {
    let fresh_dir = tempfile::tempdir().expect("temp dir");
    let fresh = super::fresh_file(fresh_dir.path());
    let upgraded_dir = tempfile::tempdir().expect("temp dir");
    let upgraded = copy_of(FIXTURE, upgraded_dir.path());
    drop(SqliteStore::open(&upgraded).expect("upgrades"));
    let sql = |path: &std::path::Path| -> Vec<String> {
        let conn = raw(path);
        let mut stmt = conn
            .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name")
            .expect("prepare");
        stmt.query_map([], |r| r.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    };
    assert_eq!(sql(&fresh), sql(&upgraded));
}
