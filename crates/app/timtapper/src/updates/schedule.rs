/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.490752
+ Revised: 	2026/12/27 14:04:00.885376
*/

//! When the automatic check runs: two seconds after every start, however recent the last check was, so a new version is
//! told as soon as the app opens; then, while the app stays open, an hour after an answer and a quarter of an hour after
//! a check that failed or found a release still going up. The times count only from this run's own checks. A copy that met
//! newer data tries again sooner, and with the automatic check off too, since only an update opens that data.
//! A newer generation (the schedule started again, or a check that set the next one) leaves older timers doing nothing,
//! so one chain runs. Newer data is looked for when it is met: the store wakes the watch, which checks at once.
//! A timer looks at the clock once a minute and whenever the app is shown again: a sleep's own clock stands still while
//! the computer or phone sleeps, and the check that came due meanwhile must not wait for it.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_lifecycle::Wakeup;

use super::watch::watch_newer_data;
use super::work::on_thread;
use super::{Handle, Why};

/// The check at the start waits this long, so the first screen is drawn before it.
const FIRST: Duration = Duration::from_secs(2);
/// Wait after an answer, while the app stays open.
const AFTER_ANSWER: Duration = Duration::from_hours(1);
/// Wait after a check that failed, or that found a release still going up.
const AFTER_UNSETTLED: Duration = Duration::from_mins(15);
/// The first wait after a failed check of a copy that met newer data; it doubles up to [`AFTER_ANSWER`].
const NEWER_DATA_RETRY: Duration = Duration::from_mins(1);
/// The longest a timer sleeps before it looks at the clock again.
const LOOK_EVERY: Duration = Duration::from_mins(1);

/// How a check ended, for when the next one is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ended {
    /// With an answer.
    Answered,
    /// With a release that has no file for this system yet: it may still be going up.
    NoBuild,
    /// No source answered; this many checks in a row have.
    Failed(u32),
}

/// Who wants the next check: the setting, and whether this copy met data it can't open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wanted {
    /// The automatic check is on.
    pub automatic: bool,
    /// This copy met data a newer version saved.
    pub newer_data: bool,
}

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
    timer(handle.clone(), FIRST);
}

/// Ends the waiting timer, if any, at once: turning the check off must not leave its thread asleep.
fn stop_timer(handle: &Handle) {
    set_timer(&handle.0.timer, None);
}

/// The wait before the next check, or none when nothing asks for one.
pub(crate) fn next_wait(ended: Ended, wanted: Wanted) -> Option<Duration> {
    match ended {
        Ended::Failed(times) if wanted.newer_data => {
            let doubled = NEWER_DATA_RETRY.saturating_mul(2_u32.saturating_pow(times.saturating_sub(1)));
            Some(doubled.min(AFTER_ANSWER))
        }
        _ if !wanted.automatic => None,
        Ended::Answered => Some(AFTER_ANSWER),
        Ended::NoBuild | Ended::Failed(_) => Some(AFTER_UNSETTLED),
    }
}

/// Sets the next check after one that `ended`, in place of any timer already waiting: every check ends here, the ones
/// asked for or met by newer data too, and each would otherwise leave another chain running beside the first.
pub(crate) fn after(handle: &Handle, ended: Ended) {
    match next_wait(ended, wanted(handle)) {
        Some(wait) => timer(handle.clone(), wait),
        None => stop_timer(handle),
    }
}

fn wanted(handle: &Handle) -> Wanted {
    let state = handle.0.state.peek();
    Wanted {
        automatic: state.automatic,
        newer_data: state.newer_data,
    }
}

/// Makes the waiting timer look at the clock now: the app is shown again, and its check may have come due meanwhile.
pub(super) fn look_now(handle: &Handle) {
    if let Some(timer) = handle.0.timer.borrow().as_ref() {
        timer.wake.wake();
    }
}

