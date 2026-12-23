/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 12:00:00.000000
+ Revised: 	2026/12/23 08:58:59.713332
*/

//! The page's half of Android's back button: the JavaScript the app installs in the `WebView`, which the activity calls
//! synchronously (`window.timtapperBack()`). Only this module knows that script's shape; `back.rs` owns the Rust side
//! that answers its messages (`back`, `overlay`, `hint`); each branch returns its name, which the activity logs.

use timtapper_ui_shared::js_string;

use super::BackFrom;

/// The elements of the overlays a Back press closes first: the confirm dialog, the leader sheet, the event's ⋮ menu and
/// the full-screen logo (ids in `ui/shared` and `ui/event`).
pub(super) const OVERLAYS: &str = "#confirm-dialog, #leader-picker-sheet, #event-menu, #showcase";

/// How long a first press on a tab waits for the second, in milliseconds (as the Python app's timer).
const EXIT_WINDOW_MS: u32 = 2000;

/// The JS that closes an open dropdown list or overlay first; it returns from the press when it did.
fn close_first() -> String {
    format!(
        r"
    const list = document.querySelector('.dropdown-scrim');
    if (list) {{ list.click(); return 'dropdown'; }}
    if (document.querySelector({overlays})) {{ dioxus.send('overlay'); return 'overlay'; }}
",
        overlays = js_string(OVERLAYS)
    )
}

/// The page's half: answers the activity synchronously and tells Rust what to show or where to go. The tabs install
/// `window.timtapperBack`; a page above them installs `window.timtapperPageBack` (with its id), which the tabs' function
/// defers to while it is mounted, so one press has one answer (two handlers writing one global raced at start).
#[must_use]
pub(super) fn bridge(from: &BackFrom, id: u64) -> String {
    let close = close_first();
    match from {
        BackFrom::Page { .. } => format!(
            r"
window.timtapperPageBack = () => {{
{close}
    dioxus.send('back');
    return 'page';
}};
window.timtapperPageBackId = {id};
await new Promise(() => {{}});
"
        ),
        BackFrom::Tab => format!(
            r"
window.timtapperBack = () => {{
    if (window.timtapperPageBack) return window.timtapperPageBack();
{close}
    const now = Date.now();
    if (now - (window.timtapperLastBack || 0) < {EXIT_WINDOW_MS}) {{ window.timtapperLastBack = 0; return 'exit'; }}
    window.timtapperLastBack = now;
    dioxus.send('hint');
    return 'hint';
}};
await new Promise(() => {{}});
"
        ),
    }
}

/// Removes a page's bridge when its handler goes, unless a newer page has installed its own.
#[must_use]
pub(super) fn unbridge(id: u64) -> String {
    format!(
        "if (window.timtapperPageBackId === {id}) {{ delete window.timtapperPageBack; delete window.timtapperPageBackId; }}"
    )
}

#[cfg(test)]
mod tests {
    use super::{BackFrom, OVERLAYS, bridge, js_string, unbridge};
    use crate::routes::Route;

    fn events() -> Route {
        Route::Events {}
    }

    #[test]
    fn the_overlay_list_names_the_full_screen_logo() {
        assert!(
            OVERLAYS.contains(&format!("#{}", timtapper_ui_shared::SHOWCASE)),
            "{OVERLAYS}"
        );
    }

    #[test]
    fn a_tab_defers_to_a_mounted_page_before_anything_else() {
        let script = bridge(&BackFrom::Tab, 1);
        let defer = script
            .find("window.timtapperPageBack()")
            .expect("the tab defers to the page");
        let overlay_check = script.find(&js_string(OVERLAYS)).expect("the tab checks overlays");
        assert!(defer < overlay_check, "the page's answer comes first: {script}");
        assert!(script.contains("dioxus.send('hint')"), "{script}");
    }

    #[test]
    fn a_page_closes_its_dropdown_or_overlay_then_goes_back() {
        let script = bridge(&BackFrom::Page { parent: events() }, 7);
        assert!(script.contains("window.timtapperPageBack = "), "{script}");
        assert!(
            script.contains(".dropdown-scrim"),
            "an open dropdown list closes first: {script}"
        );
        assert!(script.contains("dioxus.send('overlay')"), "{script}");
        assert!(script.contains("dioxus.send('back')"), "{script}");
        assert!(script.contains("window.timtapperPageBackId = 7"), "{script}");
    }

    #[test]
    fn a_page_removes_only_its_own_bridge() {
        let script = unbridge(3);
        assert!(script.contains("window.timtapperPageBackId === 3"), "{script}");
        assert!(script.contains("delete window.timtapperPageBack"), "{script}");
    }
}
