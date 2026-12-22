/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:19.972047
+ Revised: 	2026/12/21 16:10:32.633829
*/

//! The entry point to "From TCG+": an image-only button in the Events top bar, shown while a sign-in is saved. It shows
//! the player's initial when the name is cached, and the cloud icon when it isn't.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_ui_shared::{IconView, icons, use_appearance};

use crate::account::{InitialBadge, initial_of};
use crate::port::port;

/// The "From TCG+" icon button; renders nothing without a port or a sign-in.
#[component]
pub fn TcgPlusEntry(on_open: Callback<()>) -> Element {
    let appearance = use_appearance();
    let Some(port) = port() else {
        return rsx! {};
    };
    if !port.signed_in() {
        return rsx! {};
    }
    let name = port.account().and_then(|account| account.name);
    let initial = name.as_deref().and_then(initial_of);
    let label = match &name {
        Some(name) => appearance.with_tr(|tr| fill(&tr("From TCG+ · {name}"), &[("name", name)])),
        None => appearance.tr("From TCG+"),
    };
    rsx! {
        button { class: "icon-button tcg-plus-entry", "data-testid": "tcg-plus-entry", "aria-label": "{label}", title: "{label}",
            onclick: move |_| on_open.call(()),
            if let Some(initial) = initial {
                InitialBadge { initial, variant: "bar" }
            } else {
                IconView { icon: icons::CLOUD_DOWNLOAD }
            }
        }
    }
}
