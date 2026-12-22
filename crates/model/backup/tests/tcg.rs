/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:36.758836
+ Revised: 	2026/12/22 17:46:25.707247
*/

//! Version 4 of the backup: the Bandai TCG+ fields (where a row came from, the person's marks, each round's standings)
//! read whole, and the rules they must keep are refused with the sentence that names the place. Names and membership
//! numbers never appear in a refusal.

use std::collections::BTreeSet;

use timtapper_backup::parse_backup;
use timtapper_events::{EventField, RoundField, Source};

const V4: &[u8] = include_bytes!("golden/v4.json");

fn refused(json: &str) -> String {
    parse_backup(json.as_bytes())
        .expect_err("the file is refused")
        .to_string()
}

/// A version 4 file holding `events` (JSON objects, as text).
fn with_events(events: &str) -> String {
    format!(r#"{{"format": "timtapper-backup", "version": 4, "events": [{events}]}}"#)
}

/// A minimal event with `extra` fields appended.
fn event(extra: &str) -> String {
    format!(
        r#"{{"name": "Store", "event_type": "locals", "date": "2026-12-20", "rounds": []{}{extra}}}"#,
        if extra.is_empty() { "" } else { "," }
    )
}

#[test]
fn version_4_reads_the_tcg_plus_fields_whole() {
    let events = parse_backup(V4).expect("the v4 golden parses");
    assert_eq!(events.len(), 2);
    let manual = &events[0].origin;
    assert_eq!(
        (manual.source, manual.tcg_plus_event_id, manual.refreshed_at.as_deref()),
        (Source::Manual, None, None)
    );
    let gathered = &events[1];
    let origin = &gathered.origin;
    assert_eq!(origin.source, Source::TcgPlus);
    assert_eq!(origin.tcg_plus_event_id, Some(1_234_567));
    assert_eq!(origin.refreshed_at.as_deref(), Some("2026-12-20 18:30:00"));
    assert_eq!(origin.user_set, BTreeSet::from([EventField::Notes, EventField::Leader]));
    assert_eq!(origin.standings.len(), 2);
    let first = &origin.standings[0];
    assert_eq!((first.round_no, first.row.position, first.row.rank), (2, 1, 1));
    assert_eq!(first.row.member.as_deref(), Some("1000001"));
    assert_eq!(first.row.omw, Some(58.3));
    assert!(first.row.is_self && first.row.member.is_some());
    assert!(origin.standings[1].row.omw.is_some());
    assert_eq!(origin.standings[1].row.member, None, "a hidden number reads as absent");
}

#[test]
fn a_round_gathered_without_its_leader_reads_as_leader_to_fill() {
    let events = parse_backup(V4).expect("parses");
    let round = &events[1].rounds[0];
    assert_eq!(round.kind, timtapper_events::Kind::Swiss);
    assert_eq!(round.opponent, None, "leader to fill");
    assert_eq!(round.origin.source, Source::TcgPlus);
    assert_eq!(round.origin.table_no.as_deref(), Some("12"));
    assert_eq!(round.origin.opponent_name.as_deref(), Some("Sample Player"));
    assert_eq!(round.origin.opponent_member.as_deref(), Some("1000001"));
    assert_eq!(
        round.origin.user_set,
        BTreeSet::from([
            RoundField::TurnOrder(1),
            RoundField::TurnOrder(2),
            RoundField::TurnOrder(3)
        ]),
        "a version 4 games mark is the turn order of each game"
    );
}

#[test]
fn a_manual_round_still_needs_its_leader_in_version_3() {
    let json = r#"{"format": "timtapper-backup", "version": 3, "events": [{"name": "Store", "event_type": "locals",
        "date": "2026-12-20", "rounds": [{"kind": "swiss", "best_of": 1, "games": []}]}]}"#;
    assert!(refused(json).contains("opponent"), "{}", refused(json));
}

#[test]
fn the_same_tcg_plus_event_listed_twice_is_refused_where_it_is_listed_again() {
    let one = event(r#""source": "tcg_plus", "tcg_plus_event_id": 77"#);
    let error = refused(&with_events(&format!("{one}, {one}")));
    assert!(error.contains("event 2") && error.contains("listed twice"), "{error}");
}

#[test]
fn a_gathered_event_without_its_tcg_plus_id_is_refused() {
    let error = refused(&with_events(&event(r#""source": "tcg_plus""#)));
    assert!(error.contains("no TCG+ id"), "{error}");
}

#[test]
fn an_unknown_source_is_refused() {
    let error = refused(&with_events(&event(r#""source": "web""#)));
    assert!(error.contains("unknown source"), "{error}");
}

#[test]
fn a_mark_naming_no_field_is_refused() {
    let error = refused(&with_events(&event(r#""user_set": ["favourite_colour"]"#)));
    assert!(error.contains("unknown marked field"), "{error}");
}

#[test]
fn a_standing_with_no_position_is_refused_with_its_place() {
    let standings = r#""standings": [{"round": 1, "position": 0, "rank": 1, "wins": 1, "losses": 0, "draws": 0,
        "points": 3, "is_self": false}]"#;
    let error = refused(&with_events(&event(standings)));
    assert!(error.contains("event 1") && error.contains("position"), "{error}");
}

#[test]
fn a_standing_repeating_its_round_and_position_is_refused() {
    let row = r#"{"round": 1, "position": 4, "rank": 4, "wins": 1, "losses": 1, "draws": 0, "points": 3,
        "is_self": false}"#;
    let error = refused(&with_events(&event(&format!(r#""standings": [{row}, {row}]"#))));
    assert!(error.contains("repeats"), "{error}");
}

#[test]
fn a_percentage_over_a_hundred_is_refused_and_no_name_is_echoed() {
    let standings = r#""standings": [{"round": 1, "position": 1, "rank": 1, "player": "Secret Name", "wins": 1,
        "losses": 0, "draws": 0, "points": 3, "omw": 150.0, "is_self": true}]"#;
    let error = refused(&with_events(&event(standings)));
    assert!(error.contains("percentage"), "{error}");
    assert!(
        !error.contains("Secret Name"),
        "a name never reaches a message: {error}"
    );
}

#[test]
fn a_bye_with_an_opponent_is_refused_in_version_4() {
    let round = r#"{"kind": "bye", "opponent": "OP01-060", "best_of": 1, "games": []}"#;
    let json = format!(
        r#"{{"format": "timtapper-backup", "version": 4, "events": [{{"name": "Store", "event_type": "locals",
        "date": "2026-12-20", "rounds": [{round}]}}]}}"#
    );
    let error = refused(&json);
    assert!(error.contains("a bye has no opponent"), "{error}");
}
