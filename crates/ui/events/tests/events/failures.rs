/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:37:39.613793
+ Revised: 	2026/12/08 12:37:39.613793
*/

//! A new event the database refuses: the person reads why in their language, and the list stays as stored.

use dioxus::prelude::*;
use timtapper_events::{EventStore, StoreError};
use timtapper_i18n::{Lang, fill};
use timtapper_storage::Write;
use timtapper_ui_events::{EventsTab, make_new_event};
use timtapper_ui_shared::{
    test_support::{Harness, Setup, render_with},
    use_appearance, use_draft, use_notifier, use_services,
};

/// The tab once "New event" was pressed.
#[component]
fn Pressed() -> Element {
    let (services, appearance, notifier, draft) = (use_services(), use_appearance(), use_notifier(), use_draft());
    use_hook(move || {
        assert_eq!(
            make_new_event(&services, appearance, notifier, draft),
            None,
            "nothing to open"
        );
    });
    rsx! { EventsTab {} }
}

fn pressed(setup: Setup) -> String {
    render_with(|setup: Setup| rsx! { Harness { setup, Pressed {} } }, setup)
}

#[test]
fn a_failed_new_event_is_told_and_nothing_is_made() {
    for lang in [Lang::En, Lang::Es] {
        let setup = Setup::new().speaking(lang);
        setup
            .store
            .fail_next(Write::CreateEvent, StoreError::Database("disk full".into()));
        let html = pressed(setup.clone());
        let told = fill(
            &lang.translate("Could not save the change ({error})"),
            &[("error", "disk full")],
        );
        assert!(html.contains(&told), "{lang:?}: {html}");
        assert!(
            html.contains(&lang.translate("No events yet")),
            "the list as stored: empty"
        );
        assert!(setup.store.events().expect("readable").is_empty());
    }
}
