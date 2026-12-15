/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 18:10:52.350056
+ Revised: 	2026/12/15 13:00:50.675181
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

use crate::routes::Route;

/// The page's half: remembers and restores positions by path; `{path}` and `{remember}` are filled in.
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

/// `text` as a JavaScript string literal: letters, digits, `/`, `-` and `_` as they are, anything else escaped.
fn js_string(text: &str) -> String {
    use std::fmt::Write as _;

    let mut quoted = String::from("\"");
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_') {
            quoted.push(c);
        } else {
            // `\u{…}` holds any code point, astral ones too
            let _ = write!(quoted, "\\u{{{:x}}}", u32::from(c));
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::js_string;

    #[test]
    fn a_path_becomes_a_safe_javascript_string() {
        assert_eq!(js_string("/event/12"), "\"/event/12\"");
        assert_eq!(js_string("/a'b\"c"), "\"/a\\u{27}b\\u{22}c\"");
        assert_eq!(js_string("/é😀"), "\"/\\u{e9}\\u{1f600}\"");
    }
}
