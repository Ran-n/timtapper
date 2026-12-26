/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 00:31:56.140430
+ Revised: 	2026/12/26 02:25:13.553767
*/

//! "Refresh" for a stored TCG+ event, of today or past: read again from TCG+, keeping what the person changed.

use std::rc::Rc;

use dioxus::{core::spawn_forever, prelude::*};
use timtapper_ui_shared::{InFlight, use_appearance, use_notifier, use_services};

use crate::port::{TcgPlusPort, port};

/// The button that refreshes event `event_id`, on its page and on its row of the list; nothing where TCG+ can't be read.
/// It says when the event is up to date, or why it isn't; a tap while it reads does nothing.
#[component]
pub fn RefreshEvent(event_id: i64) -> Element {
    let appearance = use_appearance();
    let notifier = use_notifier();
    let services = use_services();
    let flag = use_signal(|| false);
    let busy = InFlight::new(flag);
    let Some(port) = port() else {
        return rsx! {};
    };
    let refresh = move |_| {
        let Some(claim) = busy.claim() else {
            return;
        };
        let port: Rc<dyn TcgPlusPort> = Rc::clone(&port);
        let services = services.clone();
        spawn_forever(async move {
            let _claim = claim;
            match port.refresh(event_id).await {
                Ok(()) => {
                    services.refresh();
                    notifier.info(appearance.tr("Updated from TCG+"));
                }
                Err(reason) => {
                    tracing::warn!(?reason, "TCG+ event not refreshed");
                    notifier.error(appearance.with_tr(|tr| reason.label(tr)));
                }
            }
        });
    };
    rsx! {
        button { class: if flag() { "tonal-button at-limit" } else { "tonal-button" }, "data-testid": "tcg-plus-refresh",
            "aria-disabled": "{flag()}", onclick: refresh,
            {appearance.tr("Refresh")}
        }
    }
}
