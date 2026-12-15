/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 15:46:44.345913
+ Revised: 	2026/12/15 15:46:44.345913
*/

//! Panics in the log: a process-wide hook logs each panic through `tracing` (target `timtapper::panic`, with its
//! message and where it happened) and then runs the hook that was there before, so the default output on standard
//! error stays as it was.

use std::panic::{Location, PanicHookInfo};

/// Logs every panic from now on, through `tracing`, before the previous hook prints it as usual.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log_panic(info);
        previous(info);
    }));
}

fn log_panic(info: &PanicHookInfo<'_>) {
    let message = timtapper_lifecycle::panic_text(info.payload());
    tracing::error!(
        target: "timtapper::panic",
        location = %where_it_was(info.location()),
        message,
        "the app panicked"
    );
}

/// `file:line` of a panic, or `unknown place` when the runtime gives none.
#[must_use]
pub fn where_it_was(location: Option<&Location<'_>>) -> String {
    location.map_or_else(
        || "unknown place".to_owned(),
        |at| format!("{}:{}", at.file(), at.line()),
    )
}

#[cfg(test)]
mod tests {
    use std::panic::Location;

    use super::where_it_was;

    #[test]
    fn a_panic_says_its_file_and_line() {
        let at = Location::caller();
        assert_eq!(where_it_was(Some(at)), format!("{}:{}", at.file(), at.line()));
    }

    #[test]
    fn a_panic_without_a_place_says_so() {
        assert_eq!(where_it_was(None), "unknown place");
    }

    #[test]
    fn the_hook_that_was_there_still_runs_after_the_logging_one() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        let ran = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&ran);
        std::panic::set_hook(Box::new(move |_| seen.store(true, Ordering::SeqCst)));
        super::install_panic_hook();
        let caught = std::panic::catch_unwind(|| panic!("a panic for the hook"));
        drop(std::panic::take_hook()); // back to the default hook
        assert!(caught.is_err());
        assert!(ran.load(Ordering::SeqCst), "the previous hook still runs");
    }
}
