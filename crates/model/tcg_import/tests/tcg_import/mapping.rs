/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:16.633659
+ Revised: 	2026/12/26 02:25:14.783870
*/

//! The event's fields: name, type, date, store, players, placement, dropped, leader, and the rounds' kinds.

use timtapper_events::Kind;
use timtapper_tcg_import::{Games, MapError, Outcome, Stages, TcgEvent, TcgOpponent, map_event};

use crate::helpers::{every_leader, finished, no_leader, no_set, own, played, row, running};

#[test]
fn an_event_takes_its_series_title_store_date_and_type() {
    let mapped = map_event(&running(9), &no_leader, &no_set).expect("maps");
    let event = mapped.event;
    assert_eq!(event.tcg_plus_event_id, 9);
    // the title is only its type: nothing is left for the name, so the store's name is the event's (`short_name`)
    assert_eq!(event.name, "Store A");
    assert_eq!(event.event_type.key(), "regional");
    assert_eq!(event.date, "2026-12-13");
    assert_eq!(event.store, "Store A", "the store is the store field, not the notes");
    assert_eq!(event.notes, "", "the notes are the person's alone");
    assert_eq!(event.players, Some(57), "no standings: the applicants count");
    assert_eq!(event.set_code, None);
}

#[test]
fn a_date_with_a_t_separator_gives_its_day_and_a_bad_one_is_refused() {
    let mut event = running(1);
    event.start = Some("2026-12-14T09:30:00".into());
    assert_eq!(
        map_event(&event, &no_leader, &no_set).expect("maps").event.date,
        "2026-12-14"
    );
    event.start = Some("13/12/2026".into());
    assert_eq!(map_event(&event, &no_leader, &no_set).err(), Some(MapError::NoDate));
    event.start = None;
    assert_eq!(map_event(&event, &no_leader, &no_set).err(), Some(MapError::NoDate));
}

#[test]
fn a_blank_series_title_falls_back_to_the_store_then_the_id() {
    let mut event = running(42);
    event.series_title = Some("  ".into());
    let mapped = map_event(&event, &no_leader, &no_set).expect("maps");
    assert_eq!(mapped.event.name, "Store A");
    assert_eq!(mapped.event.event_type.key(), "other");
    event.organizer = None;
    assert_eq!(
        map_event(&event, &no_leader, &no_set).expect("maps").event.name,
        "TCG+ event 42"
    );
}

#[test]
fn a_long_name_is_cut_to_the_names_limit_on_a_character_boundary() {
    let mut event = running(1);
    event.series_title = Some("é".repeat(300));
    let name = map_event(&event, &no_leader, &no_set).expect("maps").event.name;
    assert_eq!(name.chars().count(), timtapper_events::EVENT_NAME_MAX);
}

#[test]
fn a_long_store_is_cut_to_the_limit_the_database_takes() {
    let mut event = running(1);
    event.organizer = Some("é".repeat(300));
    let store = map_event(&event, &no_leader, &no_set).expect("maps").event.store;
    assert_eq!(store.chars().count(), timtapper_events::STORE_MAX);
}

#[test]
fn the_leader_is_kept_only_when_the_catalogue_knows_the_code() {
    let mut event = running(1);
    event.leader = Some("ST10-002".into());
    assert_eq!(
        map_event(&event, &every_leader, &no_set)
            .expect("maps")
            .event
            .leader
            .as_deref(),
        Some("ST10-002")
    );
    assert_eq!(map_event(&event, &no_leader, &no_set).expect("maps").event.leader, None);
}

#[test]
fn a_running_event_has_no_placement_but_a_finished_one_has_the_own_rank() {
    let table = || vec![row(1), row(2), row(3), row(4), own(5)];
    let mut event = running(1);
    event.standings = table();
    assert_eq!(
        map_event(&event, &no_leader, &no_set).expect("maps").event.placement,
        None
    );
    let mut over = finished(1);
    over.standings = table();
    let mapped = map_event(&over, &no_leader, &no_set).expect("maps").event;
    assert_eq!(mapped.placement, Some(5));
    assert_eq!(mapped.players, Some(5), "players are the standings' rows");
}

#[test]
fn a_placement_past_the_field_is_left_out_rather_than_refused() {
    let mut over = finished(1);
    over.standings = vec![row(1)];
    over.applicants = None;
    let mut own = own(7);
    own.rank = Some(7);
    over.standings.push(own);
    let mapped = map_event(&over, &no_leader, &no_set).expect("maps").event;
    assert_eq!(mapped.placement, None, "the field is the two rows: 7 is past it");
}

#[test]
fn a_swiss_only_player_who_left_before_the_end_is_dropped_and_a_finished_full_one_is_not() {
    let mut early = finished(1);
    early.stages = Stages::SwissOnly;
    early.swiss_rounds = Some(4);
    early.rounds = vec![played(1, Some(true), 1, 0), played(2, Some(false), 0, 1)];
    assert!(map_event(&early, &no_leader, &no_set).expect("maps").event.dropped);
    let mut full = finished(1);
    full.stages = Stages::SwissOnly;
    full.rounds = (1..=4).map(|n| played(n, Some(n != 2), 1, 0)).collect();
    assert!(!map_event(&full, &no_leader, &no_set).expect("maps").event.dropped);
    let mut running_short = running(1);
    running_short.stages = Stages::SwissOnly;
    running_short.rounds = vec![played(1, Some(true), 1, 0)];
    assert!(
        !map_event(&running_short, &no_leader, &no_set)
            .expect("maps")
            .event
            .dropped,
        "not over yet"
    );
}

