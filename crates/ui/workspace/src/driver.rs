/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:41:56.623788
+ Revised: 	2026/12/21 21:22:27.173099
*/

//! The UI's half of the test driver (feature `test-driver`, never in a release; the app crate's `driver` holds
//! the rest): a hidden state element on every screen ([`DriverState`]) and a command channel the rendered tests
//! call over the developer tools, `window.timtapperDriver({cmd: ...})`, which resolves to `{ok, result}` or
//! `{ok: false, error}`. Without the feature both are empty.

#[cfg(feature = "test-driver")]
mod commands;
#[cfg(feature = "test-driver")]
mod demo;
#[cfg(feature = "test-driver")]
mod json;
#[cfg(feature = "test-driver")]
mod notices;
mod state;
#[cfg(feature = "test-driver")]
mod updates;

pub use state::DriverState;

/// Starts the command channel once and returns the screens' generation: the routes are rebuilt from scratch each
/// time a test resets the app. Always 0 without the feature.
pub fn use_driver() -> u32 {
    #[cfg(feature = "test-driver")]
    return commands::use_commands();
    #[cfg(not(feature = "test-driver"))]
    0
}
