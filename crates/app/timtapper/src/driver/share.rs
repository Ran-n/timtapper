/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:33.131539
+ Revised: 	2026/12/05 21:44:33.131539
*/

//! The share command: `TIMTAPPER_DRIVER_SHARE_EVENT=<id>` with `TIMTAPPER_DRIVER_SHARE_TO=<file.png>` draws that
//! event's card once the app is ready, as the Share button does (leaders and portraits looked up as in a real
//! share), and writes it to the file instead of handing it to the share sheet.

use timtapper_events::EventStore;
use timtapper_i18n::Lang;
use timtapper_storage::SharedStore;

/// Writes the asked-for card, if a card was asked for.
pub fn run(store: &SharedStore, lang: Lang) {
    let (Ok(id), Ok(target)) = (
        std::env::var("TIMTAPPER_DRIVER_SHARE_EVENT"),
        std::env::var("TIMTAPPER_DRIVER_SHARE_TO"),
    ) else {
        return;
    };
    let Some(event) = id.parse::<i64>().ok().and_then(|id| store.event(id).ok()) else {
        tracing::error!(%id, "driver: no such event to share");
        return;
    };
    let store = store.clone();
    dioxus::prelude::spawn(async move {
        match crate::cards::event_png(&store, &event, lang).await {
            Ok(png) => match std::fs::write(&target, &png) {
                Ok(()) => tracing::info!(%target, bytes = png.len(), "driver: card written"),
                Err(e) => tracing::error!(%target, error = %e, "driver: card not written"),
            },
            Err(e) => tracing::error!(error = %e, "driver: card not drawn"),
        }
    });
}
