/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 00:15:37.509901
+ Revised: 	2026/12/21 00:19:39.099205
*/

//! The app's logo full screen, opened by a double tap on Settings › About's: it grows in from nothing with a little
//! bounce and a soft glow, then the Champion cheers (`Logo`), his name rising under him, over the page's own background.
//! A tap on him cheers again; a tap anywhere else, the close button, Escape or Android's Back closes it. A component
//! opens it through [`Showcase`]; the shell shows it with [`ShowcaseView`], and it follows the keyboard rules of the
//! other overlays (`overlay.rs`).

use dioxus::prelude::*;

use crate::{
    Logo,
    icon::IconView,
    icons,
    overlay::{focus_into, handle_key, restore_focus},
    use_appearance,
};

/// The view's element id: its focus rules are named from it, and Android's Back looks for it (`ui/workspace`).
pub const SHOWCASE: &str = "showcase";

/// Shows the logo full screen. Provided once by the shell; read with [`use_showcase`].
#[derive(Clone, Copy, PartialEq)]
pub struct Showcase {
    open: Signal<bool>,
}

impl Showcase {
    /// A showcase with nothing shown.
    #[must_use]
    pub fn new() -> Self {
        Self {
            open: Signal::new(false),
        }
    }

    /// Shows the logo full screen.
    pub fn show(mut self) {
        self.open.set(true);
    }

    /// Closes the view; nothing happens when none is open.
    pub fn close(mut self) {
        if let Ok(mut open) = self.open.try_write() {
            *open = false;
        }
    }

    /// Whether the logo is shown full screen (for tests).
    #[cfg(feature = "test-hooks")]
    #[must_use]
    pub fn showing(&self) -> bool {
        *self.open.peek()
    }
}

impl Default for Showcase {
    fn default() -> Self {
        Self::new()
    }
}

/// The app's [`Showcase`].
///
/// # Panics
/// Outside the shell, which provides it.
#[must_use]
pub fn use_showcase() -> Showcase {
    use_context()
}

/// What is shown full screen, if anything.
#[component]
pub fn ShowcaseView() -> Element {
    let showcase = use_showcase();
    if !(showcase.open)() {
        return rsx! {};
    }
    rsx! { ShowcaseBody {} }
}

/// The page's own overflow: `hidden` while the view is open, so the page under it neither shows its scrollbar at the
/// view's edge nor moves under a wheel; empty to let it scroll again. Only these two literals are passed.
fn set_page_overflow(overflow: &'static str) {
    document::eval(&format!("document.documentElement.style.overflow = '{overflow}';"));
}

/// The view on screen, mounted only while it is open: focus moves in on mount and returns when it goes.
#[component]
fn ShowcaseBody() -> Element {
    let showcase = use_showcase();
    let appearance = use_appearance();
    use_hook(|| set_page_overflow("hidden"));
    use_drop(|| {
        set_page_overflow("");
        restore_focus(SHOWCASE);
    });
    rsx! {
        div {
            class: "showcase",
            id: SHOWCASE,
            role: "dialog",
            "aria-modal": "true",
            "aria-label": "Timtapper",
            "data-testid": "showcase",
            tabindex: "-1",
            onmounted: move |_| focus_into(SHOWCASE),
            onkeydown: move |e| handle_key(&e, SHOWCASE, || showcase.close()),
            // a tap anywhere closes it, the close button's included
            onclick: move |_| showcase.close(),
            button { class: "icon-button showcase-close", "aria-label": appearance.tr("Close"), "data-testid": "showcase-close",
                IconView { icon: icons::CLOSE, size: 24.0 }
            }
            div { class: "showcase-stage",
                div { class: "showcase-glow" }
                Logo { size: 320.0, cheering: true }
            }
            p { class: "showcase-name", "Timtapper" }
        }
    }
}
