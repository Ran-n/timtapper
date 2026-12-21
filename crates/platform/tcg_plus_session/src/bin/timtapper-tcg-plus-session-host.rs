/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:58:04.446513
+ Revised: 	2026/12/21 14:43:17.357864
*/

//! The test host of this crate's tests (`tests/session`): the sign-in window's process. The tests run it in the
//! window's child mode, so the window's real code runs against a local site. It is built only with the `test-host`
//! feature, which the app never turns on.

#![cfg(windows)]

fn main() {
    std::process::exit(timtapper_tcg_plus_session::run_sign_in_child());
}

#[cfg(not(windows))]
fn main() {}
