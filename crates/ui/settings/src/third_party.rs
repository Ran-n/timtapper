/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.368595
+ Revised: 	2026/12/20 17:52:56.746872
*/

//! What the app uses that isn't Breren's, at the bottom of About's "Read the licence" and seen only once that is
//! opened: the Poppins font, Material Icons, the bye's jester (Fluent Emoji) and the Rust libraries, each with the
//! licence text that has to ship with it, the card art the leader portraits are cut from, and the leader data's source.

use dioxus::prelude::*;
use timtapper_ui_shared::use_appearance;

use crate::licence_text::{LicenceBody, LicenceText};

const POPPINS: Asset = asset!("/assets/licences/poppins-ofl.txt");
const MATERIAL: Asset = asset!("/assets/licences/material-icons-license.txt");
const FLUENT: Asset = asset!("/assets/licences/fluent-emoji-license.txt");
const CRATES: Asset = asset!("/assets/licences/rust-crates.html");

/// The third-party licences, each read in place, and the two notices.
#[component]
pub(crate) fn ThirdParty() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        div { class: "third-party", "data-testid": "third-party",
            p { class: "text muted", {tr("Third-party licences")} }
            LicenceText { title: tr("Poppins font: SIL Open Font License 1.1"), url: POPPINS.to_string(), testid: "licence-poppins" }
            LicenceText { title: tr("Material Icons: Apache License 2.0"), url: MATERIAL.to_string(), testid: "licence-icons" }
            LicenceText { title: tr("Bye jester: Microsoft's Fluent Emoji, MIT License"), url: FLUENT.to_string(), testid: "licence-jester" }
            LicenceText { title: tr("Rust libraries the app is built with"), url: CRATES.to_string(), body: LicenceBody::Html, testid: "licence-crates" }
            p { class: "text muted", {tr("Leader portraits are small crops of the official card art, which belongs to its owners.")} }
            p { class: "text muted", {tr("Leader data from optcgapi.com.")} }
        }
    }
}
