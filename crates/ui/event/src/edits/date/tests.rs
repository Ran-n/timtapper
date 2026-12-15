/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:35:58.746646
+ Revised: 	2026/12/15 21:09:47.200340
*/

//! The event date's saving, rendered into HTML by the harness: a blank date, and which set a date move keeps.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_events::{EventChange, EventStore, EventType, NewEvent};
use timtapper_ui_shared::{
    test_support::{Harness, Setup, render_with},
    use_appearance, use_confirmer, use_notifier, use_services,
};

use super::{follows_old_date, year_in_range};
use crate::edits::Edits;

/// The scene a date is typed into: the event and the day.
#[derive(Clone, PartialEq)]
struct Scene {
    setup: Setup,
    id: i64,
    day: &'static str,
}

/// The edit handle of the screen for event `id`.
fn edits_for(id: i64, refusals: Signal<u32>) -> Edits {
    Edits {
        id,
        services: use_services(),
        appearance: use_appearance(),
        notifier: use_notifier(),
        confirmer: use_confirmer(),
        refusals,
    }
}

/// Enters `day` as the date field does, once on the first render, and shows how many redraws that asked for.
#[component]
fn Enters(id: i64, day: &'static str) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = edits_for(id, refusals);
    use_hook(move || {
        let event = edits.services.store.event(id).expect("the event");
        edits.date(&event, day);
    });
    let redraws = refusals();
    rsx! { span { "data-testid": "redraws", "{redraws}" } }
}

fn entering(scene: Scene) -> Element {
    rsx! { Harness { setup: scene.setup, Enters { id: scene.id, day: scene.day } } }
}

/// An event of type locals dated `date` with its set as `set_code`, and its id.
fn event_setup(date: &str, set_code: Option<&str>) -> (Setup, i64) {
    let setup = Setup::new();
    // the catalogue first: an event's set must be one it holds
    two_sets(&setup);
    let mut store = setup.store.clone();
    let event = store
        .create_event(&NewEvent {
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: date.into(),
            leader: None,
        })
        .expect("created");
    if let Some(code) = set_code {
        let change = EventChange {
            set_code: Some(Some(code.to_owned())),
            ..EventChange::default()
        };
        store.update_event(event.id, &change).expect("stored");
    }
    (setup, event.id)
}

/// A catalogue of two sets: OP01 released 2022-12-02, OP05 released 2024-02-16.
fn two_sets(setup: &Setup) {
    let mut store = setup.store.clone();
    let leader = |code: &str, set: &str| LeaderRecord {
        code: code.into(),
        name: "Leader".into(),
        set_code: set.into(),
        set_name: None,
        colors: vec!["Red".into()],
    };
    store
        .upsert_leaders(&[leader("OP01-001", "OP01"), leader("OP05-001", "OP05")])
        .expect("leaders");
    let releases = BTreeMap::from([
        ("OP01".to_owned(), "2022-12-02".to_owned()),
        ("OP05".to_owned(), "2024-02-16".to_owned()),
    ]);
    store.set_releases(&releases).expect("releases");
}

/// Moves event `id` to `day` as the date field does, once on the first render.
#[component]
fn Moves(id: i64, day: &'static str) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = edits_for(id, refusals);
    use_hook(move || {
        let event = edits.services.store.event(id).expect("the event");
        edits.date(&event, day);
    });
    rsx! { span { "data-testid": "moved" } }
}

fn moving(scene: Scene) -> Element {
    rsx! { Harness { setup: scene.setup, Moves { id: scene.id, day: scene.day } } }
}

/// Moves event `id` (in `setup`) to `day`, and returns its set afterwards.
fn set_after_move(setup: &Setup, id: i64, day: &'static str) -> Option<String> {
    let _ = render_with(
        moving,
        Scene {
            setup: setup.clone(),
            id,
            day,
        },
    );
    setup.store.event(id).expect("the event").set_code
}

#[test]
fn a_blank_date_is_refused_without_redrawing_the_screen() {
    let (setup, id) = event_setup("2026-10-05", None);
    let html = render_with(
        entering,
        Scene {
            setup: setup.clone(),
            id,
            day: "",
        },
    );
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "the screen is not redrawn: {html}"
    );
    assert!(html.contains("The date is required"), "{html}");
    assert_eq!(setup.store.event(id).expect("the event").date, "2026-10-05");
}

