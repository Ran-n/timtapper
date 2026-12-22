/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:50.096081
+ Revised: 	2026/12/22 11:39:19.303567
*/

//! Windows: a toast under the test's own app id (popup suppressed, so no toast shows on screen; it goes to the history,
//! which the test clears afterwards). It checks that Windows accepts the toast, not that a person saw it.
#![cfg(windows)]

use timtapper_platform_notify::{clear_test_state, show_as_test};

#[test]
fn a_toast_is_accepted_by_windows_and_the_history_is_cleared() {
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        // GitHub's Windows runners run the job as a service with no user desktop, where the notification platform
        // answers "Element not found" to every toast (seen 2026-12-22); the test runs on every developer machine
        eprintln!("skipped: GitHub's Windows runner has no notification platform");
        return;
    }
    let shown = show_as_test("Live events", "Timtapper test", "Round 1 is paired (test)");
    let cleared = clear_test_state();
    shown.expect("Windows refused the test toast; the message says why");
    cleared.expect("the test toast's history or shortcut could not be cleared");
}
