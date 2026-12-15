/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.490752
+ Revised: 	2026/12/15 14:43:27.250152
*/

//! When the automatic check runs: a minute after start, then a day after a successful check and an hour after a
//! failed one; a remembered last check sets the first one (a time in the future, the clock set back, waits at most a
//! day). A newer generation (the schedule started again, or a check that set the next one) leaves older timers
//! doing nothing, so one chain runs. Newer data is looked for every half second and checks at once.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use dioxus::{core::spawn_forever, prelude::*};
use futures_util::StreamExt;

use super::work::on_thread;
use super::{Handle, Why, last_check, take_newer_data};

/// Wait after a successful check.
pub(crate) const AFTER_SUCCESS: Duration = Duration::from_hours(24);
/// Wait after a failed check.
pub(crate) const AFTER_FAILURE: Duration = Duration::from_hours(1);
const FIRST: Duration = Duration::from_mins(1);
const NEWER_DATA_POLL: Duration = Duration::from_millis(500);
/// How often a waiting timer looks at its stop flag, so quitting ends it within this.
const STOP_POLL: Duration = Duration::from_millis(250);

/// Starts (or starts again) the schedule, and the watch for newer data (once).
pub(crate) fn start(handle: &Handle) {
    if !handle.0.watching.replace(true) {
        watch_newer_data(handle.clone());
    }
    if !handle.0.state.peek().automatic {
        stop_timer(handle);
        return;
    }
    let now = timtapper_clock::now_unix();
    let since = last_check(handle.0.settings.as_ref()).map_or(i64::MAX, |last| now.saturating_sub(last));
    let wait = first_wait(since);
    timer(handle.clone(), wait);
}

/// Ends the waiting timer, if any, at once: turning the daily check off must not leave its thread asleep for a day.
fn stop_timer(handle: &Handle) {
    set_timer(&handle.0.timer, None);
}

/// The first wait, given the seconds since the last successful check.
pub(crate) fn first_wait(since: i64) -> Duration {
    let day = AFTER_SUCCESS.as_secs().cast_signed();
    if since < 0 {
        return AFTER_SUCCESS; // the clock was set back: wait one interval at most
    }
    let left = Duration::from_secs((day - since).max(0).cast_unsigned());
    left.max(FIRST)
}

/// The next automatic check `wait` from now (only if automatic checks are on), in place of any timer already
/// waiting: every check ends here, the ones asked for or met by newer data too, and each would otherwise leave
/// another daily chain running beside the first.
pub(crate) fn after(handle: &Handle, wait: Duration) {
    if handle.0.state.peek().automatic {
        timer(handle.clone(), wait);
    } else {
        stop_timer(handle);
    }
}

/// Starts the one timer that runs the next scheduled check after `wait`. The timer is a thread waiting on a channel
/// with a timeout, registered with the lifecycle so quitting ends it; the previous timer's sender is dropped here,
/// which ends that thread's wait at once, so a stale timer never sleeps on for its day. It is spawned with
/// `spawn_forever`: a task of the screen that turned the check on would be dropped when that screen is left.
fn timer(handle: Handle, wait: Duration) {
    let (cancel, cancelled) = channel::<()>();
    set_timer(&handle.0.timer, Some(cancel));
    let stop = Arc::new(AtomicBool::new(false));
    let task = timtapper_lifecycle::global().register("update timer", Arc::clone(&stop));
    spawn_forever(async move {
        let due = on_thread("timtapper-update-timer", move || {
            let _task = task;
            wait_due(&cancelled, wait, &stop)
        })
        .await
        .unwrap_or(false);
        if due && handle.0.state.peek().automatic {
            handle.check(Why::Scheduled);
        }
    });
}

/// Keeps `next` as the running timer's sender (none when the timer is stopped), dropping the one it replaces, which
/// ends that timer's wait.
fn set_timer(slot: &RefCell<Option<Sender<()>>>, next: Option<Sender<()>>) {
    let previous = slot.replace(next);
    drop(previous);
}

