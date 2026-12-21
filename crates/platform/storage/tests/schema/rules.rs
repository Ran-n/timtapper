/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:47.180706
+ Revised: 	2026/12/21 14:27:47.180706
*/

//! Each rule the 0007 schema adds refuses what it must, and accepts what the app writes. Triggers are checked against
//! the same database the app writes to.

use super::{fresh_file, raw, refused};

/// A fresh database with one leader, one event (id 1, type `locals`) and one swiss round (id 1, best of 1) against it.
pub(crate) fn with_round(dir: &std::path::Path) -> rusqlite::Connection {
    let path = fresh_file(dir);
    let conn = raw(&path);
    conn.execute_batch(
        "INSERT INTO leader (code, name) VALUES ('OP01-001', 'Luffy');
         INSERT INTO event (name, event_type_id, date) VALUES ('Store', 2, '2026-12-20');
         INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of)
             VALUES (1, 1, 'swiss', (SELECT min(id) FROM leader), 1);",
    )
    .expect("a round");
    conn
}

#[test]
fn the_date_must_have_the_shape_of_a_date() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = raw(&fresh_file(dir.path()));
    let error = refused(
        &conn,
        "INSERT INTO event (name, event_type_id, date) VALUES ('x', 2, '2026-1-05');",
    );
    assert!(error.contains("ck_event_date"), "{error}");
    conn.execute_batch("INSERT INTO event (name, event_type_id, date) VALUES ('x', 2, '2026-01-05');")
        .expect("a full date is accepted");
}

#[test]
fn a_name_is_at_most_120_characters() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = raw(&fresh_file(dir.path()));
    let long = "a".repeat(121);
    let error = refused(
        &conn,
        &format!("INSERT INTO event (name, event_type_id, date) VALUES ('{long}', 2, '2026-01-05');"),
    );
    assert!(error.contains("ck_event_name_length"), "{error}");
    let exact = "a".repeat(120);
    conn.execute_batch(&format!(
        "INSERT INTO event (name, event_type_id, date) VALUES ('{exact}', 2, '2026-01-05');"
    ))
    .expect("120 characters are accepted");
}

#[test]
fn a_card_set_code_is_at_most_16_and_a_leader_code_at_most_24_characters() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = raw(&fresh_file(dir.path()));
    let set = refused(
        &conn,
        &format!("INSERT INTO card_set (code) VALUES ('{}');", "S".repeat(17)),
    );
    assert!(set.contains("ck_card_set_code_length"), "{set}");
    let leader = refused(
        &conn,
        &format!("INSERT INTO leader (code, name) VALUES ('{}', 'x');", "L".repeat(25)),
    );
    assert!(leader.contains("ck_leader_code_length"), "{leader}");
}

#[test]
fn dropped_and_the_turn_flags_are_0_or_1() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    let dropped = refused(
        &conn,
        "INSERT INTO event (name, event_type_id, date, dropped) VALUES ('x', 2, '2026-01-05', 2);",
    );
    assert!(dropped.contains("ck_event_dropped"), "{dropped}");
    let first = refused(
        &conn,
        "INSERT INTO game (match_id, game_no, went_first) VALUES (1, 1, 2);",
    );
    assert!(first.contains("ck_game_went_first"), "{first}");
    let chose = refused(
        &conn,
        "INSERT INTO game (match_id, game_no, chose_turn) VALUES (1, 1, 2);",
    );
    assert!(chose.contains("ck_game_chose_turn"), "{chose}");
}

#[test]
fn a_gathered_event_needs_its_tcg_plus_id_and_each_id_is_stored_once() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = raw(&fresh_file(dir.path()));
    let no_id = refused(
        &conn,
        "INSERT INTO event (name, event_type_id, date, source) VALUES ('x', 2, '2026-01-05', 'tcg_plus');",
    );
    assert!(no_id.contains("ck_event_tcg_plus_id"), "{no_id}");
    let unknown = refused(
        &conn,
        "INSERT INTO event (name, event_type_id, date, source) VALUES ('x', 2, '2026-01-05', 'web');",
    );
    assert!(unknown.contains("ck_event_source"), "{unknown}");
    conn.execute_batch(
        "INSERT INTO event (name, event_type_id, date, source, tcg_plus_event_id)
             VALUES ('x', 2, '2026-01-05', 'tcg_plus', 42);",
    )
    .expect("a gathered event with its id");
    let twice = refused(
        &conn,
        "INSERT INTO event (name, event_type_id, date, source, tcg_plus_event_id)
             VALUES ('y', 2, '2026-01-06', 'tcg_plus', 42);",
    );
    assert!(twice.contains("UNIQUE constraint failed"), "{twice}");
}
