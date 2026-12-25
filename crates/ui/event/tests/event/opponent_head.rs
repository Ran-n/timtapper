/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:40:00.000000
+ Revised: 	2026/12/25 18:00:00.171353
*/

//! The head of a round TCG+ gave a name or a table for (item 45): the name leads, the leader or its button and the
//! table sit under it, and the toggle's accessible name says the round, the name and the table. Names are fake.

use timtapper_catalog::LeaderStore;
use timtapper_events::{EventStore, EventType, Game, GameResult, ImportedEvent, ImportedRound, Kind, NewRound};
use timtapper_ui_shared::test_support::Setup;

use crate::harness::{leaders, page, with_event};

/// The text of the first element with test id `testid`, up to its first child element.
fn text_of(html: &str, testid: &str) -> Option<String> {
    let at = html.find(&format!("data-testid=\"{testid}\""))?;
    let rest = &html[at..];
    let open = rest.find('>')? + 1;
    let text = &rest[open..];
    let close = text.find('<')?;
    Some(text[..close].to_owned())
}

/// The position of the first element with test id `testid`, to compare the order of the head's parts.
fn at(html: &str, testid: &str) -> usize {
    html.find(&format!("data-testid=\"{testid}\""))
        .unwrap_or_else(|| panic!("no {testid} in {html}"))
}

/// A round TCG+ gave: won at table `table`, against `name` (none when TCG+ hid it), with the leader `leader` if picked.
pub(crate) fn gathered(round_no: u32, name: Option<&str>, table: Option<&str>, leader: Option<&str>) -> ImportedRound {
    ImportedRound {
        round_no,
        kind: Kind::Swiss,
        opponent: leader.map(str::to_owned),
        best_of: 1,
        games: vec![Game {
            game_no: 1,
            result: Some(GameResult::Win),
            went_first: None,
            chose_turn: None,
        }],
        table_no: table.map(str::to_owned),
        opponent_name: name.map(str::to_owned),
        opponent_member: None,
    }
}

/// An imported event (TCG+ id 9001) holding `rounds` only.
pub(crate) fn imported_with(setup: &Setup, rounds: Vec<ImportedRound>) -> i64 {
    let mut store = setup.store.clone();
    store.upsert_leaders(&leaders()).expect("leaders");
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
            rounds,
        })
        .expect("imported");
    event.id
}

#[test]
fn a_named_round_leads_with_the_name_and_the_table_is_a_detail_under_it() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    let html = page(&setup, id);
    assert_eq!(
        text_of(&html, "opponent-name").as_deref(),
        Some("Alex Tester"),
        "{html}"
    );
    assert!(
        text_of(&html, "opponent-table").is_some_and(|t| t.contains("Table 12")),
        "{html}"
    );
    assert!(at(&html, "opponent-name") < at(&html, "opponent-table"), "{html}");
}

#[test]
fn the_tag_sits_in_the_detail_under_the_name() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    let html = page(&setup, id);
    let name = between(&html, "opponent-name", "opponent-detail");
    assert!(
        !name.contains("data-testid=\"tcg-tag\""),
        "beside the name it takes the name's room: {html}"
    );
    let detail = between(&html, "opponent-detail", "die-cycle");
    assert!(detail.contains("data-testid=\"tcg-tag\""), "{html}");
}

#[test]
fn the_separate_gathered_line_is_gone() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    let html = page(&setup, id);
    assert!(!html.contains("row-gathered"), "{html}");
}

#[test]
fn the_toggle_reads_the_round_the_name_and_the_table() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    let html = page(&setup, id);
    assert!(html.contains("aria-label=\"Round 1, Alex Tester, table 12\""), "{html}");
}

#[test]
fn a_named_round_without_a_table_reads_the_name_only() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), None, None)]);
    let html = page(&setup, id);
    assert!(html.contains("aria-label=\"Round 1, Alex Tester\""), "{html}");
    assert_eq!(
        text_of(&html, "opponent-name").as_deref(),
        Some("Alex Tester"),
        "{html}"
    );
    assert!(!html.contains("data-testid=\"opponent-table\""), "{html}");
}

