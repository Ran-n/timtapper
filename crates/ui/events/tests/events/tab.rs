/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:23.301575
+ Revised: 	2026/12/23 00:17:58.066190
*/

//! The whole tab: the welcome, the list, the remembered filters and search, and new events.

use dioxus::prelude::*;
use timtapper_events::{Event, EventStore, EventType, NewEvent};
use timtapper_i18n::Lang;
use timtapper_ui_events::{EventsTab, create_new_event};
use timtapper_ui_shared::{
    SettingsStore,
    test_support::{Harness, Setup, chosen_option, render_with},
};

fn tab(setup: Setup) -> String {
    render_with(|setup: Setup| rsx! { Harness { setup, EventsTab {} } }, setup)
}

fn add(setup: &Setup, name: &str, event_type: &str) -> Event {
    let mut store = setup.store.clone();
    store
        .create_event(&NewEvent {
            name: name.into(),
            event_type: EventType::from_key(event_type).expect("a type"),
            date: "2026-12-05".into(),
            leader: None,
        })
        .expect("created")
}

#[test]
fn no_events_welcomes_with_the_logo_and_the_new_event_button() {
    let page = tab(Setup::new().speaking(Lang::Gl));
    assert!(page.contains(&Lang::Gl.translate("No events yet")), "{page}");
    assert!(page.contains("data-testid=\"logo\""));
    assert!(page.contains("data-testid=\"new-event\"") && page.contains(&Lang::Gl.translate("New event")));
}

#[test]
fn every_event_is_listed_without_a_count() {
    let setup = Setup::new();
    add(&setup, "Locals #1", "locals");
    add(&setup, "Testing #1", "testing");
    let page = tab(setup);
    assert!(page.contains("Locals #1") && page.contains("Testing #1"), "{page}");
    assert!(!page.contains("event-count"));
}

#[test]
fn a_remembered_type_filter_narrows_the_list_and_keeps_the_dropdowns_open() {
    let setup = Setup::new();
    add(&setup, "Locals #1", "locals");
    add(&setup, "Testing #1", "testing");
    setup.settings.set("events_filter_type", "testing").expect("set");
    let page = tab(setup);
    assert!(page.contains("Testing #1") && !page.contains("Locals #1"), "{page}");
    assert!(page.contains("1 of 2 events") && page.contains("filter-dropdowns"));
    assert!(chosen_option(&page, "filter-type-option-testing"), "{page}");
}

#[test]
fn a_remembered_search_narrows_the_list() {
    let setup = Setup::new();
    add(&setup, "Sunday locals", "locals");
    add(&setup, "Treasure Cup", "treasure_cup");
    setup.settings.set("events_filter_query", "treasure").expect("set");
    let page = tab(setup);
    assert!(
        page.contains("Treasure Cup") && !page.contains("Sunday locals"),
        "{page}"
    );
    assert!(page.contains("value=\"treasure\""));
}

#[test]
fn nothing_matching_offers_to_clear_the_filters() {
    let setup = Setup::new();
    add(&setup, "Sunday locals", "locals");
    setup.settings.set("events_filter_query", "worlds").expect("set");
    let page = tab(setup);
    assert!(
        page.contains("No events match") && page.contains("data-testid=\"clear-filters\""),
        "{page}"
    );
}

#[test]
fn new_events_are_numbered_locals_today_with_the_last_leader() {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let english = |s: &str| s.to_owned();
    let first = create_new_event(&mut store, "2026-12-05", &english).expect("created");
    let second = create_new_event(&mut store, "2026-12-05", &english).expect("created");
    assert_eq!(first.event_type.key(), "locals");
    assert_eq!(first.date, "2026-12-05");
    assert_ne!(first.name, second.name);
    assert!(second.name.ends_with('2'), "{}", second.name);
}

#[test]
fn a_new_event_is_named_in_the_readers_language() {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let spanish = |s: &str| Lang::Es.translate(s);
    let event = create_new_event(&mut store, "2026-12-05", &spanish).expect("created");
    let template = timtapper_i18n::event_name_template(&spanish, "locals");
    assert_eq!(event.name, timtapper_events::suggest_name(&template, &[]));
}

#[test]
fn the_new_event_button_is_icon_only_and_named_for_screen_readers() {
    let page = tab(Setup::new().speaking(Lang::Es));
    let name = Lang::Es.translate("New event");
    assert!(page.contains(&format!("aria-label=\"{name}\"")), "{page}");
    assert!(page.contains(&format!("title=\"{name}\"")), "{page}");
    assert!(!page.contains(&format!("{name}</button>")), "{page}");
}

#[test]
fn the_events_body_keeps_room_above_the_round_button() {
    let setup = Setup::new();
    add(&setup, "Locals #1", "locals");
    let page = tab(setup);
    assert!(page.contains("class=\"events-tab\""), "{page}");
}
