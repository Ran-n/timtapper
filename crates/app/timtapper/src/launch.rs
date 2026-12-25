/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:38:29.061520
+ Revised: 	2026/12/25 03:56:41.388213
*/

//! Starting the UI on each platform: on the desktop a phone-shaped window like the Python app's (412 x 892 with
//! its frame, at least 360 x 640) without Dioxus's default menu bar, kept off the screen until the page's first
//! frame (`start_window.rs`) and painted in the opening theme's background (`start_colour.rs`); elsewhere the
//! platform's own surface. The webview always loads [`INDEX`]: Dioxus's own page for debug builds imports a web font
//! from Google, so a debug build would neither look nor behave like a release. On Android that page already says
//! whether the phone is in dark mode ([`start_page`]).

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
#[cfg(any(feature = "desktop", feature = "mobile", test))]
const INDEX: &str = r#"<!DOCTYPE html>
<html>
    <head>
        <title>timtapper</title>
        <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
        <!-- hidden until shared.css is in (it shows the body): its unstyled first frame is never seen; 2 s at most -->
    <style>body{visibility:hidden;animation:tt-show 0s 2s forwards}@keyframes tt-show{to{visibility:visible}}</style>
        <!-- Dioxus's interpreter needs FinalizationRegistry and its eval channel WeakRef (both Chrome 84); without
             them an older Android WebView runs no edits at all. A registry that never calls back and a reference that
             holds on only keep a removed node's listeners or an eval's channel a while longer. -->
        <script>if(typeof FinalizationRegistry==="undefined"){window.FinalizationRegistry=class{register(){}unregister(){return false}}}if(typeof WeakRef==="undefined"){window.WeakRef=class{constructor(t){this.t=t}deref(){return this.t}}}</script>
        <!-- CUSTOM HEAD -->
    </head>
    <body>
        <div id="main"></div>
        <!-- MODULE LOADER -->
    </body>
</html>
"#;

/// [`INDEX`], with the phone's brightness on its root (`data-system`, which System mode's CSS follows) when the
/// platform has to say it itself. Set by a script after the first render, it came a frame too late: a dark phone
/// flashed the light theme at every start.
#[cfg(any(feature = "desktop", feature = "mobile", test))]
fn start_page(phone_dark: Option<bool>) -> String {
    let root = match phone_dark {
        None => return INDEX.to_owned(),
        Some(true) => r#"<html data-system="dark">"#,
        Some(false) => r#"<html data-system="light">"#,
    };
    INDEX.replacen("<html>", root, 1)
}

/// Whether the phone is in dark mode; none when it can't be asked (the workspace asks again once it is up).
#[cfg(all(any(feature = "desktop", feature = "mobile"), target_os = "android"))]
fn phone_dark() -> Option<bool> {
    timtapper_android::system_dark()
        .inspect_err(|error| tracing::warn!(%error, "the phone's dark mode is unknown at start"))
        .ok()
}

/// None: a desktop webview's `prefers-color-scheme` already follows the system.
#[cfg(all(any(feature = "desktop", feature = "mobile"), not(target_os = "android")))]
fn phone_dark() -> Option<bool> {
    None
}

/// Starts `app`.
pub fn launch(app: fn() -> Element, start: Start) {
    #[cfg(feature = "desktop")]
    launch_desktop(app, start);
    #[cfg(feature = "mobile")]
    {
        let _ = start.visible; // a phone always shows the app's surface
        let config = dioxus::mobile::Config::new()
            .with_custom_index(start_page(phone_dark()))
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
        .with_min_inner_size(LogicalSize::new(MIN_CLIENT.0, MIN_CLIENT.1))
        .with_visible(start.visible); // Dioxus shows it once the webview has loaded
    let config = Config::new()
        .with_menu(None)
        .with_custom_index(start_page(phone_dark()))
        .with_disable_context_menu(!start.devtools);
    #[cfg(target_os = "android")]
    let config = config.with_window(window);
    #[cfg(not(target_os = "android"))]
    let config = {
        // opened once here, before the webview: the app takes these settings rather than reading the file again
        let settings = crate::settings::AppSettings::open();
        let colour = crate::start_colour::background(&settings);
        crate::settings::keep_for_app(settings);
        config
            .with_window(coloured(window, colour))
            .with_background_color(colour)
            .with_on_window(crate::start_window::on_built(start)) // cloaked until the page has painted
    };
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

/// `window` in `colour`, the webview's own: Windows shows the window itself for a frame or two once it is uncloaked,
/// before the webview is over it, and that was a white flash on a dark theme.
#[cfg(all(feature = "desktop", not(target_os = "android")))]
fn coloured(window: dioxus::desktop::WindowBuilder, colour: (u8, u8, u8, u8)) -> dioxus::desktop::WindowBuilder {
    window.with_background_color(colour)
}

#[cfg(test)]
mod tests;
