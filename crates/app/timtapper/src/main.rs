/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:23.619096
+ Revised: 	2026/12/22 17:05:53.947449
*/

//! timtapper: a local-first One Piece TCG match tracker with shareable stat cards. This crate is the composition
//! root: it answers the command line, starts logging, opens the store for this platform and hands the events to the
//! screens.

// a release on Windows is a windowed program: no console opens beside it (`--version` still prints to a pipe)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
// what each served asset is, for the handlers that serve them (Windows' appended assets, Android's APK assets)
#[cfg(any(test, all(any(feature = "desktop", feature = "mobile"), not(target_arch = "wasm32"))))]
mod asset_types;
// a desktop release's assets ride inside its exe (Android's are in the APK, the web's on the server)
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod bundle;
mod cards;
mod catalog;
#[cfg(not(target_arch = "wasm32"))]
mod data_folder;
mod day_rule;
// the desktop only: a phone app has no command line (std::env::args faults inside an Android library)
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod cli;
#[cfg(feature = "test-driver")]
mod driver;
mod lang;
mod launch;
mod logging;
// Android serves its APK's assets itself: Dioxus's own types break them on an old WebView
#[cfg(target_os = "android")]
mod phone_assets;
mod portraits;
mod settings;
#[cfg(not(target_arch = "wasm32"))]
mod shutdown;
// the desktop window only: what it paints before the page's first frame
#[cfg(all(feature = "desktop", not(target_os = "android")))]
mod start_colour;
// the desktop window's start: cloaked until the page's first frame
#[cfg(all(feature = "desktop", not(target_os = "android")))]
mod start_window;
mod store;
#[cfg(not(target_arch = "wasm32"))]
mod tcg_plus;
#[cfg(not(target_arch = "wasm32"))]
mod updates;

/// The version this copy runs; a desktop or Android debug build may be compiled as another (the updater's
/// `TIMTAPPER_TEST_VERSION`), the web build, which has no updater, never is.
#[cfg(not(target_arch = "wasm32"))]
use timtapper_updater::target::VERSION;
#[cfg(target_arch = "wasm32")]
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    // the Bandai TCG+ sign-in window, run as a child of this exe: it answers its parent and never starts the app
    #[cfg(windows)]
    if timtapper_tcg_plus_session::is_sign_in_child(&std::env::args().collect::<Vec<_>>()) {
        std::process::exit(timtapper_tcg_plus_session::run_sign_in_child());
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    if let cli::Next::Exit(code) = cli::answer(&std::env::args().skip(1).collect::<Vec<_>>()) {
        std::process::exit(code);
    }
    logging::init();
    logging::install_panic_hook(); // before anything else can panic, so every panic reaches the log
    tracing::info!(version = VERSION, "starting");
    #[cfg(not(target_arch = "wasm32"))]
    {
        data_folder::prepare(); // before anything opens the data folder, the log file included
        data_folder::open_log();
    }
    #[cfg(feature = "test-driver")]
    {
        if let Err(why) = driver::guard() {
            tracing::error!(%why, "test driver refused: it runs only on scratch data");
            std::process::exit(2);
        }
        launch::launch(app::App, driver::start());
    }
    #[cfg(not(feature = "test-driver"))]
    launch::launch(app::App, launch::Start::RELEASE);
}
