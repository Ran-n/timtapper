/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:20:00.000000
+ Revised: 	2026/12/25 00:04:28.700530
*/

//! The "On track for" line of a running event's header: the best and worst rank the record can still reach (`on_track`),
//! read from the latest standings table when TCG+ gave one.

use dioxus::prelude::*;
use timtapper_events::Event;
use timtapper_i18n::projection_label;
use timtapper_ui_shared::{use_appearance, use_services};

use crate::{on_track::on_track, standings_read::latest_table};

/// While the event is played, which top the record can still reach: the exact best and worst rank, read from the
/// latest standings table when TCG+ gave one (see `on_track`).
#[component]
pub fn Projection(event: Event) -> Element {
    let appearance = use_appearance();
    let services = use_services();
    let latest = services.read(|store| latest_table(store, event.id, event.rounds.len()));
    let latest = match latest {
        Ok(latest) => latest,
        Err(error) => {
            tracing::warn!(%error, "standings unreadable: no projection is shown");
            return rsx! {};
        }
    };
    let table = latest.as_ref().map(|(round, rows)| (*round, rows.as_slice()));
    let Some(projection) = on_track(&event, table) else {
        return rsx! {};
    };
    rsx! {
        p { class: "text muted projection", "data-testid": "projection",
            {appearance.with_tr(|t| projection_label(t, projection))}
        }
    }
}
