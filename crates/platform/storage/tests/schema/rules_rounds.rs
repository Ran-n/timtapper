/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:47.371776
+ Revised: 	2026/12/21 14:27:47.371776
*/

//! The round-side rules: a bye's leader, a standing row, a mark's entity and field, the round cap and the game triggers,
//! and the marks a deleted event or round takes with it.

use super::{count, refused};

use super::rules::with_round;

#[test]
fn a_bye_has_no_opponent_leader_but_a_played_round_may_lack_one() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    let bye = refused(
        &conn,
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of)
             VALUES (1, 2, 'bye', (SELECT min(id) FROM leader), 1);",
    );
    assert!(bye.contains("ck_match_bye_has_no_opponent"), "{bye}");
    conn.execute_batch(
        "INSERT INTO \"match\" (event_id, round_no, kind, best_of, source) VALUES (1, 2, 'top_cut', 3, 'tcg_plus');
         INSERT INTO \"match\" (event_id, round_no, kind, best_of) VALUES (1, 3, 'bye', 1);",
    )
    .expect("a played round with no leader to fill, and a bye");
    let source = refused(
        &conn,
        "INSERT INTO \"match\" (event_id, round_no, kind, best_of, source) VALUES (1, 4, 'swiss', 1, 'web');",
    );
    assert!(source.contains("ck_match_source"), "{source}");
}

#[test]
fn a_standing_row_is_checked_in_range_and_keyed_by_its_position() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    let row = |position: i64, rank: i64, is_self: i64, wins: i64| {
        format!(
            "INSERT INTO standing (event_id, round_no, position, rank, player_name, wins, losses, draws, points,
                 is_self) VALUES (1, 1, {position}, {rank}, 'P', {wins}, 0, 0, 3, {is_self});"
        )
    };
    conn.execute_batch(&row(1, 1, 1, 2)).expect("a row");
    let rank_zero = refused(&conn, &row(2, 0, 0, 1));
    assert!(rank_zero.contains("ck_standing_rank"), "{rank_zero}");
    let flag = refused(&conn, &row(3, 3, 2, 1));
    assert!(flag.contains("ck_standing_is_self"), "{flag}");
    let negative = refused(&conn, &row(4, 4, 0, -1));
    assert!(negative.contains("ck_standing_counts"), "{negative}");
    let repeated = refused(&conn, &row(1, 2, 0, 1));
    assert!(repeated.contains("UNIQUE constraint failed"), "{repeated}");
    let tied = refused(&conn, &row(0, 1, 0, 1));
    assert!(tied.contains("ck_standing_position"), "{tied}");
}

#[test]
fn a_mark_names_an_entity_and_a_field_of_that_entity() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    let entity = refused(&conn, "INSERT INTO user_edit VALUES ('club', 1, 'name');");
    assert!(entity.contains("ck_user_edit_entity"), "{entity}");
    let field = refused(&conn, "INSERT INTO user_edit VALUES ('event', 1, 'favourite');");
    assert!(field.contains("ck_user_edit_field"), "{field}");
    let crossed = refused(&conn, "INSERT INTO user_edit VALUES ('event', 1, 'kind');");
    assert!(crossed.contains("ck_user_edit_field"), "{crossed}");
    conn.execute_batch("INSERT INTO user_edit VALUES ('match', 1, 'kind');")
        .expect("a round's own field");
}

#[test]
fn a_sixty_fifth_round_of_an_event_is_refused_by_the_database_too() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    conn.execute_batch(
        "WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i + 1 FROM n WHERE i < 64)
         INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of)
         SELECT 1, i, 'swiss', (SELECT min(id) FROM leader), 1 FROM n;",
    )
    .expect("64 rounds");
    assert_eq!(count(&conn, "match"), 64);
    let refusal = refused(
        &conn,
        "INSERT INTO \"match\" (event_id, round_no, kind, opponent_leader_id, best_of)
             VALUES (1, 65, 'swiss', (SELECT min(id) FROM leader), 1);",
    );
    assert!(refusal.contains("at most 64 rounds"), "{refusal}");
}

#[test]
fn a_game_past_its_best_of_is_refused_and_a_best_of_cannot_drop_a_game() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    let past = refused(&conn, "INSERT INTO game (match_id, game_no) VALUES (1, 2);");
    assert!(past.contains("past the best of"), "{past}");
    conn.execute_batch(
        "UPDATE \"match\" SET best_of = 3 WHERE id = 1; INSERT INTO game (match_id, game_no) VALUES (1, 2);",
    )
    .expect("a best of 3 holds game 2");
    let shrink = refused(&conn, "UPDATE \"match\" SET best_of = 1 WHERE id = 1;");
    assert!(shrink.contains("keeps a game past its best of"), "{shrink}");
}

#[test]
fn the_marks_of_a_deleted_event_or_round_go_with_it() {
    let dir = tempfile::tempdir().expect("temp dir");
    let conn = with_round(dir.path());
    conn.execute_batch(
        "INSERT INTO user_edit VALUES ('event', 1, 'name');
         INSERT INTO user_edit VALUES ('match', 1, 'kind');
         DELETE FROM \"match\" WHERE id = 1;",
    )
    .expect("marks and a round delete");
    assert_eq!(count(&conn, "user_edit"), 1, "only the event's mark is left");
    conn.execute_batch("DELETE FROM event WHERE id = 1;")
        .expect("event delete");
    assert_eq!(count(&conn, "user_edit"), 0, "its mark goes too");
    assert_eq!(count(&conn, "standing"), 0);
}
