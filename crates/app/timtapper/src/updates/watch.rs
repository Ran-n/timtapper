/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:44.663244
+ Revised: 	2026/12/15 15:46:44.663244
*/

//! The newer-data watch: data written by a newer version (met by the store) makes the updater check at once. One
//! thread sleeps on the newer-data wake-up and looks at the flag when it rings; quitting wakes it too, and it ends.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::core::spawn_forever;
use futures_util::StreamExt;

use super::{Handle, Why, newer_data_wakeup, take_newer_data};

/// Starts the one thread watching for newer data, once a handle asks for it (not under the test driver).
pub(super) fn watch_newer_data(handle: Handle) {
    if cfg!(feature = "test-driver") {
        return;
    }
    let (found, mut seen) = futures_channel::mpsc::unbounded::<()>();
    let stop = Arc::new(AtomicBool::new(false));
    let wake = newer_data_wakeup();
    let task = timtapper_lifecycle::global().register_waking("update watch", Arc::clone(&stop), Arc::clone(&wake));
    let watching = std::thread::Builder::new()
        .name("timtapper-update-watch".into())
        .spawn(move || {
            let _task = task;
            // the wake-up keeps a ring that came before this thread started, so none is lost
            while !stop.load(Ordering::SeqCst) {
                wake.wait();
                if take_newer_data() && found.unbounded_send(()).is_err() {
                    return; // the app is closing
                }
            }
        });
    if let Err(err) = watching {
        tracing::error!(target: "timtapper::update", %err, "no thread to watch for newer data");
        return;
    }
    // spawn_forever, as the timer: the watch lives as long as the app, whichever screen asked for the first check
    spawn_forever(async move {
        while seen.next().await.is_some() {
            handle.check(Why::NewerData);
        }
    });
}
