/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:28.047156
+ Revised: 	2026/12/05 22:20:28.047156
*/

//! The Stats tab's place in the routes.

use dioxus::prelude::*;
use timtapper_ui_stats::StatsTab;

/// The Stats tab.
#[component]
pub fn StatsRoute() -> Element {
    rsx! { StatsTab {} }
}