#[test]
fn a_year_outside_the_years_offered_is_refused_and_the_stored_date_shown_again() {
    // Chromium reports a year typed in part ("0002") as the date while the field is still being typed
    let (setup, id) = event_setup("2026-10-05", None);
    let html = render_with(
        entering,
        Scene {
            setup: setup.clone(),
            id,
            day: "0002-10-05",
        },
    );
    assert!(html.contains("The year must be from 2000 to 2100"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "the screen is not redrawn: {html}"
    );
    assert_eq!(setup.store.event(id).expect("the event").date, "2026-10-05");
}

#[test]
fn the_years_offered_are_checked_at_both_ends_and_a_year_that_is_not_a_number_is_refused() {
    assert!(year_in_range("2000-01-01"));
    assert!(year_in_range("2100-12-31"));
    assert!(!year_in_range("1999-12-31"));
    assert!(!year_in_range("2101-01-01"));
    assert!(!year_in_range("20x6-01-01"));
    assert!(!year_in_range(""));
}

#[test]
fn a_set_the_old_date_gave_moves_with_the_date() {
    let (setup, id) = event_setup("2023-06-01", Some("OP01"));
    assert_eq!(set_after_move(&setup, id, "2026-10-05").as_deref(), Some("OP05"));
}

#[test]
fn an_event_dated_before_every_set_keeps_not_noted_when_it_moves() {
    let (setup, id) = event_setup("2022-01-01", None);
    assert_eq!(
        set_after_move(&setup, id, "2026-10-05"),
        None,
        "the old date gave no set, so \"Not noted\" stays"
    );
}

#[test]
fn a_set_picked_by_hand_stays_when_the_date_moves() {
    let (setup, id) = event_setup("2023-06-01", Some("OP05"));
    assert_eq!(set_after_move(&setup, id, "2026-10-05").as_deref(), Some("OP05"));
}

/// Refuses a move of event `id` with `sentence`, as the unreadable-sets branch does, once on the first render.
#[component]
fn Refuses(id: i64, sentence: &'static str) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = edits_for(id, refusals);
    use_hook(move || {
        let event = edits.services.store.event(id).expect("the event");
        edits.refuse_date(&event, sentence.to_owned());
    });
    let redraws = refusals();
    rsx! { span { "data-testid": "redraws", "{redraws}" } }
}

/// A refused move (an unreadable set, a blank date) tells why and shows the stored date in its field in place: the
/// screen is not redrawn. The unreadable-sets branch can't be reached from a UI test (the storage has no read
/// failure to inject), so it shares this helper, which is tested here.
#[test]
fn a_refused_move_tells_why_and_keeps_the_screen_in_place() {
    let (setup, id) = event_setup("2026-10-05", None);
    let html = render_with(
        |scene: Scene| {
            rsx! { Harness { setup: scene.setup, Refuses { id: scene.id, sentence: "The sets could not be read" } } }
        },
        Scene { setup, id, day: "" },
    );
    assert!(html.contains("The sets could not be read"), "{html}");
    assert!(
        html.contains("data-testid=\"redraws\">0<"),
        "the screen is not redrawn: {html}"
    );
}

#[test]
fn the_set_follows_only_when_the_old_date_gave_one_the_event_is_in() {
    assert!(follows_old_date(Some("OP01"), Some("OP01")));
    assert!(!follows_old_date(None, None), "no set and no old set: Not noted stays");
    assert!(!follows_old_date(None, Some("OP01")), "a set the event lacks stays out");
    assert!(
        !follows_old_date(Some("OP05"), Some("OP01")),
        "a set picked by hand stays"
    );
}

/// Leaves the date field typed as `day`, as the person does when they leave it; shows whether the day was kept.
#[component]
fn Leaves(id: i64, day: &'static str) -> Element {
    let refusals = use_signal(|| 0_u32);
    let edits = edits_for(id, refusals);
    let kept = use_hook(move || edits.date_typed(day));
    rsx! { span { "data-testid": "kept", "{kept}" } }
}

fn leaving(scene: Scene) -> Element {
    rsx! { Harness { setup: scene.setup, Leaves { id: scene.id, day: scene.day } } }
}

#[test]
fn a_valid_date_typed_and_left_is_kept_and_saved() {
    let (setup, id) = event_setup("2026-10-05", None);
    let html = render_with(
        leaving,
        Scene {
            setup: setup.clone(),
            id,
            day: "2027-01-05",
        },
    );
    assert!(html.contains("data-testid=\"kept\">true<"), "{html}");
    assert_eq!(setup.store.event(id).expect("the event").date, "2027-01-05");
}

#[test]
fn a_year_typed_part_way_is_refused_when_it_is_left_and_the_stored_date_stays() {
    let (setup, id) = event_setup("2026-10-05", None);
    let html = render_with(
        leaving,
        Scene {
            setup: setup.clone(),
            id,
            day: "0002-10-05",
        },
    );
    assert!(html.contains("data-testid=\"kept\">false<"), "{html}");
    assert_eq!(setup.store.event(id).expect("the event").date, "2026-10-05");
}
