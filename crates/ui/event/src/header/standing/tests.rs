/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.395089
+ Revised: 	2026/12/16 00:34:30.993043
*/

//! The placement and players fields' tests: the saves, the refusals and the redraws they ask for.

use dioxus::prelude::*;
use timtapper_events::{EventStore, EventType, NewEvent};
use timtapper_ui_shared::{
    test_support::{Harness, Setup, render_with},
    use_appearance, use_confirmer, use_notifier, use_services,
};

use super::{Count, save_count};
use crate::edits::Edits;

/// What a test types into the placement field of event `id`, in a setup holding it.
#[derive(Clone, PartialEq)]
struct Typing {
    setup: Setup,
    id: i64,
    text: &'static str,
}

/// Types `text` into the placement field as the screen's field does, once on the first render.
#[component]
fn Types(id: i64, text: &'static str) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = Edits {
        id,
        services: use_services(),
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    };
    use_hook(move || {
        save_count(&edits, text, Count::Placement);
    });
    // how many redraws the save asked for: a refused count is put back in its field, not redrawn
    let redraws = refusals();
    rsx! { span { "data-testid": "redraws", "{redraws}" } }
}

/// The screen after `typing` was entered, as HTML (with the notices the entry raised).
fn typed(typing: Typing) -> String {
    render_with(
        |t: Typing| rsx! { Harness { setup: t.setup.clone(), Types { id: t.id, text: t.text } } },
        typing,
    )
}

/// An event with `placement` stored (or none), and its id.
fn event_with(placement: Option<u32>) -> (Setup, i64) {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let event = store
        .create_event(&NewEvent {
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: None,
        })
        .expect("created");
    if placement.is_some() {
        let change = Count::Placement.change(placement);
        store.update_event(event.id, &change).expect("stored");
    }
    (setup, event.id)
}

#[test]
fn a_typed_whole_number_is_saved() {
    let (setup, id) = event_with(None);
    let _ = typed(Typing {
        setup: setup.clone(),
        id,
        text: "3",
    });
    assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
}

#[test]
fn a_cleared_count_is_saved_as_unknown() {
    let (setup, id) = event_with(Some(3));
    let _ = typed(Typing {
        setup: setup.clone(),
        id,
        text: "",
    });
    assert_eq!(setup.store.event(id).expect("the event").placement, None);
}

#[test]
fn an_invalid_entry_is_not_saved_and_is_said_so() {
    let (setup, id) = event_with(Some(3));
    let html = typed(Typing {
        setup: setup.clone(),
        id,
        text: "3e",
    });
    assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
    assert!(
        html.contains("Not saved: type a whole number from 1 up, or leave the field empty"),
        "{html}"
    );
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "the field is put back in place, the screen is not redrawn: {html}"
    );
}

#[test]
fn a_number_too_big_for_a_count_is_refused_in_place_without_a_redraw() {
    let (setup, id) = event_with(Some(3));
    let html = typed(Typing {
        setup: setup.clone(),
        id,
        text: "99999999999999",
    });
    assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "no redraw, so the focus stays: {html}"
    );
    assert!(
        !html.contains("99999999999999"),
        "the refused value is not shown: {html}"
    );
}

#[test]
fn a_store_refused_count_is_told_and_restored_in_place_without_a_redraw() {
    let (setup, id) = event_with(Some(3));
    let zero = typed(Typing {
        setup: setup.clone(),
        id,
        text: "0",
    });
    assert!(zero.contains("placement must be a whole number from 1 to"), "{zero}");
    assert!(
        zero.contains("data-testid=\"redraws\">0<"),
        "no redraw, so the focus stays: {zero}"
    );
    assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
}

#[test]
fn a_placement_past_the_players_is_refused_in_place_without_a_redraw() {
    let (setup, id) = event_with(Some(3));
    let mut store = setup.store.clone();
    store
        .update_event(id, &Count::Players.change(Some(5)))
        .expect("players stored");
    let html = typed(Typing {
        setup: setup.clone(),
        id,
        text: "9",
    });
    assert!(html.contains("placement 9 is past the 5 players"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "no redraw, so the focus stays: {html}"
    );
    assert_eq!(setup.store.event(id).expect("the event").placement, Some(3));
}
