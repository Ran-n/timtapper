/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:02:20.331749
+ Revised: 	2026/12/27 06:08:11.556281
*/

//! The event screen's live mark: while the event is followed (the root's follower checks it, see `follow.rs`), the
//! screen shows "Following live". The screen never checks by itself: opening it only wakes the root's follower (`Wake`),
//! which then checks its events again (at least `MIN_WAIT` apart), or reads the opened one again when its last read is a
//! day old, so there is never a second check at the same time.

use std::time::Duration;

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::follow::{Following, Wake};
use crate::port::port;

/// The pause between two live checks of a running event (the follower's).
pub const LIVE_EVERY: Duration = Duration::from_mins(3);

/// Shows that event `id` is followed live; renders nothing when it isn't (or no follower runs, as on the web).
#[component]
pub fn LiveWatch(id: i64) -> Element {
    let Some(_port) = port() else {
        return rsx! {};
    };
    // the screen opened: the follower checks its events now, not when its wait ends (up to `LIVE_EVERY`)
    use_hook(|| {
        if let Some(Wake(follower)) = try_consume_context::<Wake>() {
            follower.send(id);
        }
    });
    let appearance = use_appearance();
    let following = try_consume_context::<Following>().is_some_and(|following| following.0.read().contains(&id));
    if !following {
        return rsx! {};
    }
    rsx! {
        p { class: "following-live", "data-testid": "following-live", {appearance.tr("Following live")} }
    }
}
