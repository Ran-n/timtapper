/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.055025
+ Revised: 	2026/12/21 15:20:57.359329
*/

//! The header's standing, set and dropped, and the set following the date (the Python app's (1.5.0)
//! `tests/ui/test_event_view.py`).

use timtapper_catalog::LeaderStore;
use timtapper_events::{EventChange, EventStore, EventType, Kind};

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
    assert!(page(&setup, id).contains("value=\"OP09\" selected"));
}

#[test]
fn the_record_so_far_shows_the_top_it_is_on_track_for() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            players: Some(Some(32)),
            ..EventChange::default()
        });
        h.edits.add_round(Kind::Bye, None);
    });
    assert!(
        html.contains("data-testid=\"projection\"") && html.contains("On track for Top 16 · about #1–#31 of 32"),
        "a bye is a win: a 1-0 of 32 can finish from #1 to #31: {html}"
    );
    let placed = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            placement: Some(Some(5)),
            ..EventChange::default()
        });
    });
    assert!(
        !placed.contains("data-testid=\"projection\""),
        "the placement replaces it: {placed}"
    );
}

#[test]
fn a_testing_session_has_no_projection() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| {
        h.edits.event(&EventChange {
            event_type: Some(EventType::from_key("testing").expect("known")),
            players: Some(Some(8)),
            ..EventChange::default()
        });
        h.edits.add_round(Kind::Bye, None);
    });
    let event = stored(&setup, id);
    assert_eq!(
        (event.event_type.key(), event.players, event.rounds.len()),
        ("testing", Some(8), 1)
    );
    assert!(
        event.projection().is_some(),
        "the model would project it; the screen doesn't"
    );
    assert!(!html.contains("data-testid=\"projection\""), "{html}");
}

#[test]
fn no_player_count_no_projection() {
    let (setup, id) = with_event("Sunday locals");
    let html = after(&setup, id, |h| h.edits.add_round(Kind::Bye, None));
    assert!(!html.contains("data-testid=\"projection\""), "{html}");
}
