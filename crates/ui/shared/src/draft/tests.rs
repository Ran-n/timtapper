/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:56:41.666706
+ Revised: 	2026/12/15 21:09:46.729975
*/

//! Leaving a new event untouched: it is deleted, and a delete that fails is told to the person.

use dioxus::prelude::*;
use timtapper_events::{Event, EventStore, EventType, NewEvent, StoreError};
use timtapper_storage::Write;

use super::Draft;
use crate::test_support::{Harness, Setup, render_with};
use crate::{use_appearance, use_notifier, use_services};

/// The screen's setup and the new event it made.
#[derive(Clone, PartialEq)]
struct Scene {
    setup: Setup,
    event: Event,
}

/// Makes a new event in the test's store, as "New event" does.
fn made_event(setup: &Setup) -> Event {
    let mut store = setup.store.clone();
    store
        .create_event(&NewEvent {
            name: "Locals".into(),
            event_type: EventType::from_key("locals").expect("a type"),
            date: "2026-10-05".into(),
            leader: None,
        })
        .expect("created")
}

/// Leaves the new event's screen untouched, as the shell does.
#[component]
fn Leaves(event: Event) -> Element {
    let services = use_services();
    let notifier = use_notifier();
    let appearance = use_appearance();
    use_hook(move || {
        let draft = Draft::new();
        draft.made(event.clone());
        draft.drop_if_untouched(&services, notifier, &appearance);
    });
    rsx! {}
}

fn leaving(scene: Scene) -> Element {
    rsx! { Harness { setup: scene.setup, Leaves { event: scene.event } } }
}

#[test]
fn an_untouched_new_event_is_deleted_without_a_notice() {
    let setup = Setup::new();
    let event = made_event(&setup);
    let html = render_with(
        leaving,
        Scene {
            setup: setup.clone(),
            event: event.clone(),
        },
    );
    assert!(setup.store.event(event.id).is_err(), "the untouched event is deleted");
    assert!(!html.contains("could not be deleted"), "{html}");
}

#[test]
fn an_untouched_new_event_that_cannot_be_deleted_is_told_and_kept() {
    let setup = Setup::new();
    let event = made_event(&setup);
    setup
        .store
        .fail_next(Write::DeleteEvent, StoreError::Database("disk gone".into()));
    let html = render_with(
        leaving,
        Scene {
            setup: setup.clone(),
            event: event.clone(),
        },
    );
    assert!(
        html.contains("The new event you left untouched could not be deleted, so it stays in your events."),
        "{html}"
    );
    assert_eq!(setup.store.event(event.id).expect("kept").name, "Locals");
}
