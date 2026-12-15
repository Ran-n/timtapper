/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 23:53:50.658228
+ Revised: 	2026/12/15 09:45:47.201069
*/

//! Android's back button (`ui/app.py`'s `view_pop`): the activity (packaging/android/MainActivity.kt) asks the page
//! through `window.timtapperBack()`, which answers at once. On a screen above the tabs (an event, Credits) back
//! returns to the screen before it; on a tab a first press says "Press back again to exit" and a second within two
//! seconds answers `exit`, which moves the app to the background. Other platforms never call it (their back is the browser's or none).

use dioxus::prelude::*;
use timtapper_ui_shared::{use_appearance, use_notifier};

use crate::routes::Route;

/// The screen back is pressed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackFrom {
    /// One of the tabs: the app's first screen.
    Tab,
    /// A screen above the tabs: an event, or the Credits page.
    Page,
}

/// How long a first press on a tab waits for the second, in milliseconds (as the Python app's timer).
const EXIT_WINDOW_MS: u32 = 2000;

/// The page's half: answers the activity synchronously, tells Rust what to show or where to go.
fn bridge(from: BackFrom) -> String {
    let screen = match from {
        BackFrom::Tab => "tab",
        BackFrom::Page => "page",
    };
    format!(
        r"
window.timtapperBack = () => {{
    if ('{screen}' === 'page') {{ dioxus.send('back'); return 'handled'; }}
    const now = Date.now();
    if (now - (window.timtapperLastBack || 0) < {EXIT_WINDOW_MS}) {{ window.timtapperLastBack = 0; return 'exit'; }}
    window.timtapperLastBack = now;
    dioxus.send('hint');
    return 'handled';
}};
await new Promise(() => {{}});
"
    )
}

/// Answers back on the screen it sits on; renders nothing.
#[component]
pub fn BackHandler(from: BackFrom) -> Element {
    let notifier = use_notifier();
    let appearance = use_appearance();
    use_hook(move || {
        spawn(async move {
            let mut channel = document::eval(&bridge(from));
            while let Ok(press) = channel.recv::<String>().await {
                match press.as_str() {
                    "back" => go_back(),
                    "hint" => notifier.info(appearance.tr("Press back again to exit")),
                    other => tracing::warn!(other, "back: unknown message from the page"),
                }
            }
        });
    });
    rsx! {}
}

/// The screen before this one; the events list when there is none.
fn go_back() {
    let navigator = navigator();
    if navigator.can_go_back() {
        navigator.go_back();
    } else {
        navigator.replace(Route::Events {});
    }
}
