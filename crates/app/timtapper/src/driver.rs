/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:34:50.924531
+ Revised: 	2026/12/21 14:43:16.108527
*/

//! The test driver (feature `test-driver`, never in a release): what the rendered tests (`tests/rendered_rust/`)
//! need from the app, built in so a test reads state rather than pixels.
//!
//! - It refuses to start anywhere but a scratch data folder ([`guard`]): on Windows and Linux a
//!   `TIMTAPPER_DATA_DIR`; on Android the separate `.driven` package (its own data); on the web a page served from
//!   this machine (its own origin's database).
//! - It opens the webview's developer tools ([`start`]): the tests drive the app over the Chrome developer tools
//!   Protocol on every target (`WebView2`'s debugging port, the Android `WebView`'s socket, the browser).
//! - On Windows its window is cloaked (painted but never on screen) unless `TIMTAPPER_SHOW_TEST_WINDOW=1`.
//! - The UI writes its state to a hidden element (`timtapper-ui-workspace`'s `test-driver` feature).
//! - `TIMTAPPER_DRIVER_SHARE_EVENT` / `TIMTAPPER_DRIVER_SHARE_TO` write an event's share card to a file
//!   ([`share`]).
//! - A `tcg_plus_check.txt` in the data folder runs the Bandai TCG+ sign-in and the secret store once ([`tcg_plus`]).

mod guard;
mod share;
// the TCG+ check needs the sign-in crate, which the web build doesn't have
#[cfg(not(target_arch = "wasm32"))]
mod tcg_plus;
#[cfg(all(windows, feature = "desktop"))]
mod window;

use timtapper_i18n::Lang;
use timtapper_storage::SharedStore;

pub use guard::guard;

/// The variable that shows the test window.
pub const SHOW_WINDOW_ENV: &str = "TIMTAPPER_SHOW_TEST_WINDOW";

/// Whether the test asked to see the window.
#[must_use]
pub fn window_shown() -> bool {
    std::env::var(SHOW_WINDOW_ENV).is_ok_and(|v| v == "1")
}

/// How the driver starts the app: developer tools on, the window hidden until it is cloaked.
#[must_use]
pub fn start() -> crate::launch::Start {
    crate::launch::Start {
        devtools: true,
        visible: window_shown(),
    }
}

/// Runs once the app is ready: cloaks the window, then the commands that need the store.
pub fn after_load(store: &SharedStore, lang: Lang) {
    #[cfg(all(windows, feature = "desktop"))]
    window::cloak_unless_shown();
    share::run(store, lang);
    #[cfg(not(target_arch = "wasm32"))]
    tcg_plus::run_if_asked();
}
