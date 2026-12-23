/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:58.645419
+ Revised: 	2026/12/23 03:42:17.107605
*/

//! An event's place in the routes: its screen (`timtapper_ui_event`), and leaving an untouched new event for another
//! one drops it, as leaving it for a tab does.

use dioxus::prelude::*;
use timtapper_ui_event::EventPage;
use timtapper_ui_shared::{use_appearance, use_draft, use_notifier, use_services};

use crate::back::{BackFrom, BackHandler, Trail, back_arrow};
use crate::driver::DriverState;
use crate::routes::Route;
use crate::scroll::ScrollPlace;
use timtapper_ui_tcg_plus::LiveWatch;

/// The event screen for event `id`.
#[component]
pub fn EventRoute(id: i64) -> Element {
    let services = use_services();
    let draft = use_draft();
    let (notifier, appearance) = (use_notifier(), use_appearance());
    let trail = use_context::<Signal<Trail>>();
    let menu = use_signal(|| false);
    // the event a menu merge landed on: kept across the move to it, so its Undo shows until the person leaves
    let merged = use_signal(|| None::<i64>);
    use_effect(use_reactive!(|id| {
        if draft.id().is_some_and(|draft_id| draft_id != id) {
            draft.drop_if_untouched(&services, notifier, &appearance);
        }
    }));
    let parent = Route::Events {};
    rsx! {
        LiveWatch { key: "{id}", id }
        // a keyed list of one: another event is a new page (Dioxus compares keys only within a list), its state (the
        // rounds open) read afresh for it
        for shown in [id] {
            EventPage { key: "{shown}", id: shown, on_back: back_arrow(trail, parent.clone()), menu, merged }
        }
        BackHandler { from: BackFrom::Page { parent }, menu }
        ScrollPlace {}
        DriverState {}
    }
}
