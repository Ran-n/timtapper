/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 20:42:42.368595
+ Revised: 	2026/12/20 00:16:58.897690
*/

//! The Credits page (the global About standard's credits, kept off the Settings tab as apps do: Android's "Open
//! source licenses", iOS's Acknowledgements), opened from the small Credits link in Settings › About: what the app
//! uses that isn't Breren's, each with its licence read in place: the Poppins font, Material Icons, the bye's jester
//! (Fluent Emoji), the Rust libraries, the card art the leader portraits are cut from, and the leader data from
//! optcgapi.com. The fan-made notice stays in About, where it is seen.

use dioxus::prelude::*;
use timtapper_ui_shared::{BackBar, StaleBanner, UpdateBanner, use_appearance};

use crate::{
    SETTINGS_CSS,
    licence_text::{LicenceBody, LicenceText},
};

/// The Credits page's path; the workspace's route for it is pinned to it by its test.
pub const CREDITS_PATH: &str = "/credits";

const POPPINS: Asset = asset!("/assets/licences/poppins-ofl.txt");
const MATERIAL: Asset = asset!("/assets/licences/material-icons-license.txt");
const FLUENT: Asset = asset!("/assets/licences/fluent-emoji-license.txt");
const CRATES: Asset = asset!("/assets/licences/rust-crates.html");

/// The Credits page, above the Settings tab: a back arrow and the credits. `on_back` is the arrow's action: the
/// workspace's, which knows the screen before this one (a page opened from its address has none).
#[component]
pub fn CreditsPage(on_back: Callback<()>) -> Element {
    let appearance = use_appearance();
    rsx! {
        document::Stylesheet { href: SETTINGS_CSS }
        // the update banner and the title stay on top as the page scrolls, as on every screen
        div { class: "top-area",
            UpdateBanner {}
            StaleBanner {}
            BackBar { title: appearance.tr("Credits"), on_back, children: rsx! {} }
        }
        main { class: "screen", Credits {} }
    }
}

/// The credits themselves.
#[component]
pub fn Credits() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        div { class: "card about", "data-testid": "credits",
            LicenceText { title: tr("Poppins font: SIL Open Font License 1.1"), url: POPPINS.to_string(), testid: "licence-poppins" }
            LicenceText { title: tr("Material Icons: Apache License 2.0"), url: MATERIAL.to_string(), testid: "licence-icons" }
            LicenceText { title: tr("Bye jester: Microsoft's Fluent Emoji, MIT License"), url: FLUENT.to_string(), testid: "licence-jester" }
            LicenceText { title: tr("Rust libraries the app is built with"), url: CRATES.to_string(), body: LicenceBody::Html, testid: "licence-crates" }
            p { class: "text muted", {tr("Leader portraits are small crops of the official card art, which belongs to its owners.")} }
            p { class: "text muted", {tr("Leader data from optcgapi.com.")} }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use timtapper_events::StoreError;
    use timtapper_ui_shared::{
        test_support::{Harness, Setup, render},
        use_services,
    };

    use super::CreditsPage;

    /// The Credits page of a tab that has just stopped saving.
    #[component]
    fn StaleCredits() -> Element {
        let services = use_services();
        use_hook(move || services.met(&StoreError::Stale));
        rsx! { CreditsPage { on_back: Callback::new(|()| {}) } }
    }

    #[test]
    fn a_stale_tab_on_the_credits_page_shows_the_stale_banner() {
        let html = render(|| rsx! { Harness { setup: Setup::new(), StaleCredits {} } });
        assert!(html.contains("data-testid=\"stale-banner\""), "{html}");
    }
}
