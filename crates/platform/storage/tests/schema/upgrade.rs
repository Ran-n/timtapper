/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:47.570699
+ Revised: 	2026/12/23 00:09:29.535159
*/

//! The upgrades from 0006 and 0007 to 0009 (through 0008): every row of every table survives with its values, the new columns take
//! their defaults, a row the new rules refuse stops the upgrade and changes nothing, and a long round list is kept.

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
        assert_eq!(revision, "0009");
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

/// The 0007 rebuild (`migrate_0007.sql`) applied by hand to a copy of the 0006 fixture: a file at revision 0007.
fn a_0007_file(dir: &std::path::Path) -> std::path::PathBuf {
    let path = copy_of(FIXTURE, dir);
    let conn = raw(&path);
    // the rebuild runs with foreign keys off, as `migrate::to_0007` runs it
    conn.pragma_update(None, "foreign_keys", false)
        .expect("foreign keys off");
    conn.execute_batch(include_str!("../../src/migrate_0007.sql"))
        .expect("the 0007 rebuild applies to the 0006 fixture");
    path
}

/// The finished state of every event named `name` in the file, in order.
fn finished_named(path: &std::path::Path, name: &str) -> Vec<i64> {
    raw(path)
        .prepare("SELECT finished FROM event WHERE name = ?1 ORDER BY id")
        .expect("prepare")
        .query_map([name], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[test]
fn a_0007_file_upgrades_with_past_events_finished_and_future_ones_open() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = a_0007_file(dir.path());
    raw(&path)
        .execute_batch(
            "INSERT INTO event (name, event_type_id, date) VALUES ('past', 2, '2000-01-01');
             INSERT INTO event (name, event_type_id, date) VALUES ('future', 2, '2099-01-01');",
        )
        .expect("events");
    raw(&path)
        .execute(
            "INSERT INTO event (name, event_type_id, date) VALUES ('today', 2, ?1)",
            [timtapper_clock::today_local()],
        )
        .expect("an event of today");
    drop(SqliteStore::open(&path).expect("the 0007 file upgrades"));
    assert_eq!(finished_named(&path, "past"), [1], "a past event arrives closed");
    assert_eq!(finished_named(&path, "future"), [0], "a future event stays in progress");
    assert_eq!(
        finished_named(&path, "today"),
        [0],
        "an event of today stays in progress"
    );
}

#[test]
fn the_finished_column_refuses_a_value_other_than_0_or_1() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of(FIXTURE, dir.path());
    drop(SqliteStore::open(&path).expect("upgrades"));
    let refused = raw(&path).execute("UPDATE event SET finished = 2", []);
    assert!(refused.is_err(), "finished holds 0 or 1 only");
}

#[test]
fn the_user_edit_rule_accepts_the_finished_mark() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = copy_of(FIXTURE, dir.path());
    drop(SqliteStore::open(&path).expect("upgrades"));
    raw(&path)
        .execute(
            "INSERT INTO user_edit (entity, entity_id, field) SELECT 'event', id, 'finished' FROM event LIMIT 1",
            [],
        )
        .expect("the finished mark is a known event field");
    let refused = raw(&path).execute(
        "INSERT INTO user_edit (entity, entity_id, field) VALUES ('event', 1, 'nope')",
        [],
    );
    assert!(refused.is_err(), "an unknown field is still refused");
}

#[test]
fn a_games_mark_becomes_the_turn_order_of_each_game_the_round_has() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = a_0007_file(dir.path());
    raw(&path)
        .execute_batch(
            "INSERT INTO event (name, event_type_id, date) VALUES ('e', 2, '2026-12-01');
             INSERT INTO \"match\" (event_id, round_no, kind, best_of) VALUES (last_insert_rowid(), 1, 'swiss', 3);
             INSERT INTO user_edit (entity, entity_id, field) VALUES ('match', last_insert_rowid(), 'games');
             INSERT INTO event (name, event_type_id, date) VALUES ('bo1', 2, '2026-12-02');
             INSERT INTO \"match\" (event_id, round_no, kind, best_of) VALUES (last_insert_rowid(), 1, 'swiss', 1);
             INSERT INTO user_edit (entity, entity_id, field) VALUES ('match', last_insert_rowid(), 'games');",
        )
        .expect("rounds with a games mark");
    drop(SqliteStore::open(&path).expect("the 0007 file upgrades"));
    let marks: Vec<String> = raw(&path)
        .prepare("SELECT u.field FROM user_edit u JOIN \"match\" m ON m.id = u.entity_id WHERE m.best_of = 3 ORDER BY u.field")
        .expect("prepare")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(marks, ["turn_order:1", "turn_order:2", "turn_order:3"]);
    let bo1: Vec<String> = raw(&path)
        .prepare("SELECT u.field FROM user_edit u JOIN \"match\" m ON m.id = u.entity_id WHERE m.best_of = 1 ORDER BY u.field")
        .expect("prepare")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows");
    assert_eq!(bo1, ["turn_order:1"]);
}

#[test]
fn an_imported_events_notes_move_to_its_store_unless_the_person_edited_them() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = a_0007_file(dir.path());
    raw(&path)
        .execute_batch(
            "INSERT INTO event (name, event_type_id, date, notes, source, tcg_plus_event_id)
                VALUES ('gathered', 2, '2026-12-01', 'Sample Store', 'tcg_plus', 9101);
             INSERT INTO event (name, event_type_id, date, notes, source, tcg_plus_event_id)
                VALUES ('edited', 2, '2026-12-02', 'my words', 'tcg_plus', 9102);
             INSERT INTO user_edit (entity, entity_id, field) SELECT 'event', id, 'notes' FROM event WHERE name = 'edited';
             INSERT INTO event (name, event_type_id, date, notes) VALUES ('typed', 2, '2026-12-03', 'kept');",
        )
        .expect("events");
    drop(SqliteStore::open(&path).expect("the 0007 file upgrades"));
    let row = |name: &str| -> (String, String) {
        raw(&path)
            .query_row("SELECT store, notes FROM event WHERE name = ?1", [name], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .expect("row")
    };
    assert_eq!(row("gathered"), ("Sample Store".into(), String::new()));
    assert_eq!(
        row("edited"),
        (String::new(), "my words".into()),
        "an edited note stays"
    );
    assert_eq!(
        row("typed"),
        (String::new(), "kept".into()),
        "a typed event keeps its notes"
    );
}
