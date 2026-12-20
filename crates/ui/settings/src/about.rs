/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 23:26:58.099146
+ Revised: 	2026/12/20 12:27:08.114409
*/

//! Settings › About (the global About standard), the app and its author first: the app's mark and name, its version and
//! which build it is, the author and what the app does; Breren with its logo, linking breren.com; the `PayBack`
//! License, read in place; the links to the source, the releases, the changelog, where to report a problem and
//! Credits; and, last and small, the fan-made notice. The card fits the window without scrolling. What isn't Breren's (the fonts, icons, the jester, the libraries, the card art and leader data) is on the Credits page that
//! link opens (`credits.rs`).

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_ui_shared::{Build, Logo, Section, use_app_facts, use_appearance};

use crate::licence_text::LicenceText;

/// Breren's logo, as the company ships it (colours by the system's scheme), kept for the byte-for-byte check.
pub const BREREN_LOGO_ORIGINAL: &str = include_str!("../assets/breren-logo.svg");
const LOGO_LIGHT: Asset = asset!("/assets/breren-logo-light.svg");
const LOGO_DARK: Asset = asset!("/assets/breren-logo-dark.svg");

const PAYBACK: Asset = asset!("/assets/licences/payback-license.txt");

const AUTHOR: &str = "Ran#";
const EMAIL: &str = "ran.hash@proton.me";
const REPOSITORY: &str = "https://github.com/Ran-n/timtapper";

/// The About section.
#[component]
pub fn About() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    let facts = use_app_facts();
    let build = build_line(&facts.build, tr);
    let version = fill(&tr("Version {version}"), &[("version", facts.version)]);
    rsx! {
        Section { title: tr("About") }
        div { class: "card about", "data-testid": "about",
            div { class: "about-head",
                Logo { size: 48.0 }
                div {
                    p { class: "about-name", "Timtapper" }
                    p { class: "text small", "data-testid": "about-version", "{version} · {build}" }
                    p { class: "text small about-author", "data-testid": "about-author",
                        {fill(&tr("By {author}"), &[("author", AUTHOR)])}
                        " "
                        a { href: "mailto:{EMAIL}", "{EMAIL}" }
                    }
                }
            }
            p { class: "text", {tr("Match tracker for the One Piece Trading Card Game.")} }
            a { class: "about-company", href: "https://breren.com", target: "_blank", rel: "noopener",
                "data-testid": "about-breren",
                img { class: "brand-logo on-light", src: LOGO_LIGHT, width: "48", height: "48", alt: "" }
                img { class: "brand-logo on-dark", src: LOGO_DARK, width: "48", height: "48", alt: "" }
                span { {tr("Made by Breren")} }
            }
            p { class: "text", {fill(&tr("Licence: {licence}"), &[("licence", "PayBack License v2.0")])} }
            LicenceText { title: tr("Read the licence"), url: PAYBACK.to_string(), testid: "licence-app" }
            AboutLinks {}
            p { class: "text about-notice", "data-testid": "about-fan-made",
                {tr("Fan-made tracker. Not affiliated with or endorsed by Bandai, Eiichiro Oda or Shueisha.")}
            }
        }
    }
}

/// The project's links, and Credits (what isn't Breren's, on its own page in the app: credits.rs).
#[component]
fn AboutLinks() -> Element {
    let appearance = use_appearance();
    let tr = |s: &str| appearance.tr(s);
    rsx! {
        nav { class: "about-links",
            a { href: REPOSITORY, target: "_blank", rel: "noopener", {tr("Source code")} }
            a { href: "{REPOSITORY}/releases", target: "_blank", rel: "noopener", {tr("Releases")} }
            a { href: "{REPOSITORY}/blob/main/CHANGELOG.md", target: "_blank", rel: "noopener", {tr("Changelog")} }
            a { href: "{REPOSITORY}/blob/main/CONTRIBUTING.md#reporting-bugs", target: "_blank", rel: "noopener",
                {tr("Report a problem")} }
            // what isn't Breren's, on its own page (credits.rs), as apps keep it off their settings
            button { class: "link-button", "data-testid": "about-credits",
                onclick: move |_| { navigator().push(crate::CREDITS_PATH); },
                {tr("Credits")}
            }
        }
    }
}

/// Which build a copy is, as About says it: "Windows `x86_64` release", or "Built from source".
#[must_use]
pub fn build_line(build: &Build, tr: impl Fn(&str) -> String) -> String {
    match build.platform() {
        Some(platform) => fill(&tr("{platform} release"), &[("platform", &platform)]),
        None => tr("Built from source"),
    }
}
