/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 12:37:39.613793
+ Revised: 	2026/12/15 11:21:01.074424
*/

//! A new event the database refuses: the person reads why in their language, and the list stays as stored.

use dioxus::prelude::*;
use timtapper_catalog::{LeaderRecord, LeaderStore};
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

#[test]
fn a_new_event_whose_set_fails_to_save_is_removed_again() {
    let setup = Setup::new().speaking(Lang::En);
    // a leader gives today's set (no release dates: the first set of the catalogue)
    let zoro = LeaderRecord {
        code: "OP01-001".into(),
        name: "Roronoa Zoro".into(),
        set_code: "OP01".into(),
        set_name: None,
        colors: vec!["Red".into()],
    };
    setup.store.clone().upsert_leaders(&[zoro]).expect("a leader");
    setup
        .store
        .fail_next(Write::UpdateEvent, StoreError::Database("disk full".into()));
    let html = pressed(setup.clone());
    assert!(html.contains("Could not save the change (disk full)"), "{html}");
    assert!(
        setup.store.events().expect("readable").is_empty(),
        "no half-made event is kept"
    );
}
