/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.504512
+ Revised: 	2026/12/22 19:47:44.813112
*/

//! Every backup format the Python app wrote reads back, using its own golden files (copied from
//! `tests/backup/golden/`), and broken files are refused with the sentence that names the place.

use timtapper_backup::{BackupError, is_card_code, is_set_code, parse_backup};
use timtapper_events::{GameResult, Kind};

const V1: &[u8] = include_bytes!("golden/v1.json");
const V2: &[u8] = include_bytes!("golden/v2.json");
const V3: &[u8] = include_bytes!("golden/v3.json");
const V4: &[u8] = include_bytes!("golden/v4.json");
const V5: &[u8] = include_bytes!("golden/v5.json");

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

/// An event with two rounds: a Swiss round with three games (two played) and a bye.
fn event_with_rounds() -> timtapper_events::Event {
    timtapper_events::Event {
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 7,
        name: "Sunday locals".into(),
        event_type: timtapper_events::EventType::from_key("locals").expect("known"),
        date: "2026-10-05".into(),
        leader: Some(timtapper_events::LeaderRef {
            code: "OP01-001".into(),
            name: "Roronoa Zoro".into(),
        }),
        notes: "rainy".into(),
        store: String::new(),
        rounds: vec![swiss_round(), bye_round()],
        placement: Some(3),
        players: Some(32),
        dropped: false,
        finished: false,
        set_code: Some("OP16".into()),
    }
}

fn swiss_round() -> timtapper_events::Round {
    let game = |game_no, result, went_first, chose_turn| timtapper_events::Game {
        game_no,
        result,
        went_first,
        chose_turn,
    };
    timtapper_events::Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind: Kind::Swiss,
        opponent: Some(timtapper_events::LeaderRef {
            code: "OP02-004".into(),
            name: "Monkey D. Luffy".into(),
        }),
        best_of: 3,
        notes: "first game was close".into(),
        games: vec![
            game(1, Some(GameResult::Win), Some(true), None),
            game(2, Some(GameResult::Loss), Some(false), Some(true)),
            game(3, None, None, None),
        ],
    }
}

fn bye_round() -> timtapper_events::Round {
    timtapper_events::Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 2,
        kind: Kind::Bye,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: Vec::new(),
    }
}

#[test]
fn an_exported_event_reads_back_whole() {
    let event = event_with_rounds();
    let file = timtapper_backup::export_backup(
        std::slice::from_ref(&event),
        &std::collections::BTreeMap::new(),
        "2026-12-08T00:00:00Z",
    )
    .expect("exports");
    let back = parse_backup(&file).expect("reads back");
    assert_eq!(back.len(), 1);
    let read = &back[0];
    assert_eq!(
        (read.name.as_str(), read.date.as_str(), read.notes.as_str()),
        ("Sunday locals", "2026-10-05", "rainy")
    );
    assert_eq!(
        (read.leader.as_deref(), read.set.as_deref()),
        (Some("OP01-001"), Some("OP16"))
    );
    assert_eq!((read.placement, read.players), (Some(3), Some(32)));
    assert_eq!(read.rounds.len(), 2, "both rounds read back");
    let first = &read.rounds[0];
    assert_eq!((first.kind, first.best_of, first.games.len()), (Kind::Swiss, 3, 3));
    assert_eq!(first.opponent.as_deref(), Some("OP02-004"));
    assert_eq!(first.notes, "first game was close");
    assert_eq!(first.games[0].result, Some(GameResult::Win));
    assert_eq!(first.games[1].chose_turn, Some(true));
    assert_eq!(first.games[2].result, None);
    assert_eq!((read.rounds[1].kind, read.rounds[1].games.len()), (Kind::Bye, 0));
}

#[test]
fn a_code_longer_than_its_column_is_refused_naming_the_place() {
    let long_card = format!("OP01-{}", "1".repeat(20));
    let json = with_events(&format!(
        r#"[{{"name": "x", "event_type": "locals", "date": "2026-01-02", "leader": "{long_card}"}}]"#
    ));
    assert_eq!(refused(&json), "event 1: the leader code is longer than 24 characters");
    let long_set = format!("OP{}", "1".repeat(15));
    let json = with_events(&format!(
        r#"[{{"name": "x", "event_type": "locals", "date": "2026-01-02", "set": "{long_set}"}}]"#
    ));
    assert_eq!(refused(&json), "event 1: the set code is longer than 16 characters");
}

#[test]
fn a_round_opponent_longer_than_its_column_is_refused_naming_the_round() {
    let long = format!("OP01-{}", "1".repeat(20));
    let json = with_events(&format!(
        r#"[{{"name": "x", "event_type": "locals", "date": "2026-01-02", "rounds": [{{"opponent": "{long}", "best_of": 1, "games": []}}]}}]"#
    ));
    assert!(
        refused(&json).starts_with("event 1, round 1: the opponent code is longer than 24 characters"),
        "{}",
        refused(&json)
    );
}

/// An event of `count` rounds, as backup JSON text.
fn event_of_rounds(count: usize) -> String {
    let round = r#"{"opponent": "OP01-001", "best_of": 1, "games": []}"#;
    let rounds = vec![round; count].join(",");
    with_events(&format!(
        r#"[{{"name": "x", "event_type": "locals", "date": "2026-01-02", "rounds": [{rounds}]}}]"#
    ))
}

#[test]
fn an_event_with_more_rounds_than_the_backup_bound_is_refused() {
    let json = event_of_rounds(timtapper_backup::BACKUP_ROUNDS_MAX + 1);
    assert_eq!(refused(&json), "event 1: has more than 1000 rounds");
}

