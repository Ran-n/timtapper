/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:45:56.020297
+ Revised: 	2026/12/22 19:45:56.020297
*/

//! The "Remember my e-mail on this device" switch of the signed-in Settings section: off by default, it keeps the
//! e-mail the person typed on TCG+'s login page and fills it in at the next sign-in. The password is never kept.

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::port::{RememberEmail, port};

/// The switch, shown in the signed-in account card. Its state is the setting; a change keeps or forgets the e-mail at
/// once, and the section re-reads it through `version`.
#[component]
pub fn RememberSwitch(version: Signal<u64>) -> Element {
    let Some(port) = port() else {
        return rsx! {};
    };
    let appearance = use_appearance();
    let remembering = port.remember_email();
    let toggle = move |event: FormEvent| {
        let choice = if event.checked() {
            RememberEmail::On
        } else {
            RememberEmail::Off
        };
        port.set_remember_email(choice);
        let mut version = version;
        *version.write() += 1;
    };
    rsx! {
        label { class: "switch switch-row", "data-testid": "tcg-plus-remember-email",
            input { r#type: "checkbox", role: "switch", checked: remembering, onchange: toggle }
            span { class: "switch-track" }
            span { class: "switch-text",
                span { class: "switch-title", {appearance.tr("Remember my e-mail on this device")} }
                span { class: "caption", {appearance.tr("Only your e-mail is kept, in this device's secure store. Your password is never kept.")} }
            }
        }
    }
}
