/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.490752
+ Revised: 	2026/12/15 15:46:57.859310
*/

//! When the automatic check runs: a minute after start, then a day after a successful check and an hour after a
//! failed one; a remembered last check sets the first one (a time in the future, the clock set back, waits at most a
//! day). A newer generation (the schedule started again, or a check that set the next one) leaves older timers
//! doing nothing, so one chain runs. Newer data is looked for when it is met: the store wakes the watch, which
//! checks at once. Nothing polls: each thread sleeps until it is due, replaced or quit.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_lifecycle::Wakeup;

use super::watch::watch_newer_data;
use super::work::on_thread;
use super::{Handle, Why, last_check};

/// Wait after a successful check.
pub(crate) const AFTER_SUCCESS: Duration = Duration::from_hours(24);
/// Wait after a failed check.
pub(crate) const AFTER_FAILURE: Duration = Duration::from_hours(1);
const FIRST: Duration = Duration::from_mins(1);

/// A waiting timer: its stop flag, and the wake-up that ends its sleep the moment it is stopped.
#[derive(Clone, Default)]
pub(super) struct Timer {
    stop: Arc<AtomicBool>,
    wake: Arc<Wakeup>,
}

impl Timer {
    /// Stops the timer: its wait ends at once and it is not due.
    fn end(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.wake.wake();
    }
}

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

/// Starts the one timer that runs the next scheduled check after `wait`. The timer is a thread asleep on its
/// [`Timer`], registered with the lifecycle so quitting wakes it; the previous timer is ended here, so a stale timer
/// never sleeps on for its day. It is spawned with `spawn_forever`: a task of the screen that turned the check on
/// would be dropped when that screen is left.
fn timer(handle: Handle, wait: Duration) {
    let timer = Timer::default();
    set_timer(&handle.0.timer, Some(timer.clone()));
    let task =
        timtapper_lifecycle::global().register_waking("update timer", Arc::clone(&timer.stop), Arc::clone(&timer.wake));
    spawn_forever(async move {
        let due = on_thread("timtapper-update-timer", move || {
            let _task = task;
            wait_due(&timer, wait)
        })
        .await
        .unwrap_or(false);
        if due && handle.0.state.peek().automatic {
            handle.check(Why::Scheduled);
        }
    });
}

/// Keeps `next` as the running timer (none when the timer is stopped), ending the one it replaces.
fn set_timer(slot: &RefCell<Option<Timer>>, next: Option<Timer>) {
    let previous = slot.replace(next);
    if let Some(previous) = previous {
        previous.end();
    }
}

/// Sleeps until `wait` has passed; whether it did. A timer ended while it sleeps (replaced, turned off, or the app
/// quitting) is not due, and it ends at once rather than sleeping out its wait.
pub(crate) fn wait_due(timer: &Timer, wait: Duration) -> bool {
    let deadline = Instant::now() + wait;
    loop {
        if timer.stop.load(Ordering::SeqCst) {
            return false;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        timer.wake.wait_for(left);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    use super::{AFTER_SUCCESS, FIRST, Timer, first_wait, set_timer, wait_due};

    #[test]
    fn a_replaced_timer_ends_at_once_instead_of_sleeping_out_its_wait() {
        let slot = RefCell::new(None);
        let older = Timer::default();
        set_timer(&slot, Some(older.clone()));
        set_timer(&slot, Some(Timer::default()));
        assert!(older.stop.load(Ordering::SeqCst), "the older timer is stopped");
        assert!(
            !wait_due(&older, Duration::from_hours(24)),
            "a stale timer is not due, and it doesn't wait"
        );
    }

    #[test]
    fn turning_the_check_off_ends_the_waiting_timer_at_once() {
        let slot = RefCell::new(None);
        let timer = Timer::default();
        set_timer(&slot, Some(timer.clone()));
        set_timer(&slot, None); // what turning the daily check off does
        assert!(timer.stop.load(Ordering::SeqCst));
        assert!(!wait_due(&timer, Duration::from_hours(24)));
    }

    #[test]
    fn a_new_timer_keeps_waiting_and_ends_only_the_one_it_replaces() {
        let slot = RefCell::new(None);
        let first = Timer::default();
        set_timer(&slot, Some(first.clone()));
        let second = Timer::default();
        set_timer(&slot, Some(second.clone()));
        assert!(first.stop.load(Ordering::SeqCst), "the older timer ends");
        assert!(!second.stop.load(Ordering::SeqCst), "the new one keeps waiting");
    }

    #[test]
    fn a_timer_that_runs_out_is_due() {
        assert!(wait_due(&Timer::default(), Duration::ZERO));
    }

    #[test]
    fn quitting_ends_a_timer_that_is_still_waiting() {
        let timer = Timer::default();
        timer.end(); // what quitting does to a registered timer
        assert!(
            !wait_due(&timer, Duration::from_hours(24)),
            "the stop is seen before any sleep"
        );
    }

    #[test]
    fn a_timer_ended_while_it_sleeps_is_woken_and_not_due() {
        let timer = Timer::default();
        let ender = timer.clone();
        // whichever comes first, the end is seen: before the sleep it is the flag, during it the wake-up
        let ending = std::thread::spawn(move || ender.end());
        assert!(!wait_due(&timer, Duration::from_hours(24)));
        ending.join().expect("ended");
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