/// Starts the one timer that runs the next scheduled check after `wait`. The timer is a thread asleep on its
/// [`Timer`], registered with the lifecycle so quitting wakes it; the previous timer is ended here, so a stale timer
/// never sleeps on. It is spawned with `spawn_forever`: a task of the screen that turned the check on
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
        let wanted = wanted(&handle);
        if due && (wanted.automatic || wanted.newer_data) {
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
    let started = Instant::now();
    let started_at = timtapper_clock::now_unix();
    loop {
        if timer.stop.load(Ordering::SeqCst) {
            return false;
        }
        let left = left(
            wait,
            started.elapsed(),
            timtapper_clock::now_unix().saturating_sub(started_at),
        );
        if left.is_zero() {
            return true;
        }
        timer.wake.wait_for(left.min(LOOK_EVERY));
    }
}

/// What is left of `wait`, by whichever clock says more has passed: `awake` (which may stand still while the device
/// sleeps) or the wall clock's `seconds` (which goes back when someone sets it back).
fn left(wait: Duration, awake: Duration, seconds: i64) -> Duration {
    let wall = Duration::from_secs(u64::try_from(seconds).unwrap_or(0));
    wait.saturating_sub(awake.max(wall))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    use super::{
        AFTER_ANSWER, AFTER_UNSETTLED, Ended, FIRST, NEWER_DATA_RETRY, Timer, Wanted, left, next_wait, set_timer,
        wait_due,
    };

    const ON: Wanted = Wanted {
        automatic: true,
        newer_data: false,
    };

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
        set_timer(&slot, None); // what turning the check off does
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
    fn a_start_checks_within_seconds_and_an_open_app_every_hour() {
        assert_eq!(FIRST, Duration::from_secs(2));
        assert_eq!(next_wait(Ended::Answered, ON), Some(Duration::from_hours(1)));
    }

    #[test]
    fn a_failed_check_and_a_release_still_going_up_are_asked_again_sooner() {
        assert_eq!(next_wait(Ended::Failed(1), ON), Some(Duration::from_mins(15)));
        assert_eq!(next_wait(Ended::Failed(9), ON), Some(AFTER_UNSETTLED));
        assert_eq!(next_wait(Ended::NoBuild, ON), Some(AFTER_UNSETTLED));
    }

    #[test]
    fn with_the_automatic_check_off_nothing_follows() {
        let off = Wanted { automatic: false, ..ON };
        for ended in [Ended::Answered, Ended::NoBuild, Ended::Failed(1)] {
            assert_eq!(next_wait(ended, off), None, "{ended:?}");
        }
    }

    #[test]
    fn a_copy_that_met_newer_data_keeps_trying_until_a_source_answers() {
        for automatic in [true, false] {
            let stuck = Wanted {
                automatic,
                newer_data: true,
            };
            let waits: Vec<_> = (1..=4).map(|times| next_wait(Ended::Failed(times), stuck)).collect();
            let minutes = [1, 2, 4, 8].map(|minutes| Some(NEWER_DATA_RETRY * minutes));
            assert_eq!(waits, minutes);
            assert_eq!(
                next_wait(Ended::Failed(u32::MAX), stuck),
                Some(AFTER_ANSWER),
                "an hour at most"
            );
        }
        let off = Wanted {
            automatic: false,
            newer_data: true,
        };
        assert_eq!(next_wait(Ended::Answered, off), None, "a source answered");
    }

    #[test]
    fn a_wait_counts_the_time_asleep_and_survives_a_clock_set_back() {
        let hour = Duration::from_hours(1);
        let awake = Duration::from_mins(5);
        assert_eq!(left(hour, awake, 300), Duration::from_mins(55));
        assert_eq!(
            left(hour, awake, 4 * 3_600),
            Duration::ZERO,
            "the computer slept for hours"
        );
        assert_eq!(
            left(hour, awake, -9_000),
            Duration::from_mins(55),
            "the clock was set back"
        );
    }

    #[test]
    fn a_timer_woken_before_its_time_goes_on_waiting() {
        let timer = Timer::default();
        timer.wake.wake(); // the app is shown again
        let started = std::time::Instant::now();
        let wait = Duration::from_millis(60);
        assert!(wait_due(&timer, wait));
        assert!(started.elapsed() >= wait);
    }
}
