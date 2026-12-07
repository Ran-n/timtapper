/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:53:22.043957
+ Revised: 	2026/12/06 03:28:22.198718
*/

//! The Events tab (`ui/events_view.py`'s `build`): the list, or a welcome when there are no events yet, and the
//! "New event" button, which makes one and opens it.

use dioxus::prelude::*;
use timtapper_events::EventStore;
use timtapper_ui_shared::{
    EmptyState, IconView, Logo, event_path, icons, store_error_sentence, use_appearance, use_draft, use_notifier,
    use_services,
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
    let events = services.read(EventStore::events);
    let new_event = {
        let services = services.clone();
        move |_| {
            let today = timtapper_clock::today_local();
            match services.write(|store| appearance.with_tr(|t| create_new_event(store, &today, t))) {
                Ok(event) => {
                    tracing::info!(id = event.id, "new event from the events tab");
                    let id = event.id;
                    draft.made(event);
                    navigator().push(event_path(id));
                }
                Err(e) => {
                    tracing::error!(error = %e, "new event not created");
                    notifier.error(appearance.with_tr(|t| store_error_sentence(&e, t)));
                }
            }
        }
    };
    let body = match events {
        Err(e) => {
            tracing::error!(error = %e, "events unreadable");
            let sentence = appearance.with_tr(|t| store_error_sentence(&e, t));
            rsx! { p { class: "text", "{sentence}" } }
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
    };
    rsx! {
        document::Stylesheet { href: EVENTS_CSS }
        {body}
        button { class: "fab", "data-testid": "new-event", onclick: new_event,
            IconView { icon: icons::ADD }
            {tr("New event")}
        }
    }
}