#[test]
fn a_player_out_of_a_top_cut_is_not_read_as_dropped_even_with_fewer_rounds_than_the_swiss_count() {
    let mut event = finished(1);
    event.swiss_rounds = Some(13);
    event.rounds = (1..=10).map(|n| played(n, Some(true), 2, 0)).collect();
    assert!(
        !map_event(&event, &no_leader, &no_set).expect("maps").event.dropped,
        "the top-cut count is unverified"
    );
}

#[test]
fn a_regional_of_ten_swiss_rounds_and_a_cut_has_its_cut_rounds_as_top_cut() {
    let mut event = finished(1);
    event.games = Some(Games::Three);
    event.swiss_rounds = Some(10);
    event.rounds = (1..=13).map(|n| played(n, Some(true), 2, 0)).collect();
    let mapped = map_event(&event, &no_leader, &no_set).expect("maps").event;
    assert_eq!(mapped.rounds.len(), 13);
    assert!(mapped.rounds[..10].iter().all(|r| r.kind == Kind::Swiss));
    assert!(
        mapped.rounds[10..]
            .iter()
            .all(|r| r.kind == Kind::TopCut && r.best_of == 3)
    );
    assert!(!mapped.dropped);
}

#[test]
fn a_running_events_round_past_its_last_table_is_swiss_up_to_the_rules_number() {
    // 64 players play 6 Swiss rounds; the standings are of round 3 while round 4 is played
    let mut event = running(1);
    event.stages = Stages::SwissThenCut;
    event.applicants = Some(64);
    event.standings = Vec::new();
    event.swiss_rounds = Some(3);
    event.rounds = (1..=7).map(|n| played(n, Some(true), 1, 0)).collect();
    let kinds = |event: &TcgEvent| -> Vec<Kind> {
        let mapped = map_event(event, &no_leader, &no_set).expect("maps").event;
        mapped.rounds.iter().map(|r| r.kind).collect()
    };
    let while_running = kinds(&event);
    assert!(
        while_running[..6].iter().all(|k| *k == Kind::Swiss),
        "{while_running:?}"
    );
    assert_eq!(while_running[6], Kind::TopCut, "past the rules' six");
    event.outcome = Outcome::Finished;
    assert_eq!(
        kinds(&event)[3],
        Kind::TopCut,
        "over: the standings' round is the Swiss count"
    );
}

#[test]
fn a_bracket_only_event_is_all_top_cut_and_a_swiss_only_one_all_swiss() {
    let mut bracket = running(1);
    bracket.stages = Stages::BracketOnly;
    bracket.rounds = vec![played(1, Some(true), 2, 0)];
    assert_eq!(
        map_event(&bracket, &no_leader, &no_set).expect("maps").event.rounds[0].kind,
        Kind::TopCut
    );
    let mut swiss = running(1);
    swiss.stages = Stages::SwissOnly;
    swiss.rounds = vec![played(5, Some(true), 1, 0)];
    assert_eq!(
        map_event(&swiss, &no_leader, &no_set).expect("maps").event.rounds[0].kind,
        Kind::Swiss
    );
}

#[test]
fn a_bye_is_a_bye_with_no_games_and_a_win_by_its_kind() {
    let mut event = running(1);
    let mut bye = played(2, Some(true), 0, 0);
    bye.opponent = TcgOpponent::Bye;
    event.rounds = vec![bye];
    let round = &map_event(&event, &no_leader, &no_set).expect("maps").event.rounds[0];
    assert_eq!(round.kind, Kind::Bye);
    assert!(round.games.is_empty());
    assert!(round.opponent.is_none() && round.opponent_name.is_none());
    assert_eq!(round.table_no.as_deref(), Some("2"));
}

#[test]
fn an_unknown_opponent_has_no_name_and_no_number() {
    let mut event = running(1);
    let mut hidden = played(3, None, 0, 0);
    hidden.opponent = TcgOpponent::Unknown;
    event.rounds = vec![hidden];
    let round = &map_event(&event, &no_leader, &no_set).expect("maps").event.rounds[0];
    assert!(round.opponent_name.is_none() && round.opponent_member.is_none());
    assert!(round.opponent.is_none(), "leader to fill");
}

#[test]
fn rounds_without_a_usable_number_or_a_repeated_one_are_skipped_and_counted() {
    let mut event = running(1);
    let mut none = played(1, Some(true), 1, 0);
    none.round_no = None;
    let mut zero = played(0, Some(true), 1, 0);
    zero.round_no = Some(0);
    event.rounds = vec![
        played(1, Some(true), 1, 0),
        none,
        zero,
        played(1, Some(false), 0, 1),
        played(2, Some(true), 1, 0),
    ];
    let mapped = map_event(&event, &no_leader, &no_set).expect("maps");
    assert_eq!(mapped.skipped_rounds, 3);
    let numbers: Vec<u32> = mapped.event.rounds.iter().map(|r| r.round_no).collect();
    assert_eq!(numbers, [1, 2]);
}

#[test]
fn an_event_takes_the_set_its_day_falls_in_and_none_when_there_is_none() {
    let event = running(9);
    let day = map_event(&event, &no_leader, &no_set).expect("maps").event.date;
    let set_of_the_day = |asked: &str| (asked == day).then(|| "OP01".to_owned());
    assert_eq!(
        map_event(&event, &no_leader, &set_of_the_day)
            .expect("maps")
            .event
            .set_code
            .as_deref(),
        Some("OP01")
    );
    assert_eq!(
        map_event(&event, &no_leader, &no_set).expect("maps").event.set_code,
        None
    );
}

#[test]
fn an_event_is_named_by_what_tells_it_apart() {
    let mut event = running(9);
    event.series_title = Some("Regional Madrid December 2026".into());
    let mapped = map_event(&event, &no_leader, &no_set).expect("maps");
    assert_eq!(
        mapped.event.name, "Madrid",
        "the game, the type and the date are the card's and the list's"
    );
}
