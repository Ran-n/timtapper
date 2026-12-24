/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 18:30:00.000000
+ Revised: 	2026/12/25 00:04:28.939954
*/

//! Where the data came from, on the event screen: the TCG+ tags, the "last updated" line, the leader prompt, the
//! round's table and opponent, and the Standings section with its window. Names are fake.

use timtapper_events::{
    EventChange, EventStore, EventType, Game, GameChange, GameResult, ImportedEvent, ImportedRound, Kind, StandingRow,
};
use timtapper_prefs::{STANDINGS_ALL, STANDINGS_OPEN};
use timtapper_ui_shared::SettingsStore;

use crate::harness::{after, page, with_event};

/// Round 1 as TCG+ gives it: won, at table 12 against a named opponent.
fn played_round() -> ImportedRound {
    ImportedRound {
        round_no: 1,
        kind: Kind::Swiss,
        opponent: None,
        best_of: 1,
        games: vec![Game {
            game_no: 1,
            result: Some(GameResult::Win),
            went_first: None,
            chose_turn: None,
        }],
        table_no: Some("12".into()),
        opponent_name: Some("Alex Tester".into()),
        opponent_member: Some("000111".into()),
    }
}

/// Round 2, not played yet: no table, no games.
fn unplayed_round() -> ImportedRound {
    ImportedRound {
        round_no: 2,
        kind: Kind::Swiss,
        opponent: None,
        best_of: 1,
        games: Vec::new(),
        table_no: None,
        opponent_name: None,
        opponent_member: None,
    }
}

/// An event gathered from TCG+ (id 9001), refreshed at a fixed time, with the two rounds above.
fn imported(setup: &timtapper_ui_shared::test_support::Setup) -> i64 {
    let mut store = setup.store.clone();
    let event = store
        .create_imported_event(&ImportedEvent {
            tcg_plus_event_id: 9001,
            refreshed_at: "2026-12-21 10:00:00".into(),
            name: "Store Tournament".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-21".into(),
            leader: None,
            notes: String::new(),
            store: String::new(),
            place: None,
            placement: None,
            players: Some(32),
            dropped: false,
            finished: false,
            set_code: None,
            rounds: vec![played_round(), unplayed_round()],
        })
        .expect("imported");
    event.id
}

/// `count` standings rows, the person's at `own` (1 = first), with 3 wins and 1 loss each.
fn table(count: u32, own: u32) -> Vec<StandingRow> {
    (1..=count)
        .map(|position| StandingRow {
            position,
            rank: position,
            player_name: format!("Player {position}"),
            member: None,
            wins: 3,
            losses: 1,
            draws: 0,
            points: 9,
            omw: Some(51.2),
            ogw: Some(48.0),
            oomw: Some(49.9),
            is_self: position == own,
        })
        .collect()
}

fn tags(html: &str) -> usize {
    html.matches("data-testid=\"tcg-tag\"").count()
}

#[test]
fn a_manual_event_has_no_tcg_tag_and_no_update_line() {
    let (setup, id) = with_event("Sunday locals");
    let html = page(&setup, id);
    assert_eq!(tags(&html), 0, "{html}");
    assert!(!html.contains("Last updated from TCG+"), "{html}");
    assert!(!html.contains("leader-to-fill"), "{html}");
}

#[test]
fn an_imported_event_tags_its_gathered_fields_and_says_when_it_was_updated() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    let html = page(&setup, id);
    assert!(tags(&html) >= 3, "name, type, date and the round are TCG+'s: {html}");
    assert!(html.contains("Last updated from TCG+"), "{html}");
    assert!(html.contains("data-testid=\"opponent-name\""), "{html}");
    assert!(html.contains("Table 12"), "{html}");
    assert!(html.contains("Alex Tester"), "{html}");
}

#[test]
fn a_field_the_person_changed_loses_its_tag_and_the_others_keep_theirs() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    let before = tags(&page(&setup, id));
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            name: Some("My own name".into()),
            ..EventChange::default()
        });
    });
    assert_eq!(tags(&html), before - 1, "only the name's tag goes: {html}");
    assert!(html.contains("My own name"), "{html}");
}

#[test]
fn a_round_without_an_opponent_leader_offers_the_leader_picker() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"leader-to-fill\""), "{html}");
    assert!(html.contains("Leader to fill"), "{html}");
}

#[test]
fn a_standings_section_is_shown_only_for_a_linked_event_with_a_table() {
    let (manual, manual_id) = with_event("Sunday locals");
    assert!(!page(&manual, manual_id).contains("data-testid=\"standings\""));
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    assert!(
        !page(&setup, id).contains("data-testid=\"standings\""),
        "no table stored yet"
    );
    setup
        .store
        .clone()
        .replace_standings(id, 1, &table(8, 3))
        .expect("stored");
    assert!(page(&setup, id).contains("data-testid=\"standings\""));
}

