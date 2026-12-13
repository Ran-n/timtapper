/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:38:29.061520
+ Revised: 	2026/12/13 11:28:06.568263
*/

//! Starting the UI on each platform: on the desktop a phone-shaped window like the Python app's (412 x 892 with
//! its frame, at least 360 x 640) without Dioxus's default menu bar, painted in the opening theme's background
//! until the page's first frame (`start_colour.rs`); elsewhere the platform's own surface. The
//! webview always loads [`INDEX`]: Dioxus's own page for debug builds imports a web font from Google, so a debug
//! build would neither look nor behave like a release.

#[cfg(all(feature = "desktop", not(target_os = "android")))]
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::prelude::*;

/// How the test driver changes the start; a release starts with [`Start::RELEASE`].
#[derive(Debug, Clone, Copy)]
pub struct Start {
    /// The webview's developer tools are on (the rendered tests drive the app through them).
    pub devtools: bool,
    /// The window is shown at once (the driver shows a cloaked one itself).
    pub visible: bool,
}

impl Start {
    /// A release: no developer tools, the window shown.
    #[cfg_attr(
        feature = "test-driver",
        expect(dead_code, reason = "a driven build always starts as the driver says")
    )]
    pub const RELEASE: Self = Self {
        devtools: false,
        visible: true,
    };
}

/// The window's client area in dp: the Python window's 412 x 892 less Windows' frame.
#[cfg(feature = "desktop")]
const CLIENT: (f64, f64) = (396.0, 853.0);
/// The smallest client area: the Python window's 360 x 640 less the frame.
#[cfg(feature = "desktop")]
const MIN_CLIENT: (f64, f64) = (344.0, 601.0);

/// The page the webview starts from: Dioxus's release page with the app's title.
#[cfg(any(feature = "desktop", feature = "mobile"))]
const INDEX: &str = r#"<!DOCTYPE html>
<html>
    <head>
        <title>timtapper</title>
        <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
        <!-- CUSTOM HEAD -->
    </head>
    <body>
        <div id="main"></div>
        <!-- MODULE LOADER -->
    </body>
</html>
"#;

/// Whether the desktop window is shown once the page has painted: a release's is; the driven build shows its own.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
static SHOW_WHEN_PAINTED: AtomicBool = AtomicBool::new(false);

/// The page's wait for its first painted frame, at most 400 ms: a hidden window's page may never get a frame.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
const FIRST_FRAME: &str = "await Promise.race([new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))),     new Promise(r => setTimeout(r, 400))]); return true;";

/// Shows the desktop window once the page has painted its first frame: it opens hidden, so neither the window's
/// white nor an empty webview ever shows. Nothing elsewhere, or for the driven build.
pub fn use_show_when_painted() {
    #[cfg(all(feature = "desktop", not(target_os = "android")))]
    use_effect(|| {
        if SHOW_WHEN_PAINTED.swap(false, Ordering::Relaxed) {
            spawn(show_when_painted());
        }
    });
}

/// Waits for the page's first frame ([`FIRST_FRAME`]), then shows the window.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
async fn show_when_painted() {
    if let Err(err) = document::eval(FIRST_FRAME).await {
        tracing::warn!(%err, "no first-frame signal: showing the window now");
    }
    dioxus::desktop::window().set_visible(true);
}

/// Starts `app`.
pub fn launch(app: fn() -> Element, start: Start) {
    #[cfg(feature = "desktop")]
    launch_desktop(app, start);
    #[cfg(feature = "mobile")]
    {
        let _ = start.visible; // a phone always shows the app's surface
        let config = dioxus::mobile::Config::new()
            .with_custom_index(INDEX.to_owned())
            .with_disable_context_menu(!start.devtools);
        dioxus::LaunchBuilder::mobile().with_cfg(config).launch(app);
    }
    #[cfg(not(any(feature = "desktop", feature = "mobile")))]
    {
        let _ = (start.devtools, start.visible); // a browser tab: its own developer tools, always shown
        dioxus::launch(app);
    }
}

/// The desktop window (and Android's surface, which the desktop feature also builds) with `app` in it.
#[cfg(feature = "desktop")]
fn launch_desktop(app: fn() -> Element, start: Start) {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
    let window = WindowBuilder::new()
        .with_title("timtapper")
        .with_inner_size(LogicalSize::new(CLIENT.0, CLIENT.1))
        .with_min_inner_size(LogicalSize::new(MIN_CLIENT.0, MIN_CLIENT.1));
    // a desktop window opens hidden and is shown once the page has painted (use_show_when_painted), on the
    // opening theme's background; Android, which builds this too, keeps its surface as it was
    #[cfg(not(target_os = "android"))]
    let window = {
        SHOW_WHEN_PAINTED.store(start.visible, Ordering::Relaxed);
        window.with_visible(false)
    };
    #[cfg(target_os = "android")]
    let window = window.with_visible(start.visible);
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_custom_index(INDEX.to_owned())
        .with_disable_context_menu(!start.devtools);
    #[cfg(not(target_os = "android"))]
    let config = config.with_background_color(crate::start_colour::background());
    let mut config = config.with_custom_event_handler(|event, _| {
        if matches!(event, dioxus::desktop::tao::event::Event::LoopDestroyed) {
            crate::shutdown::run();
        }
    });
    if let Some(folder) = crate::data_folder::webview_folder() {
        config = config.with_data_directory(folder);
    }
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(app);
}