#[test]
fn a_table_without_a_name_leads_with_opponent_and_reads_the_table() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, None, Some("4"), None)]);
    let html = page(&setup, id);
    assert_eq!(text_of(&html, "opponent-name").as_deref(), Some("Opponent"), "{html}");
    assert!(html.contains("aria-label=\"Round 1, table 4\""), "{html}");
    assert!(
        text_of(&html, "opponent-table").is_some_and(|t| t.contains("Table 4")),
        "{html}"
    );
}

#[test]
fn a_named_round_without_a_leader_offers_the_picker_in_its_detail() {
    let setup = Setup::new();
    let id = imported_with(&setup, vec![gathered(1, Some("Alex Tester"), Some("12"), None)]);
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"leader-to-fill\""), "{html}");
    assert!(at(&html, "opponent-detail") < at(&html, "leader-to-fill"), "{html}");
    assert!(at(&html, "leader-to-fill") < at(&html, "opponent-table"), "{html}");
}

#[test]
fn a_named_round_with_a_picked_leader_shows_the_leader_under_the_name() {
    let setup = Setup::new();
    let id = imported_with(
        &setup,
        vec![gathered(1, Some("Alex Tester"), Some("12"), Some("OP01-001"))],
    );
    let html = page(&setup, id);
    assert_eq!(
        text_of(&html, "opponent-name").as_deref(),
        Some("Alex Tester"),
        "{html}"
    );
    assert!(!html.contains("data-testid=\"leader-to-fill\""), "{html}");
    assert!(
        between(&html, "opponent-detail", "opponent-table").contains("Roronoa Zoro"),
        "{html}"
    );
}

#[test]
fn a_long_name_is_kept_whole_in_the_title_for_the_css_to_cut() {
    let setup = Setup::new();
    let long = "Alexandria Maximiliana Montgomery-Featherstonehaugh the Third of Somewhere Far Away";
    let id = imported_with(&setup, vec![gathered(1, Some(long), Some("12"), None)]);
    let html = page(&setup, id);
    assert_eq!(text_of(&html, "opponent-name").as_deref(), Some(long), "{html}");
    assert!(html.contains("aria-label=\"Round 1, "), "{html}");
}

#[test]
fn a_hand_made_round_renders_as_before() {
    let (setup, id) = with_event("Sunday locals");
    let mut store = setup.store.clone();
    store
        .add_round(
            id,
            &NewRound {
                opponent: Some("OP01-024".into()),
                kind: Kind::Swiss,
                best_of: None,
            },
        )
        .expect("round");
    let html = page(&setup, id);
    assert!(!html.contains("data-testid=\"named-opponent\""), "{html}");
    assert!(html.contains("leader-row"), "{html}");
    assert!(!html.contains("aria-label=\"Round 1"), "{html}");
}

#[test]
fn a_bye_renders_as_before() {
    let (setup, id) = with_event("Sunday locals");
    let mut store = setup.store.clone();
    store
        .add_round(
            id,
            &NewRound {
                opponent: None,
                kind: Kind::Bye,
                best_of: None,
            },
        )
        .expect("round");
    let html = page(&setup, id);
    assert!(!html.contains("data-testid=\"named-opponent\""), "{html}");
    assert!(html.contains("Automatic win"), "{html}");
}

/// The markup from the first element with test id `from` up to the first with test id `to`.
fn between<'a>(html: &'a str, from: &str, to: &str) -> &'a str {
    let start = at(html, from);
    let end = at(html, to);
    &html[start..end]
}

#[test]
fn a_round_shows_your_record_against_that_person_once_you_have_met_before() {
    let setup = Setup::new();
    let id = imported_with(
        &setup,
        vec![
            gathered(1, Some("Alex Tester"), None, None),
            gathered(2, Some("alex tester"), None, None),
            gathered(3, Some("Sam Sample"), None, None),
        ],
    );
    let html = page(&setup, id);
    assert_eq!(
        text_of(&html, "opponent-record").as_deref(),
        Some("Against them: 2-0, 100%"),
        "{html}"
    );
    assert_eq!(
        html.matches("data-testid=\"opponent-record\"").count(),
        2,
        "not on Sam's round: {html}"
    );
}
