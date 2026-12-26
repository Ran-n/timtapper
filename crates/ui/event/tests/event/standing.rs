/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.055025
+ Revised: 	2026/12/26 02:25:15.315035
*/

//! The header's standing, set and dropped, and the set following the date (the Python app's (1.5.0)
//! `tests/ui/test_event_view.py`).

use timtapper_catalog::LeaderStore;
use timtapper_events::{EventChange, EventStore, EventType, Kind};
use timtapper_ui_shared::SettingsStore as _;
use timtapper_ui_shared::test_support::chosen_option;

use crate::harness::{after, page, stored, with_event};

#[test]
fn placement_and_players_are_typed_in_place() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            placement: Some(Some(3)),
            players: Some(Some(32)),
            ..EventChange::default()
        });
    });
    let event = stored(&setup, id);
    assert_eq!((event.placement, event.players), (Some(3), Some(32)));
    assert!(html.contains("value=\"3\"") && html.contains("value=\"32\""), "{html}");
    assert!(
        html.contains("inputmode=\"numeric\""),
        "the fields open the digit keyboard"
    );
}

#[test]
fn placement_past_the_field_is_refused_with_a_message() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            placement: Some(Some(9)),
            players: Some(Some(8)),
            ..EventChange::default()
        });
    });
    assert_eq!(stored(&setup, id).placement, None);
    assert!(html.contains("placement 9 is past the 8 players"), "{html}");
}

#[test]
fn a_number_too_big_to_store_is_refused_with_a_message() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            players: Some(Some(u32::MAX)),
            ..EventChange::default()
        });
    });
    assert_eq!(stored(&setup, id).players, None);
    assert!(html.contains("players must be a whole number"), "{html}");
}

#[test]
fn testing_sessions_have_a_set_but_no_standing_or_dropped() {
    let (setup, id) = with_event("Testing");
    let html = after(&setup, id, |h| {
        h.edits
            .event_type(&h.event, EventType::from_key("testing").expect("a type"));
    });
    assert!(
        !html.contains("data-testid=\"standing\"") && !html.contains("data-testid=\"dropped\""),
        "{html}"
    );
    assert!(html.contains("data-testid=\"set\""));
}

#[test]
fn the_events_set_and_dropped_are_set_in_place() {
    let (setup, id) = with_event("Sunday locals");
    after(&setup, id, |h| {
        h.edits.event(&EventChange {
            set_code: Some(Some("OP05".into())),
            dropped: Some(true),
            finished: None,
            ..EventChange::default()
        });
    });
    let event = stored(&setup, id);
    assert_eq!((event.set_code.as_deref(), event.dropped), (Some("OP05"), true));
}

fn dated_sets(setup: &timtapper_ui_shared::test_support::Setup) {
    let releases = [
        ("OP01".to_owned(), "2022-12-02".to_owned()),
        ("OP05".to_owned(), "2023-12-08".to_owned()),
    ];
    setup
        .store
        .clone()
        .set_releases(&releases.into_iter().collect())
        .expect("releases");
}

#[test]
fn a_new_event_moved_back_in_time_follows_with_its_set() {
    let (setup, id) = with_event("Sunday locals");
    dated_sets(&setup);
    // as "New event" makes it: in the set out on its day
    let mut store = setup.store.clone();
    store
        .update_event(
            id,
            &EventChange {
                set_code: Some(Some("OP05".into())),
                ..EventChange::default()
            },
        )
        .expect("saved");
    after(&setup, id, |h| {
        h.edits.date(&h.event, "2023-01-10");
    });
    assert_eq!(stored(&setup, id).set_code.as_deref(), Some("OP01"));
}

#[test]
fn a_set_picked_by_hand_stays_when_the_date_changes() {
    let (setup, id) = with_event("Sunday locals");
    dated_sets(&setup);
    after(&setup, id, |h| {
        h.edits.event(&EventChange {
            set_code: Some(Some("OP01".into())),
            ..EventChange::default()
        });
    });
    after(&setup, id, |h| {
        h.edits.date(&h.event, "2024-01-10");
    });
    assert_eq!(stored(&setup, id).set_code.as_deref(), Some("OP01"));
}

