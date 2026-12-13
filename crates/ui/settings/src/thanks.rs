/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.368595
+ Revised: 	2026/12/13 20:42:42.368595
*/

//! Settings › Thanks (the global About standard's Thanks section): what the app uses that isn't Breren's, each with
//! its licence read in place: the Poppins font, Material Icons, the bye's jester (Fluent Emoji), the Rust libraries,
//! the card art the leader portraits are cut from, and the leader data from optcgapi.com; and the fan-made notice.

use dioxus::prelude::*;
use timtapper_ui_shared::{Section, use_appearance};

use crate::licence_text::LicenceText;

const POPPINS: Asset = asset!("/assets/licences/poppins-ofl.txt");
const MATERIAL: Asset = asset!("/assets/licences/material-icons-license.txt");
const FLUENT: Asset = asset!("/assets/licences/fluent-emoji-license.txt");
const CRATES: Asset = asset!("/assets/licences/rust-crates.html");

/// The Thanks section.
#[component]
pub fn Thanks() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        Section { title: tr("Thanks") }
        div { class: "card about", "data-testid": "thanks",
            LicenceText { title: tr("Poppins font: SIL Open Font License 1.1"), url: POPPINS.to_string(), testid: "licence-poppins" }
            LicenceText { title: tr("Material Icons: Creative Commons Attribution 4.0"), url: MATERIAL.to_string(), testid: "licence-icons" }
            LicenceText { title: tr("Bye jester: Microsoft's Fluent Emoji, MIT License"), url: FLUENT.to_string(), testid: "licence-jester" }
            LicenceText { title: tr("Rust libraries the app is built with"), url: CRATES.to_string(), html: true, testid: "licence-crates" }
            p { class: "text muted", {tr("Leader portraits are small crops of the official card art, which belongs to its owners.")} }
            p { class: "text muted",
                {tr("Fan-made tracker. Not affiliated with or endorsed by Bandai, Eiichiro Oda or Shueisha. Leader data from optcgapi.com.")}
            }
        }
    }
}
