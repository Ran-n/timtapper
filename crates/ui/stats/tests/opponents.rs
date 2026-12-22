/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:20:22.528444
+ Revised: 	2026/12/22 23:23:04.162738
*/

//! The Opponents section rendered to HTML: the empty lines, the first ten rows and "Show all", and the row's numbers.
//! A tap (opening a row, opening its event) needs a click, so the rendered suite checks it.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use timtapper_events::{Event, EventType, Game, GameResult, Kind, Round, Source};
use timtapper_stats::Filters;
use timtapper_ui_shared::test_support::{Harness, Setup, render_with};
use timtapper_ui_stats::OpponentsSection;

/// The props of the test screen: the setup the harness needs, and the events and filters the section shows.
#[derive(Clone)]
struct Input {
    setup: Setup,
    events: Vec<Event>,
    filters: Filters,
}

/// One Swiss best of 1 against `name` (member `member`), won or lost.
fn round(round_no: u32, name: Option<&str>, member: Option<&str>, result: GameResult) -> Round {
    Round {
        round_no,
        kind: Kind::Swiss,
        opponent: None,
        best_of: 1,
        notes: String::new(),
        games: vec![Game {
            game_no: 1,
            result: Some(result),
            went_first: None,
            chose_turn: None,
        }],
        source: Source::Manual,
        table_no: None,
        opponent_name: name.map(Into::into),
        opponent_member: member.map(Into::into),
        user_set: BTreeSet::new(),
    }
}

/// One locals on 2026-01-01 with these rounds.
fn event(rounds: Vec<Round>) -> Event {
    Event {
        id: 1,
        name: "Sunday locals".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-01-01".into(),
        leader: None,
        notes: String::new(),
        store: String::new(),
        rounds,
        placement: None,
        players: None,
        dropped: false,
        finished: false,
        set_code: None,
        source: Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: BTreeSet::new(),
    }
}

/// `count` people, one win each, named "Person 01" and so on, numbered by member number.
fn people(count: u32) -> Vec<Round> {
    (1..=count)
        .map(|n| {
            let name = format!("Person {n:02}");
            round(n, Some(&name), Some(&n.to_string()), GameResult::Win)
        })
        .collect()
}

fn app(input: Input) -> Element {
    let Input { setup, events, filters } = input;
    rsx! {
        Harness { setup,
            OpponentsSection { events, filters, on_open: Callback::new(|_: i64| {}) }
        }
    }
}

fn page(events: Vec<Event>, filters: Filters) -> String {
    render_with(
        app,
        Input {
            setup: Setup::new(),
            events,
            filters,
        },
    )
}

#[test]
fn without_names_the_section_says_how_to_add_them() {
    let html = page(
        vec![event(vec![round(1, None, None, GameResult::Win)])],
        Filters::default(),
    );
    assert!(html.contains("names yet"), "{html}");
    assert!(!html.contains("data-testid=\"opponent\""));
}

#[test]
fn names_that_the_filters_drop_say_no_opponent_matches() {
    let events = vec![event(vec![round(1, Some("Alex"), Some("1"), GameResult::Win)])];
    let filters = Filters {
        event_type: EventType::from_key("regional"),
        ..Filters::default()
    };
    let html = page(events, filters);
    assert!(html.contains("No opponents match these filters."), "{html}");
}

#[test]
fn a_row_shows_the_record_and_the_day_last_played() {
    let events = vec![event(vec![
        round(1, Some("Alex"), Some("1"), GameResult::Win),
        round(2, Some("Alex"), Some("1"), GameResult::Loss),
    ])];
    let html = page(events, Filters::default());
    assert!(
        html.contains("Alex") && html.contains(">1-1<") && html.contains(">50%<"),
        "{html}"
    );
    assert!(html.contains("Last played 2026-01-01"), "{html}");
    assert!(
        !html.contains("data-testid=\"opponent-round\""),
        "rounds stay hidden until the row opens"
    );
}

#[test]
fn the_first_ten_rows_show_then_show_all_counts_everyone() {
    let html = page(vec![event(people(11))], Filters::default());
    assert_eq!(html.matches("data-testid=\"opponent\"").count(), 10, "{html}");
    assert!(html.contains("Show all (11)"), "{html}");
}

#[test]
fn no_show_all_when_everyone_fits() {
    let html = page(vec![event(people(10))], Filters::default());
    assert_eq!(html.matches("data-testid=\"opponent\"").count(), 10);
    assert!(!html.contains("data-testid=\"opponents-show-all\""), "{html}");
}
