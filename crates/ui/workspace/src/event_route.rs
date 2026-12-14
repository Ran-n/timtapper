/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.645419
+ Revised: 	2026/12/14 20:53:28.653259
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
        // a keyed list of one: another event is a new page (Dioxus compares keys only within a list), its state (the
        // rounds open) read afresh for it
        for shown in [id] {
            EventPage { key: "{shown}", id: shown }
        }
        BackHandler { from: BackFrom::Event }
        ScrollPlace {}
        DriverState {}
    }
}
