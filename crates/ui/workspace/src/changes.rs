/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 21:00:00.000000
+ Revised: 	2026/12/15 20:21:19.894555
*/

//! The shell's watch on the app's background changes (the leader catalogue's daily check): each bump makes the shell
//! tell every reader, from this scope, so a database that can't be kept reaches the notifier. The app's own task runs
//! in the root scope, where the shell's contexts can't be found.

use dioxus::prelude::*;
use timtapper_ui_shared::{BackgroundChange, Reporter, use_services};

/// Tells every reader of a background change; a count of zero (nothing changed yet) does nothing.
#[component]
pub fn ChangeWatch() -> Element {
    let services = use_services();
    let reporter = Reporter::here();
    let BackgroundChange(count) = use_context::<BackgroundChange>();
    use_effect(move || {
        if count() > 0 {
            services.changed_reporting(reporter);
        }
    });
    rsx! {}
}
