/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:45.100758
+ Revised: 	2026/12/05 22:59:10.422979
*/

//! An icon on screen: its glyph in the bundled Material Icons font (the `.icon` class of the app's stylesheet sets
//! the font), at a size in pixels and in the current text colour unless given one.

use dioxus::prelude::*;

use crate::icons;

/// Draws `icon` at `size` px; `color` is a CSS colour (a palette variable such as `var(--primary)`), or the text
/// colour around it when empty. Decorative: screen readers skip it, so a meaningful icon needs a label beside it.
#[component]
pub fn IconView(icon: icons::Icon, #[props(default = 24.0)] size: f64, #[props(default)] color: String) -> Element {
    // per-property style attributes: Dioxus would keep an old colour a changed `style` string no longer names
    let colour = (!color.is_empty()).then_some(color);
    rsx! {
        span {
            class: "icon",
            "aria-hidden": "true",
            font_size: "{size}px",
            color: colour,
            "{icon.0}"
        }
    }
}
