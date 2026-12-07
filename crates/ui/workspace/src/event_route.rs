/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.645419
+ Revised: 	2026/12/06 18:11:23.610188
*/

//! An event's place in the routes: its screen (`timtapper_ui_event`), and leaving an untouched new event for another
//! one drops it, as leaving it for a tab does.

use dioxus::prelude::*;
use timtapper_ui_event::EventPage;
use timtapper_ui_shared::{use_draft, use_services};

use crate::back::{BackFrom, BackHandler};
use crate::driver::DriverState;
use crate::scroll::ScrollPlace;

/// The event screen for event `id`.
#[component]
pub fn EventRoute(id: i64) -> Element {
    let services = use_services();
    let draft = use_draft();
    use_effect(use_reactive!(|id| {
        if draft.id().is_some_and(|draft_id| draft_id != id) {
            draft.drop_if_untouched(&services);
        }
    }));
    rsx! {
        EventPage { id }
        BackHandler { from: BackFrom::Event }
        ScrollPlace {}
        DriverState {}
    }
}
