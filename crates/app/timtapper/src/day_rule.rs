/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 16:42:41.205010
+ Revised: 	2026/12/22 16:42:41.205010
*/

//! The day rule (item 39): an event dated before today that is still in progress is finished by itself. It runs when
//! the store opens; the person's own Finish and Reopen are marked, so the rule leaves them alone.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use dioxus::core::spawn_forever;
#[cfg(not(target_arch = "wasm32"))]
use futures_util::StreamExt;
use timtapper_events::EventStore;
#[cfg(not(target_arch = "wasm32"))]
use timtapper_lifecycle::Wakeup;
use timtapper_storage::SharedStore;
#[cfg(not(target_arch = "wasm32"))]
use timtapper_ui_shared::Services;

/// How long the midnight watch sleeps when the time zone can't say where midnight is: an hour, then it asks again.
#[cfg(not(target_arch = "wasm32"))]
const RETRY: Duration = Duration::from_hours(1);

/// Finishes every past event still in progress. A refusal is logged and the app goes on with the events as stored.
pub(crate) fn finish_past_events(store: &mut SharedStore) {
    let today = timtapper_clock::today_local();
    if let Err(error) = store.finish_past_events(&today) {
        tracing::error!(target: "timtapper::store", error = %error, "past events not finished by the day rule");
    }
}

/// Starts the midnight watch (native only): a thread sleeps until the next local midnight and rings the screen's task,
/// which finishes the past events and refreshes the readers. Quitting wakes the thread, and it ends.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn watch_midnight(services: Services) {
    let (midnight, mut passed) = futures_channel::mpsc::unbounded::<()>();
    let stop = Arc::new(AtomicBool::new(false));
    let wake = Wakeup::new();
    let task = timtapper_lifecycle::global().register_waking("day rule", Arc::clone(&stop), Arc::clone(&wake));
    let spawned = std::thread::Builder::new()
        .name("timtapper-day-rule".into())
        .spawn(move || {
            let _task = task;
            while !stop.load(Ordering::SeqCst) {
                wake.wait_for(until_midnight());
                if !stop.load(Ordering::SeqCst) && midnight.unbounded_send(()).is_err() {
                    break;
                }
            }
        });
    if let Err(error) = spawned {
        tracing::error!(target: "timtapper::store", error = %error, "the midnight watch did not start");
        return;
    }
    spawn_forever(async move {
        while passed.next().await.is_some() {
            finish_past_events(&mut services.store.clone());
            services.refresh();
        }
    });
}

/// The wait until the next local midnight, or [`RETRY`] when the time zone can't say where it is.
#[cfg(not(target_arch = "wasm32"))]
fn until_midnight() -> Duration {
    timtapper_clock::secs_until_midnight().map_or(RETRY, |secs| Duration::from_secs(secs.max(1)))
}
