/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:50.173343
+ Revised: 	2026/12/15 15:46:09.623004
*/

//! The keyboard rules of the app's overlays (the confirm dialog, the leader picker sheet, the event's ⋮ menu): focus
//! moves into an overlay when it opens, Tab cycles within it, Escape closes it, and focus returns to what had it when it
//! closes. A screen reader and a keyboard user both need that, since a modal that leaves focus behind it can't be used.
//! The focus moves run as page script, as the page has no other way to reach the element's focus.

use std::rc::Rc;

use dioxus::prelude::*;

/// What an overlay's answer runs: a plain closure, not a [`Callback`]. A callback belongs to the component that made it
/// and panics once that component is gone, while an overlay can be answered after its asker's screen was redrawn; the
/// closure reads its screen's signals with `try_*`, so an answer that finds its screen gone does nothing.
#[derive(Clone)]
pub struct Action<A>(Rc<dyn Fn(A)>);

impl<A> Action<A> {
    /// An action that runs `run` with the answer.
    pub fn new(run: impl Fn(A) + 'static) -> Self {
        Self(Rc::new(run))
    }

    /// Runs the action with `answer`.
    pub fn run(&self, answer: A) {
        (self.0)(answer);
    }
}

impl<A> PartialEq for Action<A> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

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

/// Moves focus into the overlay `root` (its element id) when nothing inside it has focus: to its first control, or to
/// the overlay itself (`tabindex="-1"`) when it has none, so its keys still reach it. The element that had focus is
/// remembered, on a stack with the other open overlays' (each returns its own). A control that took focus on mount
/// keeps it.
pub fn focus_into(root: &str) {
    // a missing root (the overlay closed meanwhile) has nothing to focus; the script then does nothing
    document::eval(&format!(
        "(() => {{ const root = document.getElementById('{root}'); if (!root) return; \
         if (root.contains(document.activeElement)) return; \
         const stack = window.__timtapperReturnFocus || (window.__timtapperReturnFocus = []); \
         stack.push({{ root: '{root}', el: document.activeElement }}); \
         const first = Array.from(root.querySelectorAll(\"{CONTROLS}\")).find(e => !e.disabled); \
         (first || root).focus(); }})();"
    ));
}

/// Gives focus back to the element that had it before the overlay `root` opened (its entry is taken off the stack;
/// one that was removed meanwhile has nothing to focus, and the call does nothing).
pub fn restore_focus(root: &str) {
    document::eval(&format!(
        "(() => {{ const stack = window.__timtapperReturnFocus || []; \
         const at = stack.map(e => e.root).lastIndexOf('{root}'); if (at < 0) return; \
         const [entry] = stack.splice(at, 1); if (entry.el && entry.el.focus) entry.el.focus(); }})();"
    ));
}

/// Moves focus to the control with `test_id` (a control that takes the place of one just removed).
pub fn focus_test_id(test_id: &str) {
    document::eval(&format!(
        "document.querySelector('[data-testid=\"{test_id}\"]')?.focus();"
    ));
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
