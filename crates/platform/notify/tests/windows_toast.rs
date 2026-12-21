/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:43:50.096081
+ Revised: 	2026/12/21 17:09:44.203106
*/

//! Windows: a toast under the test's own app id (popup suppressed, so no toast shows on screen; it goes to the history,
//! which the test clears afterwards). It checks that Windows accepts the toast, not that a person saw it.
#![cfg(windows)]

use timtapper_platform_notify::{clear_test_state, show_as_test};

#[test]
fn a_toast_is_accepted_by_windows_and_the_history_is_cleared() {
    let shown = show_as_test("Live events", "Timtapper test", "Round 1 is paired (test)");
    let cleared = clear_test_state();
    shown.expect("Windows refused the test toast; the message says why");
    cleared.expect("the test toast's history or shortcut could not be cleared");
}
