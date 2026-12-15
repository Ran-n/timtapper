/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.840325
+ Revised: 	2026/12/15 18:37:02.368041
*/

//! The record's two steppers: wins and losses, each with a button for one fewer and one more, off where the
//! record can't go (below one round, past the most Swiss rounds).

use dioxus::prelude::*;
use timtapper_i18n::to_translate;
use timtapper_ui_shared::{IconView, icons, use_appearance};

use crate::record::{Side, SimRecord};

/// The wins and losses steppers for `record`; a step calls `on_change` with the new record.
#[component]
pub fn Steppers(record: SimRecord, on_change: Callback<SimRecord>) -> Element {
    rsx! {
        div { class: "sim-steppers",
            Stepper { record, side: Side::Wins, on_change }
            Stepper { record, side: Side::Losses, on_change }
        }
    }
}

#[component]
fn Stepper(record: SimRecord, side: Side, on_change: Callback<SimRecord>) -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let (key, label, fewer_label, more_label) = match side {
        Side::Wins => (
            "wins",
            to_translate("Wins"),
            to_translate("Fewer wins"),
            to_translate("More wins"),
        ),
        Side::Losses => (
            "losses",
            to_translate("Losses"),
            to_translate("Fewer losses"),
            to_translate("More losses"),
        ),
    };
    let (fewer, more) = (record.fewer(side), record.more(side));
    rsx! {
        div { class: "stepper", "data-testid": "sim-{key}", role: "group", "aria-label": tr(label),
            span { class: "field-label", {tr(label)} }
            // at its limit a button is dimmed, not disabled: a disabled button drops the focus a keyboard person is on
            button { "data-testid": "sim-{key}-fewer", "aria-label": tr(fewer_label), "aria-disabled": "{fewer.is_none()}",
                class: if fewer.is_none() { "at-limit" } else { "" },
                onclick: move |_| if let Some(next) = fewer { on_change.call(next) },
                IconView { icon: icons::REMOVE, size: 22.0 }
            }
            span { class: "stepper-value", "data-testid": "sim-{key}-value", "{record.count(side)}" }
            button { "data-testid": "sim-{key}-more", "aria-label": tr(more_label), "aria-disabled": "{more.is_none()}",
                class: if more.is_none() { "at-limit" } else { "" },
                onclick: move |_| if let Some(next) = more { on_change.call(next) },
                IconView { icon: icons::ADD, size: 22.0 }
            }
        }
    }
}
