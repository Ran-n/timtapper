/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:47.092932
+ Revised: 	2026/12/15 11:21:00.008641
*/

//! Routing (`ui/app.py`): each route opens its screen in the shell, `/` reopens the last tab, an unknown path or a
//! missing event falls back to the list, and showing a tab remembers it.

use std::rc::Rc;

use dioxus::{history::MemoryHistory, prelude::*};
use timtapper_events::{EventStore, EventType, NewEvent};
use timtapper_ui_shared::{
    SettingsStore,
    test_support::{Harness, Setup, render_with},
};
use timtapper_ui_workspace::{Route, Trail};

#[derive(Clone, PartialEq)]
struct At {
    setup: Setup,
    path: String,
}

#[component]
fn RoutedAt(path: String) -> Element {
    use_context_provider(|| Signal::new(Trail::default()));
    use_hook(|| dioxus::history::provide_history_context(Rc::new(MemoryHistory::with_initial_path(path))));
    rsx! { Router::<Route> {} }
}

fn page(setup: Setup, path: &str) -> String {
    render_with(
        |at: At| rsx! { Harness { setup: at.setup, RoutedAt { path: at.path } } },
        At {
            setup,
            path: path.into(),
        },
    )
}

#[test]
fn each_tab_opens_with_its_title_and_the_bar_marking_it() {
    for (path, title, tab) in [
        ("/events", "Events", "events"),
        ("/stats", "Stats", "stats"),
        ("/settings", "Settings", "settings"),
    ] {
        let html = page(Setup::new(), path);
        assert!(html.contains(&format!("<h1>{title}</h1>")), "{path}: {html}");
        assert!(
            html.contains(&format!("aria-current=\"page\" data-testid=\"nav-{tab}\"")),
            "{path}: {html}"
        );
    }
}

#[test]
fn only_the_events_tab_carries_the_logo() {
    assert!(page(Setup::new(), "/events").contains("data-testid=\"logo\""));
    assert!(!page(Setup::new(), "/stats").contains("data-testid=\"logo\""));
}

#[test]
fn showing_a_tab_remembers_it_and_the_start_reopens_it() {
    let setup = Setup::new();
    let _ = page(setup.clone(), "/settings");
    assert_eq!(setup.settings.get(timtapper_prefs::TAB).as_deref(), Some("settings"));
    let html = page(setup, "/");
    assert!(html.contains("<h1>Settings</h1>"), "{html}");
}

#[test]
fn a_first_start_opens_the_events() {
    assert!(page(Setup::new(), "/").contains("<h1>Events</h1>"));
}

#[test]
fn an_unknown_path_shows_the_events() {
    assert!(page(Setup::new(), "/nowhere/at/all").contains("<h1>Events</h1>"));
}

#[test]
fn an_event_opens_above_the_list_with_a_way_back_and_no_tab_bar() {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    let event = store
        .create_event(&NewEvent {
            name: "Sunday locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-12-05".into(),
            leader: None,
        })
        .expect("created");
    let html = page(setup, &format!("/event/{}", event.id));
    assert!(
        html.contains("<h1>Event</h1>") && html.contains("data-testid=\"back\""),
        "{html}"
    );
    assert!(!html.contains("data-testid=\"nav\""));
}

#[test]
fn a_missing_event_says_so_and_shows_the_list() {
    let html = page(Setup::new(), "/event/999");
    assert!(html.contains("That event no longer exists"), "{html}");
    assert!(html.contains("<h1>Events</h1>"), "{html}");
}

#[test]
fn screens_open_events_by_the_routes_own_path() {
    assert_eq!(Route::Event { id: 42 }.to_string(), timtapper_ui_shared::event_path(42));
    assert_eq!(Route::Credits {}.to_string(), timtapper_ui_settings::CREDITS_PATH);
}

#[test]
fn the_credits_page_stands_above_the_tabs_with_a_way_back() {
    let html = page(Setup::new(), "/credits");
    assert!(html.contains("<h1>Credits</h1>"), "{html}");
    assert!(html.contains("data-testid=\"back\""), "{html}");
    assert!(html.contains("Poppins font"), "{html}");
    assert!(
        !html.contains("data-testid=\"nav-settings\""),
        "no tab bar above the tabs: {html}"
    );
}

#[derive(Clone, PartialEq)]
struct DraftAt {
    setup: Setup,
    draft: timtapper_events::Event,
}

#[component]
fn WithDraft(draft: timtapper_events::Event) -> Element {
    let made = timtapper_ui_shared::use_draft();
    use_hook(move || made.made(draft));
    rsx! { RoutedAt { path: "/events" } }
}

#[test]
fn an_untouched_new_event_is_dropped_on_leaving_it_and_a_changed_one_kept() {
    for (rename, kept) in [(false, false), (true, true)] {
        let setup = Setup::new();
        let mut store = setup.store.clone();
        let draft =
            timtapper_ui_events::create_new_event(&mut store, "2026-12-05", &|s: &str| s.to_owned()).expect("made");
        if rename {
            let change = timtapper_events::EventChange {
                name: Some("Renamed".into()),
                ..Default::default()
            };
            store.update_event(draft.id, &change).expect("renamed");
        }
        let id = draft.id;
        let _ = render_with(
            |d: DraftAt| rsx! { Harness { setup: d.setup, WithDraft { draft: d.draft } } },
            DraftAt {
                setup: setup.clone(),
                draft,
            },
        );
        assert_eq!(setup.store.event(id).is_ok(), kept, "renamed: {rename}");
    }
}

#[test]
fn a_missing_event_shows_the_events_with_its_notice() {
    let html = page(Setup::new(), "/event/999");
    assert!(html.contains("<h1>Events</h1>"), "{html}");
    assert!(html.contains("That event no longer exists"), "{html}");
}
