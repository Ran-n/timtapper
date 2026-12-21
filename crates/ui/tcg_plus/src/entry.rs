/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.972047
+ Revised: 	2026/12/21 16:10:32.633829
*/

//! The entry point to "From TCG+" on the events list: a button, shown while a sign-in is saved.

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::port::port;

/// The "From TCG+" button; renders nothing without a port or a sign-in.
#[component]
pub fn TcgPlusEntry(on_open: Callback<()>) -> Element {
    let appearance = use_appearance();
    let Some(port) = port() else {
        return rsx! {};
    };
    if !port.signed_in() {
        return rsx! {};
    }
    rsx! {
        div { class: "buttons tcg-plus-entry",
            button { class: "tonal-button", "data-testid": "tcg-plus-entry", onclick: move |_| on_open.call(()),
                {appearance.tr("From TCG+")}
            }
        }
    }
}
