/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.430594
+ Revised: 	2026/12/15 15:01:56.672631
*/

//! The plain building blocks every screen lays out with (the Python app's (1.5.0) `ui/widgets.py`): the card surface,
//! captions, section titles, big numbers, stat tiles and the empty-screen placeholder. Their look is `shared.css`.

use dioxus::prelude::*;

use crate::{IconView, icons::Icon};

/// Whether a key presses a control the way a click does: Enter, or Space (a keyboard user expects it to press).
#[must_use]
pub fn activates(key: &Key) -> bool {
    matches!(key, Key::Enter) || matches!(key, Key::Character(c) if c == " ")
}

/// What a card's press hands its handler: a click and a key press are the same press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pressed;

/// The app's surface: a filled, hairline-bordered rounded panel. Pressable when `onclick` is given: then it is a
/// button to the keyboard and to a screen reader too (focusable; Enter or Space presses it).
#[component]
pub fn Card(
    children: Element,
    #[props(default)] class: String,
    #[props(default)] testid: String,
    onclick: Option<EventHandler<Pressed>>,
) -> Element {
    let pressable = onclick.is_some();
    let press = move || {
        if let Some(handler) = onclick {
            handler.call(Pressed);
        }
    };
    rsx! {
        div {
            class: if pressable { "card pressable {class}" } else { "card {class}" },
            role: if pressable { "button" },
            tabindex: if pressable { "0" },
            "data-testid": "{testid}",
            onclick: move |_| press(),
            onkeydown: move |e| {
                if pressable && activates(&e.key()) {
                    e.prevent_default();
                    press();
                }
            },
            {children}
        }
    }
}

/// A small muted label above a value.
#[component]
pub fn Caption(text: String) -> Element {
    rsx! { span { class: "caption", "{text}" } }
}

/// A section title: small capitals in the primary accent.
#[component]
pub fn Section(title: String) -> Element {
    rsx! { h2 { class: "section", "{title}" } }
}

/// A large figure (a record, a win rate), optionally in `color`.
#[component]
pub fn BigNumber(value: String, #[props(default)] color: String, #[props(default = 28.0)] size: f64) -> Element {
    let colour = (!color.is_empty()).then_some(color);
    rsx! { span { class: "big-number", font_size: "{size}px", color: colour, "{value}" } }
}

/// A caption over a value, in a card that shares its row with the other tiles.
#[component]
pub fn StatTile(label: String, children: Element) -> Element {
    rsx! {
        Card { class: "stat-tile",
            Caption { text: label }
            {children}
        }
    }
}

/// What an empty screen shows: an icon on a tinted disc (or, without one, the children: the logo), a title and a line of help.
#[component]
pub fn EmptyState(icon: Option<Icon>, title: String, body: String, children: Element) -> Element {
    rsx! {
        div { class: "empty-state",
            if let Some(icon) = icon {
                div { class: "empty-disc", IconView { icon, size: 44.0, color: "var(--primary)" } }
            } else {
                {children}
            }
            p { class: "empty-title", "{title}" }
            p { class: "empty-body", "{body}" }
        }
    }
}
