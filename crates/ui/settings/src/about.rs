/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 23:26:58.099146
+ Revised: 	2026/12/07 23:28:34.561205
*/

//! Settings › About (the global About standard): the app's mark, name and line; its version and which build it is;
//! the author; Breren with its logo, linking breren.com; the `PayBack` License and the bundled third-party licences,
//! each read in place; the links to the source, the releases, the changelog and where to report a problem; and the
//! fan-made disclaimer. Every licence text is an asset fetched when its section first opens
//! (`packaging/licences.py` writes them), so none weighs on the start.

use dioxus::prelude::*;
use timtapper_i18n::fill;
use timtapper_ui_shared::{Build, Logo, Section, use_app_facts, use_appearance};

/// Breren's logo, as the company ships it (colours by the system's scheme), kept for the byte-for-byte check.
pub const BREREN_LOGO_ORIGINAL: &str = include_str!("../assets/breren-logo.svg");
const LOGO_LIGHT: Asset = asset!("/assets/breren-logo-light.svg");
const LOGO_DARK: Asset = asset!("/assets/breren-logo-dark.svg");

const PAYBACK: Asset = asset!("/assets/licences/payback-license.txt");
const POPPINS: Asset = asset!("/assets/licences/poppins-ofl.txt");
const MATERIAL: Asset = asset!("/assets/licences/material-icons-license.txt");
const FLUENT: Asset = asset!("/assets/licences/fluent-emoji-license.txt");
const CRATES: Asset = asset!("/assets/licences/rust-crates.html");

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
                    p { class: "text muted", {tr("Match tracker for the One Piece Trading Card Game.")} }
                }
            }
            p { class: "text", "data-testid": "about-version", "{version} · {build}" }
            p { class: "text", "data-testid": "about-author",
                {fill(&tr("By {author}"), &[("author", AUTHOR)])}
                " · "
                a { href: "mailto:{EMAIL}", "{EMAIL}" }
            }
            a { class: "about-company", href: "https://breren.com", target: "_blank", rel: "noopener",
                "data-testid": "about-breren",
                img { class: "brand-logo on-light", src: LOGO_LIGHT, width: "48", height: "48", alt: "Breren" }
                img { class: "brand-logo on-dark", src: LOGO_DARK, width: "48", height: "48", alt: "Breren" }
                span { {tr("Made by Breren")} }
            }
            p { class: "text", {fill(&tr("Licence: {licence}"), &[("licence", "PayBack License v2.0")])} }
            LicenceText { title: tr("Read the licence"), url: PAYBACK.to_string(), testid: "licence-app" }
            h3 { class: "about-sub", {tr("Third-party licences")} }
            p { class: "text muted", {tr("Leader portraits are small crops of the official card art, which belongs to its owners.")} }
            LicenceText { title: tr("Poppins font: SIL Open Font License 1.1"), url: POPPINS.to_string(), testid: "licence-poppins" }
            LicenceText { title: tr("Material Icons: Creative Commons Attribution 4.0"), url: MATERIAL.to_string(), testid: "licence-icons" }
            LicenceText { title: tr("Bye jester: Microsoft's Fluent Emoji, MIT License"), url: FLUENT.to_string(), testid: "licence-jester" }
            LicenceText { title: tr("Rust libraries the app is built with"), url: CRATES.to_string(), html: true, testid: "licence-crates" }
            nav { class: "about-links",
                a { href: REPOSITORY, target: "_blank", rel: "noopener", {tr("Source code")} }
                a { href: "{REPOSITORY}/releases", target: "_blank", rel: "noopener", {tr("Releases")} }
                a { href: "{REPOSITORY}/blob/main/CHANGELOG.md", target: "_blank", rel: "noopener", {tr("Changelog")} }
                a { href: "{REPOSITORY}/blob/main/CONTRIBUTING.md#reporting-bugs", target: "_blank", rel: "noopener",
                    {tr("Report a problem")} }
            }
            p { class: "text muted",
                {tr("Fan-made tracker. Not affiliated with or endorsed by Bandai, Eiichiro Oda or Shueisha. Leader data from optcgapi.com.")}
            }
        }
    }
}

/// A licence's text, read in place: fetched the first time its section opens.
#[component]
fn LicenceText(title: String, url: String, #[props(default)] html: bool, testid: String) -> Element {
    let appearance = use_appearance();
    let mut text = use_signal(|| None::<Result<String, String>>);
    let open = move |_| {
        if text.peek().is_none() {
            let url = url.clone();
            spawn(async move { text.set(Some(fetch_text(&url).await)) });
        }
    };
    rsx! {
        details { class: "licence", "data-testid": "{testid}", ontoggle: open,
            summary { "{title}" }
            match text() {
                None => rsx! { p { class: "text muted", {appearance.tr("Opening…")} } },
                Some(Ok(body)) if html => rsx! { div { class: "licence-body", dangerous_inner_html: body } },
                Some(Ok(body)) => rsx! { pre { class: "licence-body", "{body}" } },
                Some(Err(error)) => {
                    tracing::warn!(%error, "a licence text didn't open");
                    rsx! { p { class: "text error", role: "alert", {appearance.tr("Could not open this text")} } }
                }
            }
        }
    }
}

/// The text at `url`, one of the app's own assets.
async fn fetch_text(url: &str) -> Result<String, String> {
    let quoted = serde_json::to_string(url).map_err(|e| e.to_string())?;
    let script = format!(
        "try {{ const r = await fetch({quoted}); if (!r.ok) throw new Error('HTTP ' + r.status); \
         dioxus.send({{ text: await r.text() }}); }} catch (e) {{ dioxus.send({{ error: String(e) }}); }}"
    );
    let answer: serde_json::Value = document::eval(&script).recv().await.map_err(|e| e.to_string())?;
    match (answer.get("text"), answer.get("error")) {
        (Some(serde_json::Value::String(text)), _) => Ok(text.clone()),
        (_, Some(error)) => Err(error.to_string()),
        _ => Err("no answer".into()),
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
