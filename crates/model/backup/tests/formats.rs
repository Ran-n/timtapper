/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.504512
+ Revised: 	2026/12/05 22:26:54.381314
*/

//! Every backup format the Python app wrote reads back, using its own golden files (copied from
//! `tests/backup/golden/`), and broken files are refused with the sentence that names the place.

use timtapper_backup::{BackupError, is_card_code, is_set_code, parse_backup};
use timtapper_events::{GameResult, Kind};

const V1: &[u8] = include_bytes!("golden/v1.json");
const V2: &[u8] = include_bytes!("golden/v2.json");
const V3: &[u8] = include_bytes!("golden/v3.json");

fn refused(json: &str) -> String {
    parse_backup(json.as_bytes())
        .expect_err("the file is refused")
        .to_string()
}

fn with_events(events: &str) -> String {
    format!(r#"{{"format": "timtapper-backup", "version": 3, "events": {events}}}"#)
}

#[test]
fn version_3_reads_whole() {
    let events = parse_backup(V3).expect("v3 golden parses");
    assert_eq!(events.len(), 2);
    let first = &events[0];
    assert_eq!(first.name, "Sunday locals");
    assert_eq!(first.event_type.key(), "locals");
    assert_eq!(first.date, "2026-10-05");
    assert_eq!(first.leader.as_deref(), Some("OP01-001"));
    assert_eq!(
        (first.placement, first.players, first.set.as_deref()),
        (Some(3), Some(32), Some("OP16"))
    );
    assert_eq!(first.rounds[0].games[0].result, Some(GameResult::Win));
    assert_eq!(first.rounds[2].kind, Kind::TopCut);
}

#[test]
fn versions_1_and_2_read_as_one_game_rounds() {
    for golden in [V1, V2] {
        let events = parse_backup(golden).expect("old golden parses");
        let round = &events[0].rounds[0];
        assert_eq!((round.kind, round.best_of, round.games.len()), (Kind::Swiss, 1, 1));
        assert_eq!(
            round.games[0].chose_turn,
            Some(true),
            "won_die_roll becomes who chose the turn order"
        );
        assert_eq!(round.opponent.as_deref(), Some("OP01-060"));
    }
}

#[test]
fn version_1_has_no_placement() {
    let events = parse_backup(V1).expect("v1 parses");
    assert!(events.iter().all(|e| e.placement.is_none() && e.players.is_none()));
}

#[test]
fn a_legacy_draw_restores_as_a_loss_and_online_as_other() {
    let json = r#"{"format": "timtapper-backup", "version": 1, "events": [{"name": "x", "event_type": "online",
        "date": "2026-01-02", "rounds": [{"opponent": "OP01-060", "result": "D"}]}]}"#;
    let events = parse_backup(json.as_bytes()).expect("legacy values parse");
    assert_eq!(events[0].event_type.key(), "other");
    assert_eq!(events[0].rounds[0].games[0].result, Some(GameResult::Loss));
}

#[test]
fn a_bye_keeps_no_games_and_no_opponent() {
    let json = with_events(
        r#"[{"name": "x", "event_type": "locals", "date": "2026-01-02",
        "rounds": [{"kind": "bye", "best_of": 3, "games": [{"result": "W"}]}]}]"#,
    );
    let events = parse_backup(json.as_bytes()).expect("a bye parses");
    let bye = &events[0].rounds[0];
    assert_eq!(
        (bye.kind, bye.best_of, bye.games.len(), bye.opponent.as_ref()),
        (Kind::Bye, 1, 0, None)
    );
}

#[test]
fn files_that_are_no_backup_are_refused() {
    assert!(refused("not json").starts_with("not a JSON file"));
    assert_eq!(refused("[]"), "not a timtapper backup");
    assert_eq!(refused(r#"{"format": "other"}"#), "not a timtapper backup");
    assert_eq!(
        refused(r#"{"format": "timtapper-backup", "version": 9}"#),
        "unsupported backup version 9"
    );
    assert_eq!(
        refused(r#"{"format": "timtapper-backup", "version": true}"#),
        "unsupported backup version true"
    );
}

#[test]
fn errors_name_the_event_round_and_game() {
    let base = r#""name": "x", "event_type": "locals", "date": "2026-01-02""#;
    let cases = [
        (
            r#"[{"name": "x", "event_type": "nope", "date": "2026-01-02"}]"#.to_owned(),
            "event 1: unknown event type 'nope'",
        ),
        (
            format!(r#"[{{{base}, "date": "2026-02-30"}}]"#),
            "event 1: invalid date '2026-02-30'",
        ),
        (
            format!(r#"[{{{base}, "placement": 9, "players": 8}}]"#),
            "event 1: placement 9 is past the 8 players",
        ),
        (
            format!(r#"[{{{base}, "rounds": [{{"kind": "swiss"}}]}}]"#),
            "event 1, round 1: the opponent must be a leader code, not None",
        ),
        (
            format!(r#"[{{{base}, "rounds": [{{"opponent": "OP01-001", "best_of": 1, "games": [{{}}, {{}}]}}]}}]"#),
            "event 1, round 1: more games than a best of 1",
        ),
        (
            format!(r#"[{{{base}, "rounds": [{{"opponent": "OP01-001", "games": [{{"result": "X"}}]}}]}}]"#),
            "event 1, round 1, game 1: invalid result 'X'",
        ),
        (
            format!(r#"[{{{base}, "rounds": [{{"kind": "bye", "opponent": "OP01-001"}}]}}]"#),
            "event 1, round 1: a bye has no opponent, not 'OP01-001'",
        ),
    ];
    for (events, message) in cases {
        assert_eq!(refused(&with_events(&events)), message);
    }
}

#[test]
fn a_name_longer_than_the_database_takes_is_refused() {
    let long = "x".repeat(121);
    let json = with_events(&format!(
        r#"[{{"name": "{long}", "event_type": "locals", "date": "2026-01-02"}}]"#
    ));
    assert_eq!(refused(&json), "event 1: the name is longer than 120 characters");
}

#[test]
fn code_shapes_match_the_catalogue_rules() {
    assert!(is_card_code("OP01-001") && is_card_code("P-001") && is_card_code("PRB01-1"));
    assert!(!is_card_code("op01-001") && !is_card_code("OP01-") && !is_card_code("OP01") && !is_card_code("../x"));
    assert!(is_set_code("OP16") && is_set_code("PRB01") && is_set_code("P"));
    assert!(!is_set_code("16") && !is_set_code("OP16a") && !is_set_code(""));
}

#[test]
fn the_error_reads_as_its_message() {
    assert_eq!(BackupError::with("x {n}", &[("n", "1")]).to_string(), "x 1");
}
