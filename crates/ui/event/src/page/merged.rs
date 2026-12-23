/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 03:42:16.321653
+ Revised: 	2026/12/23 03:42:18.015469
*/

//! The landing of a merge made from an event's ⋮ menu (item 58). The merged copy is gone, so the screen moves to the
//! hand-made event it went into (which keeps its id), and offers the Undo there until the person leaves. The route
//! keeps the marker (`merged`) across that move; this file owns only the move and the bar.

use dioxus::{
    prelude::*,
    router::{NavigationTarget, Navigator},
};
use timtapper_ui_tcg_plus::UndoCopyMerge;

/// The panel's answer: closes the panel, marks `event` as the merge's landing, and moves to that event's screen. The
/// navigator is taken on the page's own scope, since the merge's answer arrives outside the router.
pub(super) fn landed_on(merging: Signal<bool>, merged: Signal<Option<i64>>, leave: Navigator) -> Callback<i64> {
    Callback::new(move |event: i64| {
        let (mut merging, mut merged) = (merging, merged);
        merging.set(false);
        merged.set(Some(event));
        // named as a screen of the app, as `ask_delete` does: a bare path would be looked up in the dialog's scope
        leave.replace(NavigationTarget::Internal(format!("/event/{event}")));
    })
}

/// The inline Undo of a merge that landed on this screen; it goes once the merge is undone.
#[component]
pub(super) fn UndoMergeBar(merged: Signal<Option<i64>>) -> Element {
    rsx! {
        UndoCopyMerge { on_undone: Callback::new(move |()| {
            let mut merged = merged;
            merged.set(None);
        }) }
    }
}
