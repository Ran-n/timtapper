/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.173343
+ Revised: 	2026/12/15 11:25:19.047549
*/

//! The keyboard rules of the app's overlays (the confirm dialog, the leader picker sheet): focus moves into an overlay
//! when it opens, Tab cycles within it, Escape closes it, and focus returns to what had it when it closes. A
//! screen reader and a keyboard user both need that, since a modal that leaves focus behind it can't be used.
//! The focus moves run as page script, as the page has no other way to reach the element's focus.

use dioxus::prelude::*;

/// The controls a keyboard user can land on, in page order.
const CONTROLS: &str = "button, [href], input, select, textarea, [tabindex='0']";

/// What a key asks of an open overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Close it (Escape).
    Close,
    /// Move focus by this many controls: 1 forward, -1 back (Tab, Shift+Tab).
    Cycle(i8),
}

/// The overlay's action for `key` pressed with `modifiers`, if it has one.
#[must_use]
pub fn key_action(key: &Key, modifiers: Modifiers) -> Option<KeyAction> {
    match key {
        Key::Escape => Some(KeyAction::Close),
        Key::Tab => Some(KeyAction::Cycle(if modifiers.shift() { -1 } else { 1 })),
        _ => None,
    }
}

/// Moves focus into the overlay `root` (its element id). The element that had focus is remembered to return to,
/// unless focus is already inside the overlay (a control took it on mount): then that is not the element to return to.
pub fn focus_into(root: &str) {
    // a missing root (the overlay closed meanwhile) has nothing to focus; the script then does nothing
    document::eval(&format!(
        "(() => {{ const root = document.getElementById('{root}'); if (!root) return; \
         if (!root.contains(document.activeElement)) window.__timtapperReturnFocus = document.activeElement; \
         const first = Array.from(root.querySelectorAll(\"{CONTROLS}\")).find(e => !e.disabled); \
         if (first) first.focus(); }})();"
    ));
}

/// Gives focus back to the element that had it before the overlay opened.
pub fn restore_focus() {
    document::eval(
        "(() => { const el = window.__timtapperReturnFocus; window.__timtapperReturnFocus = null; \
         if (el && el.focus) el.focus(); })();",
    );
}

/// What a key does in an open overlay `root`: Escape calls `close`, and Tab moves to the next control (Shift+Tab to
/// the previous), wrapping at either end so focus never leaves the overlay.
pub fn handle_key(event: &KeyboardEvent, root: &str, close: impl FnOnce()) {
    let Some(action) = key_action(&event.key(), event.modifiers()) else {
        return;
    };
    event.prevent_default();
    match action {
        KeyAction::Close => close(),
        KeyAction::Cycle(step) => cycle(root, step),
    }
}

/// Focuses the control `step` places on from the focused one, wrapping around the ends.
fn cycle(root: &str, step: i8) {
    document::eval(&format!(
        "(() => {{ const root = document.getElementById('{root}'); if (!root) return; \
         const items = Array.from(root.querySelectorAll(\"{CONTROLS}\")).filter(e => !e.disabled); \
         const n = items.length; if (n === 0) return; \
         const at = items.indexOf(document.activeElement); const step = {step}; \
         const next = at < 0 ? (step > 0 ? 0 : n - 1) : (at + step + n) % n; \
         items[next].focus(); }})();"
    ));
}
