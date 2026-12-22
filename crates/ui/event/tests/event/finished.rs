/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:40.491400
+ Revised: 	2026/12/22 16:42:40.491400
*/

//! Finishing an event: Finish hides Add round and Add bye, shows the finished line and Reopen; Reopen brings them back;
//! the rounds of a finished event stay editable.

use timtapper_events::{EventStore, Kind, NewRound};
use timtapper_ui_shared::test_support::Setup;

use crate::harness::{after, page, stored, with_event};

fn add_swiss(setup: &Setup, id: i64) {
    let new = NewRound {
        opponent: Some("OP01-060".into()),
        kind: Kind::Swiss,
        best_of: None,
    };
    setup.store.clone().add_round(id, &new).expect("added");
}

#[test]
fn an_event_in_progress_offers_add_round_and_finish() {
    let (setup, id) = with_event("Locals");
    let html = page(&setup, id);
    assert!(html.contains("data-testid=\"add-round\""), "{html}");
    assert!(html.contains("data-testid=\"finish-event\""), "{html}");
    assert!(!html.contains("data-testid=\"event-finished-line\""));
    assert!(!html.contains("data-testid=\"event-finished-tag\""));
}

#[test]
fn finish_hides_the_add_buttons_and_shows_the_line_and_reopen() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup, id, move |h| {
        assert!(h.edits.finish());
    });
    assert!(!html.contains("data-testid=\"add-round\""), "{html}");
    assert!(!html.contains("data-testid=\"add-bye\""), "{html}");
    assert!(html.contains("data-testid=\"event-finished-line\""), "{html}");
    assert!(html.contains("data-testid=\"reopen-event\""), "{html}");
    assert!(html.contains("data-testid=\"event-finished-tag\""), "{html}");
    assert!(stored(&setup, id).finished, "the store holds the finish");
}

#[test]
fn reopen_brings_the_add_buttons_back() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup, id, move |h| {
        assert!(h.edits.finish());
        h.edits.reopen();
    });
    assert!(html.contains("data-testid=\"add-round\""), "{html}");
    assert!(html.contains("data-testid=\"finish-event\""), "{html}");
    assert!(!html.contains("data-testid=\"event-finished-line\""));
    assert!(!stored(&setup, id).finished);
}

#[test]
fn the_rounds_of_a_finished_event_stay_editable() {
    let (setup, id) = with_event("Locals");
    add_swiss(&setup, id);
    let html = after(&setup, id, move |h| {
        assert!(h.edits.finish());
    });
    assert!(html.contains("data-testid=\"die-cycle\""), "{html}");
    assert!(html.contains("data-testid=\"result-cycle\""), "{html}");
}
