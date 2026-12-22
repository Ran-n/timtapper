/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:20:28.047156
+ Revised: 	2026/12/22 19:33:15.762009
*/

//! The Stats tab's place in the routes.

use dioxus::prelude::*;
use timtapper_ui_stats::StatsTab;

use crate::routes::Route;

/// The Stats tab; a tap on one of a person's rounds opens its event.
#[component]
pub fn StatsRoute() -> Element {
    let on_open = Callback::new(|id: i64| {
        navigator().push(Route::Event { id });
    });
    rsx! { StatsTab { on_open } }
}