#[test]
fn a_set_not_noted_stays_not_noted_when_the_date_changes() {
    let (setup, id) = with_event("Sunday locals");
    dated_sets(&setup);
    let mut store = setup.store.clone();
    store
        .update_event(
            id,
            &EventChange {
                set_code: Some(None),
                date: Some("2026-10-05".into()),
                ..EventChange::default()
            },
        )
        .expect("saved");
    // OP05 is the set out on 2026-10-05 in this catalogue, so "not noted" is a choice, not the date's set
    after(&setup, id, |h| {
        h.edits.date(&h.event, "2024-01-10");
    });
    assert_eq!(stored(&setup, id).set_code, None);
}

#[test]
fn a_set_no_leader_comes_from_still_shows() {
    let (setup, id) = with_event("Sunday locals");
    let mut store = setup.store.clone();
    store
        .set_releases(&[("OP09".to_owned(), "2024-12-13".to_owned())].into_iter().collect())
        .expect("releases");
    store
        .update_event(
            id,
            &EventChange {
                set_code: Some(Some("OP09".into())),
                ..EventChange::default()
            },
        )
        .expect("saved");
    assert!(chosen_option(&page(&setup, id), "set-option-OP09"));
}

/// The status of the row of `top` in `html`.
fn status(html: &str, top: u32) -> &str {
    let row = &html[html.find(&format!("data-testid=\"top-{top}\"")).expect("a row")..];
    let text = &row[row.find("data-testid=\"top-status\">").expect("a status") + 25..];
    &text[..text.find('<').expect("closed")]
}

fn with_players(setup: &timtapper_ui_shared::test_support::Setup, id: i64, players: u32) -> String {
    after(setup, id, move |h| {
        h.edits.event(&EventChange {
            players: Some(Some(players)),
            ..EventChange::default()
        });
    })
}

#[test]
fn an_event_in_progress_shows_which_tops_are_still_open() {
    let (setup, id) = with_event("Sunday locals");
    let before = with_players(&setup, id, 32);
    assert!(
        before.contains("between #1 and #32 of 32"),
        "before any round: {before}"
    );
    let html = after(&setup, id, |h| h.edits.add_round(Kind::Bye, None));
    assert!(html.contains("between #1 and #31 of 32"), "a bye is a win: {html}");
    assert!(status(&html, 1).starts_with("about "), "an estimate: {html}");
    assert!(
        html.contains("data-testid=\"swiss-rounds-value\">5<"),
        "the rules' rounds: {html}"
    );
    let placed = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            placement: Some(Some(5)),
            ..EventChange::default()
        });
    });
    assert!(!placed.contains("data-testid=\"tops-section\""), "it is over: {placed}");
}

#[test]
fn the_rounds_set_for_an_event_change_its_answer() {
    let (setup, id) = with_event("Sunday locals");
    with_players(&setup, id, 32);
    setup
        .settings
        .set(timtapper_prefs::EVENT_SWISS_ROUNDS, &format!("{id}:32:1"))
        .expect("kept");
    let html = after(&setup, id, |h| h.edits.add_round(Kind::Bye, None));
    // one round in all, and it is won: the top half for sure
    assert!(html.contains("data-testid=\"swiss-rounds-value\">1<"), "{html}");
    assert_eq!(status(&html, 16), "Guaranteed", "{html}");
}

#[test]
fn the_section_stays_closed_once_closed() {
    let (setup, id) = with_event("Sunday locals");
    setup.settings.set(timtapper_prefs::TOPS_OPEN, "false").expect("kept");
    let html = with_players(&setup, id, 32);
    assert!(
        html.contains("data-testid=\"tops-toggle\"") && !html.contains("data-testid=\"tops\""),
        "{html}"
    );
}

#[test]
fn a_testing_session_has_no_tops() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            event_type: Some(EventType::from_key("testing").expect("known")),
            players: Some(Some(8)),
            ..EventChange::default()
        });
        h.edits.add_round(Kind::Bye, None);
    });
    assert_eq!(stored(&setup, id).event_type.key(), "testing");
    assert!(!html.contains("data-testid=\"tops"), "{html}");
}

#[test]
fn no_player_count_asks_for_it_only_on_the_day() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| h.edits.add_round(Kind::Bye, None));
    let today = stored(&setup, id).date == timtapper_clock::today_local();
    assert_eq!(html.contains("data-testid=\"tops-prompt\""), today, "{html}");
    assert!(!html.contains("data-testid=\"tops-section\""), "{html}");
}
