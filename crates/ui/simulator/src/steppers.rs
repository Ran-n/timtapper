/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.840325
+ Revised: 	2026/12/25 18:00:02.320770
*/

//! The record's two steppers: wins and losses, off where the record can't go (below one round, past the event's rounds).

use dioxus::prelude::*;
use timtapper_ui_shared::{Stepper, use_appearance};

use crate::record::{Side, SimRecord};

/// The wins and losses steppers for `record` in an event of `rounds` rounds; a step calls `on_change` with the new
/// record.
#[component]
pub fn Steppers(record: SimRecord, rounds: usize, on_change: Callback<SimRecord>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let step = |to: Option<SimRecord>| to.map(|next| Callback::new(move |()| on_change.call(next)));
    let more = |side| step(record.more(side).filter(|next| next.rounds() <= rounds));
    rsx! {
        div { class: "sim-steppers",
            Stepper { label: tr("Wins"), value: record.wins, fewer_label: tr("Fewer wins"), more_label: tr("More wins"),
                fewer: step(record.fewer(Side::Wins)), more: more(Side::Wins), testid: "sim-wins" }
            Stepper { label: tr("Losses"), value: record.losses, fewer_label: tr("Fewer losses"),
                more_label: tr("More losses"), fewer: step(record.fewer(Side::Losses)), more: more(Side::Losses),
                testid: "sim-losses" }
        }
    }
}