/// Waits up to `wait` on `cancelled`; whether the time ran out. A sender dropped (the timer replaced) ends the wait
/// early, and that is not "due", nor is a raised `stop` (the app is quitting).
pub(crate) fn wait_due(cancelled: &Receiver<()>, wait: Duration, stop: &AtomicBool) -> bool {
    let deadline = Instant::now() + wait;
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        match cancelled.recv_timeout(left.min(STOP_POLL)) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
}

fn watch_newer_data(handle: Handle) {
    if cfg!(feature = "test-driver") {
        return;
    }
    let (found, mut seen) = futures_channel::mpsc::unbounded::<()>();
    let stop = Arc::new(AtomicBool::new(false));
    let task = timtapper_lifecycle::global().register("update watch", Arc::clone(&stop));
    let watching = std::thread::Builder::new()
        .name("timtapper-update-watch".into())
        .spawn(move || {
            let _task = task;
            // one thread for the app's life, looking at a flag: the store sets it wherever it meets newer data
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(NEWER_DATA_POLL);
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::{TryRecvError, channel};
    use std::time::Duration;

    use super::{AFTER_SUCCESS, FIRST, first_wait, set_timer, wait_due};

    #[test]
    fn a_replaced_timer_ends_at_once_instead_of_sleeping_out_its_wait() {
        let (cancel, cancelled) = channel::<()>();
        drop(cancel); // what replacing the timer does
        assert!(
            !wait_due(&cancelled, Duration::from_hours(24), &AtomicBool::new(false)),
            "a stale timer is not due, and it doesn't wait"
        );
    }

    #[test]
    fn turning_the_check_off_ends_the_waiting_timer_at_once() {
        let slot = RefCell::new(None);
        let (cancel, cancelled) = channel::<()>();
        set_timer(&slot, Some(cancel));
        set_timer(&slot, None); // what turning the daily check off does
        assert!(
            matches!(cancelled.try_recv(), Err(TryRecvError::Disconnected)),
            "the timer's sender is gone, so its wait ends"
        );
        assert!(!wait_due(&cancelled, Duration::from_hours(24), &AtomicBool::new(false)));
    }

    #[test]
    fn a_new_timer_ends_the_one_it_replaces() {
        let slot = RefCell::new(None);
        let (first, older) = channel::<()>();
        set_timer(&slot, Some(first));
        let (second, newer) = channel::<()>();
        set_timer(&slot, Some(second));
        assert!(
            matches!(older.try_recv(), Err(TryRecvError::Disconnected)),
            "the older timer ends"
        );
        assert!(
            matches!(newer.try_recv(), Err(TryRecvError::Empty)),
            "the new one keeps waiting"
        );
    }

    #[test]
    fn a_timer_that_runs_out_is_due() {
        let (_cancel, cancelled) = channel::<()>();
        assert!(wait_due(&cancelled, Duration::ZERO, &AtomicBool::new(false)));
    }

    #[test]
    fn quitting_ends_a_timer_that_is_still_waiting_within_a_poll() {
        let (_cancel, cancelled) = channel::<()>();
        let stop = AtomicBool::new(true); // raised by the lifecycle at quit
        let started = std::time::Instant::now();
        assert!(!wait_due(&cancelled, Duration::from_hours(24), &stop));
        assert!(started.elapsed() < Duration::from_secs(1), "the stop is seen at once");
    }

    #[test]
    fn a_timer_stopped_while_it_waits_is_not_due() {
        let (_cancel, cancelled) = channel::<()>();
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let raiser = std::sync::Arc::clone(&stop);
        let raise = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            raiser.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        assert!(!wait_due(&cancelled, Duration::from_hours(24), &stop));
        raise.join().expect("raised");
    }

    #[test]
    fn the_first_check_waits_a_minute_or_for_the_day_to_pass() {
        assert_eq!(first_wait(i64::MAX), FIRST, "never checked: a minute after start");
        assert_eq!(first_wait(3_600), std::time::Duration::from_hours(23));
        assert_eq!(first_wait(90_000), FIRST, "over a day ago: a minute after start");
        assert_eq!(
            first_wait(-5),
            AFTER_SUCCESS,
            "a check in the future waits one day at most"
        );
    }
}
