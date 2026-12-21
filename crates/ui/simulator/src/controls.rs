/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:00:00.000000
+ Revised: 	2026/12/21 14:20:55.739530
*/

//! The simulator's three optional fields: the Swiss rounds, the top cut (`0` for none) and the target rank. A blank
//! field follows the table (shown as the placeholder); a value is kept, and one that can't be used is refused with a
//! notice and the field shows what it held.

#![expect(
    clippy::option_option,
    reason = "a cut is three states: the table's (blank), no cut (0), or a size"
)]

use dioxus::prelude::*;
use timtapper_i18n::Translate;
use timtapper_prefs::{SIMULATOR_CUT, SIMULATOR_ROUNDS, SIMULATOR_TARGET};
use timtapper_ui_shared::{
    SettingsStore, not_whole_count, remember_setting, show_text_in_field, use_appearance, use_notifier, use_services,
};

use crate::fields::{Typed, cut_typed, rounds_typed, shown, target_typed};

/// The values a blank field follows: the table's rounds and cut for the field size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Defaults {
    /// The table's Swiss rounds.
    pub rounds: Option<usize>,
    /// The table's top cut.
    pub cut: Option<u32>,
}

/// The kept value of one field: what it reads as typed and how it is kept and shown.
#[derive(Clone, Copy)]
struct Spec<T: 'static> {
    key: &'static str,
    selector: &'static str,
    read: fn(&str) -> Typed<T>,
    write: fn(Option<T>) -> String,
    refusal: fn(Translate<'_>) -> String,
}

/// The rounds field.
const ROUNDS: Spec<usize> = Spec {
    key: SIMULATOR_ROUNDS,
    selector: "[data-testid=\"sim-rounds\"]",
    read: rounds_typed,
    write: shown,
    refusal: not_whole_count,
};

/// The top cut field: `0` keeps "no cut".
const CUT: Spec<Option<u32>> = Spec {
    key: SIMULATOR_CUT,
    selector: "[data-testid=\"sim-cut\"]",
    read: cut_typed,
    write: |cut| shown(cut.map(|c| c.unwrap_or(0))),
    refusal: cut_refusal,
};

/// The target field.
const TARGET: Spec<u32> = Spec {
    key: SIMULATOR_TARGET,
    selector: "[data-testid=\"sim-target\"]",
    read: target_typed,
    write: shown,
    refusal: not_whole_count,
};

/// The notice for a top cut that can't be used.
fn cut_refusal(tr: Translate<'_>) -> String {
    tr("Not saved: the top cut is 0 for none, or a power of two")
}

/// The kept value of `spec` in `settings`: `None` when blank or not usable.
pub fn kept<T: Copy + 'static>(settings: &dyn SettingsStore, spec_key: &str, read: fn(&str) -> Typed<T>) -> Option<T> {
    match read(&settings.get(spec_key)?) {
        Typed::Set(value) => Some(value),
        Typed::Unset | Typed::Refused => None,
    }
}

/// The callback that types `spec`'s field: keeps a usable value (or blank), and refuses the rest.
fn use_field<T: Copy + 'static>(held: Signal<Option<T>>, spec: Spec<T>) -> Callback<String> {
    let services = use_services();
    let appearance = use_appearance();
    let notifier = use_notifier();
    use_callback(move |text: String| match (spec.read)(&text) {
        Typed::Refused => {
            tracing::warn!("a simulator field value that is not usable was refused");
            notifier.error(appearance.with_tr(spec.refusal));
            show_text_in_field(spec.selector, &(spec.write)(*held.peek()));
        }
        Typed::Unset => store(&services.settings, &spec, held, None),
        Typed::Set(value) => store(&services.settings, &spec, held, Some(value)),
    })
}

/// Keeps `value` for `spec` and shows it.
fn store<T: Copy + 'static>(
    settings: &std::rc::Rc<dyn SettingsStore>,
    spec: &Spec<T>,
    mut held: Signal<Option<T>>,
    value: Option<T>,
) {
    remember_setting(settings.as_ref(), spec.key, &(spec.write)(value));
    held.set(value);
}

/// The three fields, each a text field with a numeric keyboard and the table's value as its placeholder.
#[component]
pub fn Limits(
    rounds: Signal<Option<usize>>,
    cut: Signal<Option<Option<u32>>>,
    target: Signal<Option<u32>>,
    defaults: Defaults,
) -> Element {
    let appearance = use_appearance();
    let on_rounds = use_field(rounds, ROUNDS);
    let on_cut = use_field(cut, CUT);
    let on_target = use_field(target, TARGET);
    let rounds_text = (ROUNDS.write)(rounds());
    let cut_text = (CUT.write)(cut());
    rsx! {
        div { class: "sim-limits",
            label { class: "field", "data-testid": "sim-rounds",
                span { class: "field-label", {appearance.with_tr(|t| t("Rounds"))} }
                input { r#type: "text", inputmode: "numeric", value: "{rounds_text}",
                    placeholder: defaults.rounds.map(|r| r.to_string()).unwrap_or_default(),
                    onchange: move |e| on_rounds.call(e.value()) }
            }
            label { class: "field", "data-testid": "sim-cut",
                span { class: "field-label", {appearance.with_tr(|t| t("Top cut"))} }
                input { r#type: "text", inputmode: "numeric", value: "{cut_text}",
                    placeholder: defaults.cut.map_or_else(|| "0".into(), |c| c.to_string()),
                    onchange: move |e| on_cut.call(e.value()) }
            }
            label { class: "field", "data-testid": "sim-target",
                span { class: "field-label", {appearance.with_tr(|t| t("Target"))} }
                input { r#type: "text", inputmode: "numeric", value: "{(TARGET.write)(target())}",
                    onchange: move |e| on_target.call(e.value()) }
            }
        }
    }
}