#[test]
fn an_event_past_the_app_limit_but_within_the_bound_is_read() {
    // an older database may hold more rounds than the app adds (the Python app had no cap): its backup restores
    let json = event_of_rounds(timtapper_events::ROUNDS_MAX + 1);
    let events = parse_backup(json.as_bytes()).expect("read");
    assert_eq!(events[0].rounds.len(), timtapper_events::ROUNDS_MAX + 1);
}

#[test]
fn an_export_of_an_event_with_65_rounds_reads_back_whole() {
    let mut event = event_with_rounds();
    event.rounds = (1..=65)
        .map(|round_no| timtapper_events::Round {
            source: timtapper_events::Source::Manual,
            table_no: None,
            opponent_name: None,
            opponent_member: None,
            user_set: std::collections::BTreeSet::default(),
            round_no,
            ..swiss_round()
        })
        .collect();
    let file = timtapper_backup::export_backup(
        std::slice::from_ref(&event),
        &std::collections::BTreeMap::new(),
        "2026-12-15T00:00:00Z",
    )
    .expect("exports");
    let back = parse_backup(&file).expect("the backup the app writes reads back");
    assert_eq!(back[0].rounds.len(), 65);
}

#[test]
fn edges_the_rules_allow_are_read() {
    let longest = "x".repeat(120);
    let json = with_events(&format!(
        r#"[{{"name": "{longest}", "event_type": "locals", "date": "2026-01-02", "placement": 8, "players": 8}}]"#
    ));
    let events = parse_backup(json.as_bytes()).expect("the longest name and last place read");
    assert_eq!((events[0].name.len(), events[0].placement), (120, Some(8)));
}

#[test]
fn required_fields_and_codes_are_checked() {
    let base = r#""event_type": "locals", "date": "2026-01-02""#;
    assert_eq!(
        refused(&with_events(&format!("[{{{base}}}]"))),
        "event 1: the name must be text, not None"
    );
    assert_eq!(
        refused(&with_events(&format!(r#"[{{"name": "  ", {base}}}]"#))),
        "event 1: the name must be text, not '  '"
    );
    assert!(
        refused(&with_events(&format!(
            r#"[{{"name": "x", {base}, "leader": "bogus"}}]"#
        )))
        .contains("'bogus'")
    );
    let round = |r: &str| refused(&with_events(&format!(r#"[{{"name": "x", {base}, "rounds": [{r}]}}]"#)));
    assert_eq!(
        round(r#"{"kind": "bogus", "opponent": "OP01-001"}"#),
        "event 1, round 1: unknown kind of round 'bogus'"
    );
    assert_eq!(
        round(r#"{"opponent": "OP01-001", "best_of": 2}"#),
        "event 1, round 1: best of must be 1 or 3, not 2"
    );
}

#[test]
fn a_refusal_fills_its_values_into_the_translated_template() {
    let error = parse_backup(
        with_events(r#"[{"name": "x", "event_type": "locals", "date": "2026-01-02", "placement": 9, "players": 8}]"#)
            .as_bytes(),
    )
    .expect_err("refused");
    let marked = error.translated(&|template: &str| format!("<{template}>"));
    assert_eq!(marked, "<event 1: placement 9 is past the 8 players>");
}

#[test]
fn a_file_over_the_size_cap_is_refused_before_it_is_parsed() {
    use timtapper_backup::MAX_BYTES;
    // not even JSON: the size is judged first, so an oversized file never gets parsed
    let oversized = vec![b' '; MAX_BYTES + 1];
    let error = parse_backup(&oversized).expect_err("over the cap");
    assert!(error.to_string().contains("50 MB"), "{error}");
    assert!(
        parse_backup(&vec![b' '; MAX_BYTES]).is_err(),
        "at the cap it is parsed (and is no backup)"
    );
}

#[test]
fn version_4_leaves_finished_to_the_restore() {
    // a file older than version 5 has no finished state: the restore reads it from the date
    let events = parse_backup(V4).expect("v4 golden parses");
    assert!(events.iter().all(|e| e.finished.is_none()));
}

#[test]
fn version_5_reads_finished_as_written() {
    let events = parse_backup(V5).expect("v5 golden parses");
    assert_eq!(
        events.iter().map(|e| e.finished).collect::<Vec<_>>(),
        [Some(true), Some(true)]
    );
}

#[test]
fn a_finished_event_exports_and_reads_back_finished() {
    let mut event = event_with_rounds();
    event.finished = true;
    let file = timtapper_backup::export_backup(
        std::slice::from_ref(&event),
        &std::collections::BTreeMap::new(),
        "2026-12-22T00:00:00Z",
    )
    .expect("exports");
    let back = parse_backup(&file).expect("reads back");
    assert_eq!(back[0].finished, Some(true), "a finished event stays finished");
}

#[test]
fn a_store_exports_and_reads_back_and_an_older_file_has_none() {
    let mut event = event_with_rounds();
    event.store = "Sample Store".into();
    let file = timtapper_backup::export_backup(
        std::slice::from_ref(&event),
        &std::collections::BTreeMap::new(),
        "2026-12-22T00:00:00Z",
    )
    .expect("exports");
    assert_eq!(parse_backup(&file).expect("reads back")[0].store, "Sample Store");
    assert!(
        parse_backup(V4)
            .expect("v4 golden parses")
            .iter()
            .all(|e| e.store.is_empty())
    );
}
