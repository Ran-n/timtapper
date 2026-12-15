/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:44.663244
+ Revised: 	2026/12/15 19:31:01.825018
*/

//! The newer-data watch: data written by a newer version (met by the store) makes the updater check at once. One
//! thread sleeps on the newer-data wake-up and looks at the flag when it rings; quitting wakes it too, and it ends.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use dioxus::core::spawn_forever;
use futures_util::StreamExt;
use timtapper_lifecycle::Wakeup;

use super::{Handle, Why, newer_data_wakeup, take_newer_data};

/// The generation of the newest watch thread. A start takes the next one; a thread of an older generation (one a
/// failed restart left asleep, shutdown having timed out before it woke) ends on its next wake, so only one watches.
static CURRENT: AtomicU64 = AtomicU64::new(0);

/// Starts the one thread watching for newer data, once a handle asks for it (not under the test driver). A second
/// start makes the older thread stale rather than sharing the wake-up with it.
pub(super) fn watch_newer_data(handle: Handle) {
    if cfg!(feature = "test-driver") {
        return;
    }
    let (found, mut seen) = futures_channel::mpsc::unbounded::<()>();
    let stop = Arc::new(AtomicBool::new(false));
    let wake = newer_data_wakeup();
    let started = start_generation(|generation| {
        let task = timtapper_lifecycle::global().register_waking("update watch", Arc::clone(&stop), Arc::clone(&wake));
        std::thread::Builder::new()
            .name("timtapper-update-watch".into())
            .spawn(move || {
                let _task = task;
                watch_loop(&wake, &stop, generation, &|| found.unbounded_send(()).is_ok());
            })
            .map(drop)
    });
    if let Err(err) = started {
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

/// Makes the next generation current, then starts its thread with `spawn`. When the thread can't start, the
/// generation before stays current, so the watch that is already running keeps going.
fn start_generation(spawn: impl FnOnce(u64) -> io::Result<()>) -> io::Result<()> {
    let previous = CURRENT.fetch_add(1, Ordering::SeqCst);
    let generation = previous + 1;
    let result = spawn(generation);
    if result.is_err() {
        // a newer start that already took the number stays current; the restore is then refused
        let superseded = CURRENT
            .compare_exchange(generation, previous, Ordering::SeqCst, Ordering::SeqCst)
            .is_err();
        tracing::debug!(superseded, "newer-data watch did not start: the running one stays");
    }
    result
}

/// Whether the watch of `generation` may still act: not stopped, and no newer watch started since.
fn is_current(stop: &AtomicBool, generation: u64) -> bool {
    !stop.load(Ordering::SeqCst) && CURRENT.load(Ordering::SeqCst) == generation
}

/// The watch's loop: take the flag when rung and report it through `found` (false: the app is closing). A thread that
/// wakes stale takes nothing and rings the wake-up once more, so a ring it took is handed to the watch that replaced
/// it. The wake-up keeps a ring that came before the thread started, so none is lost.
fn watch_loop(wake: &Wakeup, stop: &AtomicBool, generation: u64, found: &dyn Fn() -> bool) {
    while is_current(stop, generation) {
        if take_newer_data() && !found() {
            return;
        }
        wake.wait();
        if !is_current(stop, generation) {
            wake.wake();
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use timtapper_lifecycle::Wakeup;

    use super::{CURRENT, start_generation, watch_loop};
    use crate::updates::NEWER_DATA;

    /// The tests share the newer-data flag and the generation, so they run one at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Starts a newer watch, as a second start of the watch does.
    fn newer_start() -> u64 {
        CURRENT.fetch_add(1, Ordering::SeqCst) + 1
    }

    #[test]
    fn a_stale_watch_takes_no_flag_and_leaves_the_ring_for_the_newer_one() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let stale = newer_start();
        newer_start();
        NEWER_DATA.store(true, Ordering::SeqCst);
        let wake = Wakeup::new();
        wake.wake();
        let stop = AtomicBool::new(false);
        let found = Cell::new(0_u32);
        watch_loop(&wake, &stop, stale, &|| {
            found.set(found.get() + 1);
            true
        });
        assert_eq!(found.get(), 0, "a stale watch reports nothing");
        assert!(
            NEWER_DATA.swap(false, Ordering::SeqCst),
            "the flag stays for the newer watch"
        );
        assert!(wake.wait_for(Duration::ZERO), "the ring is still there (not consumed)");
    }

    #[test]
    fn a_watch_that_becomes_stale_while_it_handles_a_ring_passes_the_ring_on() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = newer_start();
        NEWER_DATA.store(true, Ordering::SeqCst);
        let wake = Wakeup::new();
        wake.wake();
        let stop = AtomicBool::new(false);
        let found = Cell::new(0_u32);
        watch_loop(&wake, &stop, current, &|| {
            found.set(found.get() + 1);
            newer_start(); // a newer watch starts while this one is reporting
            true
        });
        assert_eq!(found.get(), 1, "the flag taken while current is reported once");
        assert!(
            wake.wait_for(Duration::ZERO),
            "the ring this watch consumed is passed on to the newer watch"
        );
    }

    #[test]
    fn a_stopped_watch_ends_without_taking_the_flag() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = newer_start();
        NEWER_DATA.store(true, Ordering::SeqCst);
        let wake = Wakeup::new();
        let stop = AtomicBool::new(true); // quitting raised the flag before the watch ran
        watch_loop(&wake, &stop, current, &|| panic!("a stopped watch reports nothing"));
        assert!(NEWER_DATA.swap(false, Ordering::SeqCst), "the flag is left as it was");
    }

    #[test]
    fn a_thread_that_cannot_start_leaves_the_running_watch_current() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let running = newer_start();
        let failed = start_generation(|_| Err(std::io::Error::other("no thread")));
        assert!(failed.is_err(), "the spawn's error is reported");
        assert_eq!(
            CURRENT.load(Ordering::SeqCst),
            running,
            "the running watch is still the current one"
        );
        let started = start_generation(|generation| {
            assert_eq!(generation, running + 1, "the next generation is handed to the spawn");
            Ok(())
        });
        assert!(started.is_ok());
        assert_eq!(
            CURRENT.load(Ordering::SeqCst),
            running + 1,
            "a started watch is the current one"
        );
    }
}
