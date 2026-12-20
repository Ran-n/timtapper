/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 21:00:00.000000
+ Revised: 	2026/12/20 02:24:05.563650
*/

//! The shell's watch on the app's background changes (the leader catalogue's daily check, the start's install): each
//! bump makes the shell redraw the readers from this scope, and a change that could not be kept is told here, where a
//! failed keep can reach the notifier. The app's own task runs in the root scope, where the shell's contexts can't be
//! found.

use dioxus::prelude::*;
use timtapper_ui_shared::{BackgroundChange, Reporter, tell_not_kept, use_services};

/// Redraws the readers after a background change, and tells a refusal once.
#[component]
pub fn ChangeWatch() -> Element {
    let services = use_services();
    let reporter = Reporter::here();
    let BackgroundChange { count, mut not_kept } = use_context::<BackgroundChange>();
    use_effect(move || {
        if count() > 0 {
            services.refresh();
        }
        // peeked, not read: the watch runs on the count alone, and a refusal is taken once it is told
        let pending = not_kept.peek().clone();
        if let Some(error) = pending {
            not_kept.set(None);
            tell_not_kept(reporter, &services.stale_notice, &error);
        }
    });
    rsx! {}
}
