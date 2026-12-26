/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:12:42.140665
+ Revised: 	2026/12/26 02:25:15.641331
*/

//! A count changed by one at a time: its label, a button for one fewer and one for one more, and the count between.

use dioxus::prelude::*;

use crate::{IconView, icons};

/// The stepper of `value`. A direction the count can't go in has no callback: its button is dimmed, not disabled, since a
/// disabled button drops the focus a keyboard person is on. `testid` names the group; its parts add `-fewer`, `-value`
/// and `-more`.
#[component]
pub fn Stepper(
    label: String,
    value: usize,
    fewer_label: String,
    more_label: String,
    fewer: Option<Callback<()>>,
    more: Option<Callback<()>>,
    testid: String,
) -> Element {
    rsx! {
        div { class: "stepper", "data-testid": "{testid}", role: "group", "aria-label": "{label}",
            span { class: "field-label", "{label}" }
            button { "data-testid": "{testid}-fewer", "aria-label": "{fewer_label}", "aria-disabled": "{fewer.is_none()}",
                class: if fewer.is_none() { "at-limit" } else { "" },
                onclick: move |_| if let Some(step) = fewer { step.call(()) },
                IconView { icon: icons::REMOVE, size: 22.0 }
            }
            span { class: "stepper-value", "aria-live": "polite", "data-testid": "{testid}-value", "{value}" }
            button { "data-testid": "{testid}-more", "aria-label": "{more_label}", "aria-disabled": "{more.is_none()}",
                class: if more.is_none() { "at-limit" } else { "" },
                onclick: move |_| if let Some(step) = more { step.call(()) },
                IconView { icon: icons::ADD, size: 22.0 }
            }
        }
    }
}
