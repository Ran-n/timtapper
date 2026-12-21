/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.331749
+ Revised: 	2026/12/21 17:09:41.956191
*/

//! The live refresh of a running event (the event screen is open, and the event starts today): it refreshes the
//! event every few minutes and posts what is new (a round paired, the event ended). It stops at the end of the event,
//! when the sign-in is gone, or when the screen is left.

use std::{rc::Rc, time::Duration};

use dioxus::prelude::*;
use timtapper_clock::today_local;
use timtapper_events::EventStore;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, Services, use_appearance, use_notifier, use_services};

use crate::labels::live_text;
use crate::port::{LiveUpdate, TcgPlusPort, port};

/// The pause between two live checks.
pub const LIVE_EVERY: Duration = Duration::from_mins(3);

/// Watches the event `id` while it is open and running today; renders nothing.
#[component]
pub fn LiveWatch(id: i64) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let services = use_services();
    let notifier = use_notifier();
    let appearance = use_appearance();
    use_future(move || {
        let (port, services) = (Rc::clone(&port), services.clone());
        async move {
            watch(
                port.as_ref(),
                &services,
                Watching {
                    id,
                    notifier,
                    appearance,
                },
            )
            .await;
        }
    });
    rsx! {}
}

/// What the watch works on: the event, and where its notices go.
#[derive(Clone, Copy)]
struct Watching {
    id: i64,
    notifier: Notifier,
    appearance: Appearance,
}

/// Checks, posts and waits, until the event is over, the sign-in is gone, or the event isn't running today.
async fn watch(port: &dyn TcgPlusPort, services: &Services, watching: Watching) {
    while running_today(services, watching.id) {
        match port.live_check(watching.id).await {
            Ok(updates) => {
                services.refresh();
                let ended = updates.iter().any(|u| matches!(u, LiveUpdate::Ended { .. }));
                post(&updates, watching);
                if ended {
                    return;
                }
            }
            Err(ImportReason::SignedOut) => return,
            Err(reason) => tracing::warn!(?reason, "TCG+ live check failed; trying again"),
        }
        port.wait(LIVE_EVERY).await;
    }
}

/// Posts the updates when the live notices are on: in the app, and as a system notification too (the person may be in
/// another app, and the app's own notice is the one they see when they look at it).
fn post(updates: &[LiveUpdate], watching: Watching) {
    let Some(port) = port().filter(|port| port.live_notices()) else {
        return;
    };
    for update in updates {
        let (text, channel, title) = watching
            .appearance
            .with_tr(|tr| (live_text(update, tr), tr("Live events"), tr("Bandai TCG+ event")));
        port.system_notice(&channel, &title, &text);
        watching.notifier.info(text);
    }
}

/// Whether the stored event `id` is a TCG+ event starting today.
fn running_today(services: &Services, id: i64) -> bool {
    services.read(|store| {
        store
            .event(id)
            .is_ok_and(|event| event.tcg_plus_event_id.is_some() && event.date == today_local())
    })
}
