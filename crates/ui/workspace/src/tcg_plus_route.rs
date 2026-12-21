/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:21.788955
+ Revised: 	2026/12/21 18:53:02.987780
*/

//! Bandai TCG+'s place in the routes: the player's TCG+ events (opened from Events), with an imported event's screen
//! opened from it and Back returning to the list.

use dioxus::prelude::*;
use timtapper_ui_tcg_plus::TcgPlusScreen;

use crate::back::{BackFrom, BackHandler, Trail, back_arrow};
use crate::driver::DriverState;
use crate::routes::Route;

/// The "From TCG+" screen.
#[component]
pub fn TcgPlusRoute() -> Element {
    let trail = use_context::<Signal<Trail>>();
    let parent = Route::Events {};
    let on_open = Callback::new(|id: i64| {
        navigator().push(Route::Event { id });
    });
    rsx! {
        TcgPlusScreen { on_back: back_arrow(trail, parent.clone()), on_open }
        BackHandler { from: BackFrom::Page { parent } }
        DriverState {}
    }
}
