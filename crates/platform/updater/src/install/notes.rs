/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:26:50.933582
+ Revised: 	2026/12/16 00:34:30.967546
*/

//! Failures an update step survives but must still report: a copy that won't go, a deletion scheduled for the next
//! restart that Windows refused. The elevated helper runs hidden and before the app's log exists, so during a helper
//! run ([`start`] to [`take`]) these are kept here, on the thread that found them, and `take` hands them to the
//! helper's report, which the app reads into its own log. Outside a helper run nothing is kept: the app logs each
//! failure at once and never accumulates them.

use std::cell::RefCell;

thread_local! {
    /// The failures of the helper's run on this thread; `None` outside a run, when none are kept.
    static NOTES: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Logs a failure the update survives, and keeps it for the helper's report while a helper run collects them.
pub(super) fn note(text: String) {
    tracing::warn!(target: "timtapper::update", "{text}");
    NOTES.with(|notes| {
        if let Some(kept) = notes.borrow_mut().as_mut() {
            kept.push(text);
        }
    });
}

/// Starts keeping the failures noted on this thread: the elevated helper's run calls it first.
#[cfg(any(windows, test))]
pub(super) fn start() {
    NOTES.with(|notes| *notes.borrow_mut() = Some(Vec::new()));
}

/// The failures noted on this thread since [`start`], which are then forgotten and no longer kept (only the Windows
/// helper reports them).
#[cfg(any(windows, test))]
pub(super) fn take() -> Vec<String> {
    NOTES.with(|notes| notes.borrow_mut().take().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::{note, start, take};

    #[test]
    fn a_noted_failure_is_taken_once() {
        start();
        note("the staged copy wasn't deleted".into());
        note("the old program couldn't be scheduled".into());
        assert_eq!(
            take(),
            vec![
                "the staged copy wasn't deleted".to_owned(),
                "the old program couldn't be scheduled".to_owned()
            ]
        );
        assert!(take().is_empty(), "taken, so forgotten");
    }

    #[test]
    fn a_failure_noted_outside_a_helper_run_is_not_kept() {
        note("the app's own failure".into());
        start();
        assert!(take().is_empty(), "noted before the run, so nothing to report");
    }

    #[test]
    fn nothing_is_kept_after_a_run_has_taken_its_failures() {
        start();
        note("the first run's failure".into());
        assert_eq!(take(), vec!["the first run's failure".to_owned()]);
        note("a later failure in the app".into());
        assert!(take().is_empty(), "no run is collecting, so it isn't kept");
    }
}
