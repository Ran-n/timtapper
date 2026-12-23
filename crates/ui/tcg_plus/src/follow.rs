/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:38:57.106277
+ Revised: 	2026/12/23 00:51:56.990557
*/

//! The live follower (item 52), mounted once at the app's root so it runs on any screen (and in the background on
//! Windows): each fifteen minutes it reads the entered TCG+ events, imports those starting today (asking first when a
//! hand-made event may be one), and every running stored event is checked every `LIVE_EVERY`, posting its round and
//! end notices. The event screen only shows that it follows (`LiveWatch`); it never checks by itself.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_clock::{now_unix, today_local};
use timtapper_events::EventStore;
use timtapper_tcg_import::ImportReason;
use timtapper_ui_shared::{Appearance, Notifier, Services, use_appearance, use_notifier, use_services};

use crate::front_override;
use crate::labels::live_text;
use crate::port::{ImportAnswer, LiveNotices, LiveUpdate, TcgPlusPort, TcgRow, port};
use crate::schedule::{IDLE, Schedule, running_today};

/// The stored events being followed now, shared with the event screens (`LiveWatch` reads it).
#[derive(Clone, Copy)]
pub struct Following(pub Signal<Vec<i64>>);

/// What the follower works with: the notices, the app's services, and the list it publishes.
#[derive(Clone)]
struct Host {
    notifier: Notifier,
    appearance: Appearance,
    services: Services,
    following: Signal<Vec<i64>>,
}

/// Starts the follower at the app's root; renders nothing. Without a port (the web) it does nothing.
#[component]
pub fn LiveFollower() -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let following = use_context_provider(|| Following(Signal::new(Vec::new()))).0;
    let host = Host {
        notifier: use_notifier(),
        appearance: use_appearance(),
        services: use_services(),
        following,
    };
    // runs once, at the root: the follower outlives every screen
    use_effect(move || {
        let (port, host) = (Rc::clone(&port), host.clone());
        spawn(async move {
            follow(port.as_ref(), host).await;
        });
    });
    rsx! {}
}

/// The follower's loop: one tick of work, then the wait the state asks for. Nothing is called while signed out.
async fn follow(port: &dyn TcgPlusPort, host: Host) {
    let mut schedule = Schedule::default();
    let mut permitted = false;
    loop {
        let now = now_unix();
        let (running, wait) = if port.signed_in() {
            let running = tick(port, &host, &mut schedule, now).await;
            if !permitted && !running.is_empty() && port.live_notices() {
                // the system permission for notices (Android 13+) is asked once, when an event is first followed
                port.set_live_notices(LiveNotices::On);
                permitted = true;
            }
            let wait = schedule.next_wait(now, &running);
            (running, wait)
        } else {
            (Vec::new(), IDLE)
        };
        host.following.clone().set(running);
        port.wait(wait).await;
    }
}

/// One tick: the entered events when due, then every running event that is due. Returns the events running today.
async fn tick(port: &dyn TcgPlusPort, host: &Host, schedule: &mut Schedule, now: i64) -> Vec<i64> {
    if schedule.entered_due(now) {
        entered_check(port, host, schedule).await;
        schedule.entered_checked(now);
    }
    let running = host.services.read(|store| {
        store
            .events()
            .map(|events| running_today(&events, &today_local()))
            .unwrap_or_default()
    });
    for event in running.iter().copied() {
        if schedule.live_due(event, now) {
            live_check(port, host, schedule, event).await;
        }
    }
    running
}

/// Reads the entered events and imports those starting today that aren't stored yet (once each per session when asked).
async fn entered_check(port: &dyn TcgPlusPort, host: &Host, schedule: &mut Schedule) {
    let rows = match port.entered_today().await {
        Ok(rows) => rows,
        Err(reason) => {
            tracing::warn!(?reason, "TCG+ entered events not read; trying again later");
            return;
        }
    };
    let fresh: Vec<TcgRow> = rows
        .into_iter()
        .filter(|row| row.stored.is_none() && !schedule.was_asked(row.tcg_id))
        .collect();
    for row in &fresh {
        import_found(port, host, schedule, row).await;
    }
}

/// Imports one event of today: stored (noted), or asked about (noted once) when a hand-made event may be it.
async fn import_found(port: &dyn TcgPlusPort, host: &Host, schedule: &mut Schedule, row: &TcgRow) {
    match port.import_one(row.tcg_id).await {
        Ok(ImportAnswer::Stored(_)) => {
            host.services.refresh();
            let text = host
                .appearance
                .with_tr(|tr| format!("{}: {}", tr("Imported"), row.title));
            host.notifier.info(text);
        }
        Ok(ImportAnswer::Ask(_)) => {
            schedule.asked(row.tcg_id);
            host.notifier
                .info(host.appearance.tr("Your TCG+ event today may already be here: merge?"));
        }
        Err(reason) => tracing::warn!(?reason, "TCG+ event of today not imported"),
    }
}

/// One live check of a running event: its new rounds and end are posted; a failed check is tried again at the next due
/// time (the owner paces every call).
async fn live_check(port: &dyn TcgPlusPort, host: &Host, schedule: &mut Schedule, event: i64) {
    match port.live_check(event).await {
        Ok(updates) => {
            host.services.refresh();
            let ended = updates.iter().any(|update| matches!(update, LiveUpdate::Ended { .. }));
            post(port, &updates, host).await;
            if ended {
                schedule.live_ended(event);
            } else {
                schedule.live_checked(event, now_unix());
            }
        }
        // the sign-in is gone: the next tick sees it, and nothing is called
        Err(ImportReason::SignedOut) => {}
        Err(reason) => {
            tracing::warn!(?reason, "TCG+ live check failed; trying again");
            schedule.live_checked(event, now_unix());
        }
    }
}

/// Posts the updates when the live notices are on: always in the app, and as a system notification only when the
/// person isn't looking at the app (in another app, or another window in front), so a notice never shows twice.
async fn post(port: &dyn TcgPlusPort, updates: &[LiveUpdate], host: &Host) {
    if !port.live_notices() || updates.is_empty() {
        return;
    }
    let looking = in_front().await;
    for update in updates {
        let (text, channel, title) = host
            .appearance
            .with_tr(|tr| (live_text(update, tr), tr("Live events"), tr("Bandai TCG+ event")));
        if !looking {
            port.system_notice(&channel, &title, &text);
        }
        host.notifier.info(text);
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
