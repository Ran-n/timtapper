/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 01:46:20.835921
+ Revised: 	2026/12/27 06:08:11.690644
*/

//! An Import all that lost the connection tries again by itself, a minute later each time, and the app is kept running
//! for the first quarter of an hour of that; after it, the tries go on every five minutes for as long as the app runs.

use std::time::Duration;

use dioxus::prelude::*;
use timtapper_tcg_import::ImportReason;

use crate::port::{RunPhase, RunView, port};

/// The tries the app is kept running for.
const HELD_TRIES: u32 = 15;

/// Whether the run is stopped at a lost connection.
pub(crate) fn offline(run: &RunView) -> bool {
    run.phase == RunPhase::Stopped(ImportReason::Network)
}

/// Whether the app is still kept running after `tries` tries in a row without a connection.
pub(crate) const fn held(tries: u32) -> bool {
    tries < HELD_TRIES
}

/// The wait before the next try.
const fn wait(tries: u32) -> Duration {
    if held(tries) {
        Duration::from_mins(1)
    } else {
        Duration::from_mins(5)
    }
}

/// Runs the tries; the answer is how many were made in a row. Call it once, at the root.
pub(crate) fn use_retry() -> Signal<u32> {
    let port = port();
    let mut tries = use_signal(|| 0_u32);
    use_effect(move || {
        let Some(port) = port.clone() else {
            return;
        };
        let run = port.run_view();
        let view = run.read().clone();
        if !offline(&view) {
            // reading the list or an event isn't a connection yet: only an event that came in, or the end, is
            if view.done > 0 || matches!(view.phase, RunPhase::Finished | RunPhase::Cancelled) {
                tries.set(0);
            }
            return;
        }
        let made = *tries.peek();
        spawn(async move {
            port.wait(wait(made)).await;
            // the person may have resumed, cancelled or signed out meanwhile
            if offline(&run.peek()) && *tries.peek() == made {
                tries.set(made + 1);
                port.carry_on_run();
            }
        });
    });
    tries
}

#[cfg(test)]
mod tests {
    use super::{HELD_TRIES, held, offline, wait};
    use crate::port::{RunPhase, RunView};
    use std::time::Duration;
    use timtapper_tcg_import::ImportReason;

    #[test]
    fn only_a_lost_connection_is_tried_again() {
        let stopped = |reason| RunView {
            phase: RunPhase::Stopped(reason),
            ..RunView::idle()
        };
        assert!(offline(&stopped(ImportReason::Network)));
        assert!(!offline(&stopped(ImportReason::Blocked)));
        assert!(!offline(&stopped(ImportReason::SignedOut)));
    }

    #[test]
    fn the_tries_slow_down_and_let_the_app_rest_after_a_quarter_of_an_hour() {
        assert!(held(HELD_TRIES - 1) && !held(HELD_TRIES));
        assert_eq!(wait(0), Duration::from_mins(1));
        assert_eq!(wait(HELD_TRIES), Duration::from_mins(5));
    }
}
