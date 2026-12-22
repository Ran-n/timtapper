/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.331749
+ Revised: 	2026/12/22 18:26:30.287329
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

use crate::front_override;
use crate::labels::live_text;
use crate::port::{LiveNotices, LiveUpdate, TcgPlusPort, port};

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
    // runs once when the watch appears (an effect with no reads, not `use_future`, whose tasks run in the app's scope)
    use_effect(move || {
        let (port, services) = (Rc::clone(&port), services.clone());
        spawn(async move {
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
        });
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
    if !still_running(services, watching.id) {
        return;
    }
    if port.live_notices() {
        // live notices are on by default, so the system permission (Android 13+) is asked here, when a running event
        // is first followed, rather than never; setting it again is harmless when it's already granted or refused
        port.set_live_notices(LiveNotices::On);
    }
    while still_running(services, watching.id) {
        match port.live_check(watching.id).await {
            Ok(updates) => {
                services.refresh();
                let ended = updates.iter().any(|u| matches!(u, LiveUpdate::Ended { .. }));
                post(&updates, watching).await;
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

/// Posts the updates when the live notices are on: always in the app, and as a system notification only when the
/// person isn't looking at the app (in another app, or another window in front), so a notice never shows twice.
async fn post(updates: &[LiveUpdate], watching: Watching) {
    let Some(port) = port().filter(|port| port.live_notices()) else {
        return;
    };
    if updates.is_empty() {
        return;
    }
    let looking = in_front().await;
    for update in updates {
        let (text, channel, title) = watching
            .appearance
            .with_tr(|tr| (live_text(update, tr), tr("Live events"), tr("Bandai TCG+ event")));
        if !looking {
            port.system_notice(&channel, &title, &text);
        }
        watching.notifier.info(text);
    }
}

/// The page script answering whether the app is in front: shown (Android pauses the web view, Windows hides a
/// minimised window's page) and holding the focus (another window isn't in front).
const IN_FRONT_SCRIPT: &str = "dioxus.send(document.visibilityState === 'visible' && document.hasFocus());";

/// Whether the person is looking at the app. When it can't be told, they're taken not to be, so the notice still
/// reaches them as a system notification.
async fn in_front() -> bool {
    if let Some(front) = front_override::forced() {
        return front;
    }
    match document::eval(IN_FRONT_SCRIPT).recv::<bool>().await {
        Ok(front) => front,
        Err(why) => {
            tracing::warn!(error = %why, "couldn't tell whether the app is in front; the system notice goes out too");
            false
        }
    }
}

/// Whether the stored event `id` is still being followed: a TCG+ event starting today that TCG+ hasn't finished (its
/// final results, stored as `finished`, end the checks at once).
fn still_running(services: &Services, id: i64) -> bool {
    services.read(|store| {
        store
            .event(id)
            .is_ok_and(|event| event.tcg_plus_event_id.is_some() && event.date == today_local() && !event.finished)
    })
}
