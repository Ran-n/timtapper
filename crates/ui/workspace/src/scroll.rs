/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 18:10:52.350056
+ Revised: 	2026/12/15 20:14:29.969971
*/

//! Where each screen opens: an event at its top, a tab or Credits where it was left. The page scrolls as a whole, and a desktop
//! or Android web view keeps one scroll position as the router swaps screens: opening an event from far down the list
//! showed its page scrolled as far, and going back put the list wherever the event had been scrolled.
//!
//! The page keeps the positions (`window.__timtapperScroll`): a scroll listener follows the current screen's, and on
//! each route change the script stores it under the screen being left, then scrolls the new one to its own. The
//! script runs right after Dioxus applies the new screen, before the browser fires the scroll event of a page that
//! got shorter, so the stored position is the one the person left.

use dioxus::prelude::*;
use timtapper_ui_shared::js_string;

use crate::routes::Route;

/// The page's half: remembers and restores positions by path; `PATH` (a JavaScript string) and `REMEMBER` (`true` or
/// `false`) are filled in.
const SCRIPT: &str = r"
const memory = window.__timtapperScroll || (window.__timtapperScroll = { at: {}, path: null, y: 0 });
if (!memory.listening) {
    memory.listening = true;
    window.addEventListener('scroll', () => { memory.y = window.scrollY; }, { passive: true });
}
if (memory.path !== null && memory.remember) memory.at[memory.path] = memory.y;
memory.path = PATH;
memory.remember = REMEMBER;
const y = REMEMBER ? (memory.at[PATH] || 0) : 0;
window.scrollTo(0, y);
memory.y = y;
";

/// Restores or resets the scroll position whenever the route changes; sits on every screen.
#[component]
pub fn ScrollPlace() -> Element {
    let path = use_route::<Route>().to_string();
    use_effect(use_reactive!(|path| {
        // a tab and Credits are returned to; an event always opens at its top
        let remember = !path.starts_with("/event/");
        let quoted = js_string(&path);
        document::eval(
            &SCRIPT
                .replace("PATH", &quoted)
                .replace("REMEMBER", if remember { "true" } else { "false" }),
        );
    }));
    rsx! {}
}

#[cfg(test)]
mod tests {
    use timtapper_ui_shared::js_string;

    #[test]
    fn a_path_becomes_a_safe_javascript_string() {
        assert_eq!(js_string("/event/12"), "\"\\u002fevent\\u002f12\"");
        assert_eq!(js_string("/a'b\"c"), "\"\\u002fa\\u0027b\\u0022c\"");
    }
}
