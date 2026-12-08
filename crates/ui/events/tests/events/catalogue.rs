/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 13:00:08.753561
+ Revised: 	2026/12/08 13:04:29.863271
*/

//! A screen of many tiles reads the leader catalogue once, not once per tile; a write reads it once more.

use dioxus::prelude::*;
use timtapper_catalog::{LeaderRecord, LeaderStore};
use timtapper_events::{EventChange, EventStore, EventType, NewEvent};
use timtapper_ui_events::EventsTab;
use timtapper_ui_shared::test_support::{Harness, Setup, render_with};

fn record(code: &str, name: &str) -> LeaderRecord {
    LeaderRecord {
        code: code.into(),
        name: name.into(),
        set_code: "OP01".into(),
        set_name: None,
        colors: vec!["Red".into()],
    }
}

/// A store with two leaders and five events, each with a leader.
fn five_events() -> Setup {
    let setup = Setup::new();
    let mut store = setup.store.clone();
    store
        .upsert_leaders(&[record("OP01-001", "Roronoa Zoro"), record("OP01-024", "Nami")])
        .expect("leaders");
    for n in 0..5 {
        store
            .create_event(&NewEvent {
                name: format!("Local #{n}"),
                event_type: EventType::from_key("locals").expect("a type"),
                date: "2026-12-05".into(),
                leader: Some(if n % 2 == 0 { "OP01-001" } else { "OP01-024" }.into()),
            })
            .expect("created");
    }
    setup
}

#[test]
fn the_events_tab_reads_the_catalogue_once_for_all_its_tiles() {
    let setup = five_events();
    let before = setup.store.leader_reads();
    let html = render_with(|setup: Setup| rsx! { Harness { setup, EventsTab {} } }, setup.clone());
    assert!(html.matches("event-tile").count() >= 5, "five tiles drawn: {html}");
    assert_eq!(setup.store.leader_reads() - before, 1, "one read for the whole screen");
}

/// The tab, then one write through the services, as an edit makes.
#[component]
fn Edited() -> Element {
    let services = timtapper_ui_shared::use_services();
    let mut done = use_signal(|| false);
    use_effect(move || {
        if !done() {
            done.set(true);
            let first = services.read(EventStore::events).expect("events")[0].id;
            services
                .write(|s| {
                    s.update_event(
                        first,
                        &EventChange {
                            notes: Some("renamed".into()),
                            ..EventChange::default()
                        },
                    )
                })
                .expect("saved");
        }
    });
    rsx! { EventsTab {} }
}

#[test]
fn a_write_reads_the_catalogue_once_more() {
    let setup = five_events();
    let before = setup.store.leader_reads();
    let _ = render_with(|setup: Setup| rsx! { Harness { setup, Edited {} } }, setup.clone());
    assert_eq!(
        setup.store.leader_reads() - before,
        2,
        "the first draw, then once after the write"
    );
}
