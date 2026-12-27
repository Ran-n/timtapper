/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 11:36:50.329650
+ Revised: 	2026/12/27 14:04:10.799752
*/

//! Tells the schedule when the app is shown again (a phone's app brought back, a window restored): the check that came
//! due while it was away is made at once, not when its timer next looks at the clock.

use dioxus::{core::spawn_forever, prelude::*};

use super::{Handle, schedule};

/// The page says each time it is shown again.
const SHOWN_SCRIPT: &str = "document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') dioxus.send(true);
});
await new Promise(() => {});";

/// Listens for as long as the app runs.
pub(super) fn watch(handle: Handle) {
    spawn_forever(async move {
        let mut page = document::eval(SHOWN_SCRIPT);
        while page.recv::<bool>().await.is_ok() {
            schedule::look_now(&handle);
        }
        tracing::warn!(target: "timtapper::update", "the page stopped saying when it is shown");
    });
}
