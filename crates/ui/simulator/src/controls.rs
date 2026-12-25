/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/25 18:00:01.789520
*/

//! The rounds field: blank, it follows the rules' Swiss rounds for the field size (shown as the placeholder). A value is
//! kept, and one that can't be used is refused with a notice and the field shows what it held.

use dioxus::prelude::*;
use timtapper_prefs::SIMULATOR_ROUNDS;
use timtapper_ui_shared::{
    SettingsStore, not_whole_count, remember_setting, show_text_in_field, use_appearance, use_notifier, use_services,
};

use crate::fields::{Typed, rounds_typed};

/// The field the rounds are typed in.
const FIELD: &str = "[data-testid=\"sim-rounds\"]";

/// The rounds kept in `settings`: `None` when blank or not usable.
pub fn kept_rounds(settings: &dyn SettingsStore) -> Option<usize> {
    match rounds_typed(&settings.get(SIMULATOR_ROUNDS)?) {
        Typed::Set(rounds) => Some(rounds),
        Typed::Unset | Typed::Refused => None,
    }
}

/// The rounds typed (`rounds`; none follows `usual`, the rules' number for the field size).
#[component]
pub fn RoundsField(rounds: Signal<Option<usize>>, usual: Option<usize>) -> Element {
    let services = use_services();
    let appearance = use_appearance();
    let notifier = use_notifier();
    let shown = |held: Option<usize>| held.map(|n| n.to_string()).unwrap_or_default();
    let mut rounds = rounds;
    let typed = use_callback(move |text: String| {
        let next = match rounds_typed(&text) {
            Typed::Refused => {
                tracing::warn!("a number of rounds that is not usable was refused");
                notifier.error(appearance.with_tr(not_whole_count));
                show_text_in_field(FIELD, &shown(*rounds.peek()));
                return;
            }
            Typed::Unset => None,
            Typed::Set(value) => Some(value),
        };
        remember_setting(services.settings.as_ref(), SIMULATOR_ROUNDS, &shown(next));
        rounds.set(next);
    });
    rsx! {
        label { class: "field", "data-testid": "sim-rounds",
            span { class: "field-label", {appearance.tr("Swiss rounds")} }
            input { r#type: "text", inputmode: "numeric", value: shown(rounds()), placeholder: shown(usual),
                onchange: move |e| typed.call(e.value()) }
        }
    }
}
