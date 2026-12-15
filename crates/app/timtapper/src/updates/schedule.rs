/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 03:07:35.490752
+ Revised: 	2026/12/06 03:07:35.490752
*/

//! When the automatic check runs: a minute after start, then a day after a successful check and an hour after a
//! failed one; a remembered last check sets the first one (a time in the future, the clock set back, waits at most a
//! day). A newer generation (the schedule started again, or a check that set the next one) leaves older timers
//! doing nothing, so one chain runs. Newer data is looked for every half second and checks at once.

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

/// Starts (or starts again) the schedule, and the watch for newer data.
pub(crate) fn start(handle: &Handle) {
    let generation = next_generation(handle);
    if generation == 1 {
        watch_newer_data(handle.clone());
    }
    if !handle.0.state.peek().automatic {
        return;
    }
    let now = timtapper_clock::now_unix();
    let since = last_check(handle.0.settings.as_ref()).map_or(i64::MAX, |last| now.saturating_sub(last));
    let wait = first_wait(since);
    timer(handle.clone(), generation, wait);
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
    let generation = next_generation(handle);
    if handle.0.state.peek().automatic {
        timer(handle.clone(), generation, wait);
    }
}

/// A new generation: every timer started before it does nothing when it wakes.
fn next_generation(handle: &Handle) -> u64 {
    let generation = handle.0.generation.get() + 1;
    handle.0.generation.set(generation);
    generation
}

fn timer(handle: Handle, generation: u64, wait: Duration) {
    spawn(async move {
        on_thread("timtapper-update-timer", move || std::thread::sleep(wait)).await;
        if handle.0.generation.get() == generation && handle.0.state.peek().automatic {
            handle.check(Why::Scheduled);
        }
    });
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
    use super::{AFTER_SUCCESS, FIRST, first_wait};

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
