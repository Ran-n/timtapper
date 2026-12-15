/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.490752
+ Revised: 	2026/12/15 12:49:58.340954
*/

//! When the automatic check runs: a minute after start, then a day after a successful check and an hour after a
//! failed one; a remembered last check sets the first one (a time in the future, the clock set back, waits at most a
//! day). A newer generation (the schedule started again, or a check that set the next one) leaves older timers
//! doing nothing, so one chain runs. Newer data is looked for every half second and checks at once.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use dioxus::prelude::*;
use futures_util::StreamExt;

use super::work::on_thread;
use super::{Handle, Why, last_check, take_newer_data};

/// Wait after a successful check.
pub(crate) const AFTER_SUCCESS: Duration = Duration::from_hours(24);
/// Wait after a failed check.
pub(crate) const AFTER_FAILURE: Duration = Duration::from_hours(1);
const FIRST: Duration = Duration::from_mins(1);
const NEWER_DATA_POLL: Duration = Duration::from_millis(500);

/// Starts (or starts again) the schedule, and the watch for newer data (once).
pub(crate) fn start(handle: &Handle) {
    if !handle.0.watching.replace(true) {
        watch_newer_data(handle.clone());
    }
    if !handle.0.state.peek().automatic {
        return;
    }
    let now = timtapper_clock::now_unix();
    let since = last_check(handle.0.settings.as_ref()).map_or(i64::MAX, |last| now.saturating_sub(last));
    let wait = first_wait(since);
    timer(handle.clone(), wait);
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
    }
}

/// Starts the one timer that runs the next scheduled check after `wait`. The timer is a thread waiting on a channel
/// with a timeout; the previous timer's sender is dropped here, which ends that thread's wait at once, so a stale
/// timer never sleeps on for its day.
fn timer(handle: Handle, wait: Duration) {
    let (cancel, cancelled) = channel::<()>();
    replace_timer(&handle, cancel);
    spawn(async move {
        let due = on_thread("timtapper-update-timer", move || wait_due(&cancelled, wait))
            .await
            .unwrap_or(false);
        if due && handle.0.state.peek().automatic {
            handle.check(Why::Scheduled);
        }
    });
}

/// Keeps `cancel` as the running timer's sender, dropping (and so ending) the one it replaces.
fn replace_timer(handle: &Handle, cancel: Sender<()>) {
    let previous = handle.0.timer.replace(Some(cancel));
    drop(previous);
}

/// Waits up to `wait` on `cancelled`; whether the time ran out. A sender dropped (the timer replaced) ends the wait
/// early, and that is not "due".
pub(crate) fn wait_due(cancelled: &Receiver<()>, wait: Duration) -> bool {
    matches!(cancelled.recv_timeout(wait), Err(RecvTimeoutError::Timeout))
}

fn watch_newer_data(handle: Handle) {
    if cfg!(feature = "test-driver") {
        return;
    }
    let (found, mut seen) = futures_channel::mpsc::unbounded::<()>();
    let watching = std::thread::Builder::new()
        .name("timtapper-update-watch".into())
        .spawn(move || {
            // one thread for the app's life, looking at a flag: the store sets it wherever it meets newer data
            loop {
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
    spawn(async move {
        while seen.next().await.is_some() {
            handle.check(Why::NewerData);
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::{AFTER_SUCCESS, FIRST, first_wait, wait_due};

    #[test]
    fn a_replaced_timer_ends_at_once_instead_of_sleeping_out_its_wait() {
        let (cancel, cancelled) = channel::<()>();
        drop(cancel); // what replacing the timer does
        assert!(
            !wait_due(&cancelled, Duration::from_hours(24)),
            "a stale timer is not due, and it doesn't wait"
        );
    }

    #[test]
    fn a_timer_that_runs_out_is_due() {
        let (_cancel, cancelled) = channel::<()>();
        assert!(wait_due(&cancelled, Duration::ZERO));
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
