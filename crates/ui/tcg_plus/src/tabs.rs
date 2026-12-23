/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 05:00:00.000000
+ Revised: 	2026/12/23 07:41:44.342310
*/

//! The tabs of From TCG+: "Your events" (the player's own events and their import run) and "Upcoming" (the public
//! search, `upcoming_tab.rs`). The tab last open is saved, so the screen opens on it again.

use std::rc::Rc;

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::port::port;

/// The tab key of "Your events", as saved.
pub const MINE: &str = "mine";

/// The tab key of "Upcoming", as saved.
pub const UPCOMING: &str = "upcoming";

/// The two tabs. A click shows the tab and saves it.
#[component]
pub fn TabBar(tab: Signal<String>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let current = tab.read().clone();
    let save_mine = Rc::clone(&port);
    let save_upcoming = port;
    rsx! {
        // the app's segmented control (shared.css): the picked tab is `selected`
        div { class: "tcg-tabs segmented", role: "tablist",
            button {
                class: if current == MINE { "segment selected" } else { "segment" },
                role: "tab",
                "data-testid": "tcg-plus-tab-mine",
                "aria-selected": if current == MINE { "true" } else { "false" },
                onclick: move |_| {
                    save_mine.save_tab(MINE);
                    tab.set(MINE.to_owned());
                },
                {appearance.tr("Your events")}
            }
            button {
                class: if current == UPCOMING { "segment selected" } else { "segment" },
                role: "tab",
                "data-testid": "tcg-plus-tab-upcoming",
                "aria-selected": if current == UPCOMING { "true" } else { "false" },
                onclick: move |_| {
                    save_upcoming.save_tab(UPCOMING);
                    tab.set(UPCOMING.to_owned());
                },
                {appearance.tr("Upcoming")}
            }
        }
    }
}
