/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.043957
+ Revised: 	2026/12/22 18:58:32.733502
*/

//! The Events tab (the Python app's (1.5.0) `ui/events_view.py`'s `build`): the list, or a welcome when there are no
//! events yet, and the "New event" button, which makes one and opens it.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_events::{Event, EventStore, StoreError};
use timtapper_ui_shared::{
    Appearance, Draft, EmptyState, FailureOnce, IconView, Logo, Notifier, ReadError, Services, event_path, icons,
    read_error_sentence, store_error_sentence, use_appearance, use_draft, use_notifier, use_services,
};

use crate::{list::EventList, new_event::create_new_event};

/// The Events tab's stylesheet; the shell loads it up front, so the tab never shows unstyled.
pub const EVENTS_CSS: Asset = asset!("/assets/events.css");

/// The Events tab's body.
#[component]
pub fn EventsTab() -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let notifier = use_notifier();
    let draft = use_draft();
    let tr = |s: &str| appearance.tr(s);
    let failures: Rc<FailureOnce> = use_hook(Rc::default);
    let events = services.read(EventStore::events);
    if let Some(error) = failures.record(&events) {
        tracing::error!(error = %error, "events unreadable");
    }
    let new_event = {
        let services = services.clone();
        move |_| {
            if let Some(id) = make_new_event(&services, appearance, notifier, draft) {
                navigator().push(event_path(id));
            }
        }
    };
    rsx! {
        document::Stylesheet { href: EVENTS_CSS }
        div { class: "events-tab", {tab_body(events, appearance)} }
        button { class: "fab", "data-testid": "new-event", onclick: new_event,
            "aria-label": tr("New event"), title: tr("New event"),
            IconView { icon: icons::ADD }
        }
    }
}

/// The tab's body: the events, the welcome when there are none, or the sentence for a read that failed.
fn tab_body(events: Result<Vec<Event>, StoreError>, appearance: Appearance) -> Element {
    let tr = |s: &str| appearance.tr(s);
    match events {
        Err(e) => {
            let sentence = appearance.with_tr(|t| read_error_sentence(&e, t));
            rsx! { ReadError { sentence } }
        }
        Ok(events) if events.is_empty() => rsx! {
            EmptyState {
                icon: None,
                title: tr("No events yet"),
                body: tr("Log a testing session, a locals or a major — then add each round as you play it."),
                Logo { size: 120.0 }
            }
        },
        Ok(events) => rsx! { EventList { events } },
    }
}

/// "New event": makes today's new event and keeps it as the draft; its id, to open. A failure is told to the person
/// in their language, and nothing is made.
pub fn make_new_event(services: &Services, appearance: Appearance, notifier: Notifier, draft: Draft) -> Option<i64> {
    let today = timtapper_clock::today_local();
    match services.write(|store| appearance.with_tr(|t| create_new_event(store, &today, t))) {
        Ok(event) => {
            tracing::info!(id = event.id, "new event from the events tab");
            let id = event.id;
            draft.made(event);
            Some(id)
        }
        Err(e) => {
            tracing::error!(error = %e, "new event not created");
            notifier.error(appearance.with_tr(|t| store_error_sentence(&e, t)));
            None
        }
    }
}
