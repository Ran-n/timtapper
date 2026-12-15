/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 16:26:50.933582
+ Revised: 	2026/12/15 18:55:24.771536
*/

//! Failures an update step survives but must still report: a copy that won't go, a deletion scheduled for the next
//! restart that Windows refused. The elevated helper runs hidden and before the app's log exists, so these are kept
//! here, on the thread that found them, and [`take`] hands them to the helper's report, which the app reads into its
//! own log. The app itself never takes them: it logs each one at once, and the list stays short (only failures).

use std::cell::RefCell;

thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Logs a failure the update survives, and keeps it for the helper's report.
pub(super) fn note(text: String) {
    tracing::warn!(target: "timtapper::update", "{text}");
    NOTES.with(|notes| notes.borrow_mut().push(text));
}

/// The failures noted on this thread so far, which are then forgotten (only the Windows helper reports them).
#[cfg(any(windows, test))]
pub(super) fn take() -> Vec<String> {
    NOTES.with(|notes| std::mem::take(&mut *notes.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::{note, take};

    #[test]
    fn a_noted_failure_is_taken_once() {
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
}