#[test]
fn an_open_standings_section_shows_the_own_row_highlighted_and_the_window_around_it() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    setup
        .store
        .clone()
        .replace_standings(id, 1, &table(40, 20))
        .expect("stored");
    setup.settings.set(STANDINGS_OPEN, "true").expect("kept");
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"standings-own\""), "{html}");
    assert!(html.contains("Player 20"), "{html}");
    assert!(html.contains("data-testid=\"standings-gap\""), "{html}");
    assert!(!html.contains("Player 30<"), "{html}");
    // a screen reader moves by column: every row holds cells, the header row their names
    assert_eq!(html.matches("role=\"columnheader\"").count(), 6, "{html}");
    let rows = html.matches("data-testid=\"standings-row\"").count() + 1;
    let gaps = html.matches("data-testid=\"standings-gap\"").count();
    assert_eq!(html.matches("role=\"cell\"").count(), rows * 6 + gaps, "{html}");
}

#[test]
fn a_1280_row_table_draws_a_window_of_rows_and_show_all_draws_them_all() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    setup
        .store
        .clone()
        .replace_standings(id, 1, &table(1280, 900))
        .expect("stored");
    setup.settings.set(STANDINGS_OPEN, "true").expect("kept");
    let windowed = page(&setup, id);
    let drawn = windowed.matches("data-testid=\"standings-row\"").count()
        + windowed.matches("data-testid=\"standings-own\"").count();
    assert!(drawn <= 40, "a window, not {drawn} rows");
    assert!(
        windowed.contains("1280 players"),
        "the show-all count is said: {windowed}"
    );
    setup.settings.set(STANDINGS_ALL, "true").expect("kept");
    let all = page(&setup, id);
    let every =
        all.matches("data-testid=\"standings-row\"").count() + all.matches("data-testid=\"standings-own\"").count();
    assert_eq!(every, 1280);
}

#[test]
fn the_standings_round_picker_appears_with_two_tables_and_the_later_one_is_picked() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    setup
        .store
        .clone()
        .replace_standings(id, 1, &table(8, 3))
        .expect("stored");
    setup
        .store
        .clone()
        .replace_standings(id, 2, &table(8, 3))
        .expect("stored");
    setup.settings.set(STANDINGS_OPEN, "true").expect("kept");
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"standings-round-1\""), "{html}");
    assert!(html.contains("data-round=\"2\""), "{html}");
}

/// Times the render of the 1280-row table (the window, then show all): printed, not asserted, since the bound is the
/// row count in `a_1280_row_table_draws_a_window_of_rows_and_show_all_draws_them_all`.
#[test]
#[ignore = "timing only: run with --ignored --nocapture"]
fn a_1280_row_table_renders_in_measured_time() {
    let setup = timtapper_ui_shared::test_support::Setup::new();
    let id = imported(&setup);
    setup
        .store
        .clone()
        .replace_standings(id, 1, &table(1280, 900))
        .expect("stored");
    setup.settings.set(STANDINGS_OPEN, "true").expect("kept");
    let start = std::time::Instant::now();
    let windowed = page(&setup, id);
    println!("1280 rows, window: {:?} ({} bytes)", start.elapsed(), windowed.len());
    setup.settings.set(STANDINGS_ALL, "true").expect("kept");
    let start = std::time::Instant::now();
    let all = page(&setup, id);
    println!("1280 rows, show all: {:?} ({} bytes)", start.elapsed(), all.len());
}

#[test]
fn a_tcg_result_keeps_its_tag_when_dice_are_entered() {
    let (setup, _) = with_event("Locals");
    let id = imported(&setup);
    let before = tags(&page(&setup, id));
    let html = after(&setup, id, move |h| {
        let dice = GameChange {
            went_first: Some(Some(true)),
            ..GameChange::default()
        };
        h.edits.game(1, 1, &dice);
    });
    assert_eq!(tags(&html), before, "entering dice leaves the result's tag: {html}");
}

#[test]
fn a_result_changed_by_hand_loses_only_its_own_tag() {
    let (setup, _) = with_event("Locals");
    let id = imported(&setup);
    let before = tags(&page(&setup, id));
    let html = after(&setup, id, move |h| {
        let by_hand = GameChange {
            result: Some(Some(GameResult::Loss)),
            ..GameChange::default()
        };
        h.edits.game(1, 1, &by_hand);
    });
    assert_eq!(tags(&html), before - 1, "only the changed result loses its tag: {html}");
}
