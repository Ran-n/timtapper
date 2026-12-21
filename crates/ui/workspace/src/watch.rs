/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.247366
+ Revised: 	2026/12/21 00:58:36.045748
*/

//! Every route change, however it came: a push or a replace from the app, and the browser's Back and Forward. The
//! router's own callbacks hear only the first kind (dioxus-router 0.7 runs them from its push, replace and go-back
//! calls, never on a popstate), so this layout over every route does the work instead, as the route changes. The
//! Back trail records the screen; the leader sheet, the confirm dialog and the full-screen logo close, since they belong to the screen
//! left (a Back press must not leave them open over the screen it returns to, where a pick would apply to the old
//! event).

use dioxus::prelude::*;
use timtapper_ui_shared::{use_confirmer, use_picker, use_showcase};

use crate::back::Trail;
use crate::routes::Route;

/// The layout over every screen: records each route it shows, and closes what was open on the screen before.
#[component]
pub fn RouteWatch() -> Element {
    let route = use_route::<Route>();
    let mut trail = use_context::<Signal<Trail>>();
    let picker = use_picker();
    let confirmer = use_confirmer();
    let showcase = use_showcase();
    // a route is recorded once it is on screen, the first one included (a direct load's screen is the Back trail's
    // first entry, so a later Back goes back rather than replacing)
    use_effect(use_reactive!(|route| {
        trail.write().visit(&route);
        picker.dismiss();
        confirmer.close();
        showcase.close();
    }));
    rsx! { Outlet::<Route> {} }
}
