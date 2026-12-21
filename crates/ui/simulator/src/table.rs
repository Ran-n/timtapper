/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.866220
+ Revised: 	2026/12/21 15:20:58.431861
*/

//! Every record of as many rounds as the one asked about, best first, with the best and worst rank each can still
//! finish at (`finish`, the exact bounds); the one asked about is marked, and tapping another asks about it.

use dioxus::prelude::*;
use timtapper_i18n::{fill, ranks_label, simulated_top};
use timtapper_ui_shared::{Section, use_appearance};

use crate::finish::finish_of;
use crate::record::SimRecord;

/// The records of `record`'s rounds among `players`; a tap calls `on_pick` with that record.
#[component]
pub fn RecordTable(players: u32, record: SimRecord, on_pick: Callback<SimRecord>) -> Element {
    let appearance = use_appearance();
    let title = fill(
        &appearance.tr("Every record after {n} rounds"),
        &[("n", &record.rounds().to_string())],
    );
    rsx! {
        Section { title }
        div { class: "sim-table", "data-testid": "sim-table",
            for row in record.same_rounds() {
                if let Some(projection) = finish_of(players, row) {
                    button {
                        key: "{row.key()}",
                        class: if row == record { "sim-row selected" } else { "sim-row" },
                        "aria-current": if row == record { "true" } else { "false" },
                        "data-testid": "sim-row-{row.key()}",
                        onclick: move |_| on_pick.call(row),
                        span { class: "sim-row-record", "{row.key()}" }
                        span { class: "sim-row-top", {appearance.with_tr(|t| simulated_top(t, projection))} }
                        span { class: "sim-row-ranks", {appearance.with_tr(|t| ranks_label(t, projection))} }
                    }
                }
            }
        }
    }
}
