/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 23:29:58.190556
+ Revised: 	2026/12/24 18:20:33.747502
*/

//! Settings › About rendered to HTML (dioxus-ssr): its version and build, author, Breren, licence, fan-made notice and
//! links; the third-party licences inside the licence's section only; both in each language; and the logo files beside
//! it.

use std::path::Path;

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_ui_settings::{BREREN_LOGO_ORIGINAL, SettingsTab, build_line};
use timtapper_ui_shared::{
    AppFacts, Build,
    test_support::{Harness, Setup, render_with},
};

fn settings_page(setup: Setup) -> String {
    render_with(|setup: Setup| rsx! { Harness { setup, SettingsTab {} } }, setup)
}

fn built(build: Build) -> Setup {
    let mut setup = Setup::new();
    setup.facts = AppFacts {
        version: "1.2.3",
        build,
    };
    setup
}

#[test]
fn a_build_from_source_says_so_with_its_version() {
    let page = settings_page(built(Build::Source));
    assert!(page.contains("Version 1.2.3 · Built from source"), "{page}");
}

#[test]
fn a_release_names_its_platform() {
    for (target, platform) in [
        ("windows-x86_64", "Windows x86_64"),
        ("android-arm64-v8a", "Android arm64-v8a"),
        ("android-aab", "Google Play"),
        ("web", "Web"),
    ] {
        let page = settings_page(built(Build::from_target(Some(target.into()))));
        assert!(
            page.contains(&format!("Version 1.2.3 · {platform} release")),
            "{target}: {page}"
        );
    }
    assert_eq!(
        Build::from_target(Some(String::new())),
        Build::Source,
        "an empty target is no release"
    );
}

/// The part of `page` from the element marked `testid` to the end of the page or the next section.
fn section<'a>(page: &'a str, testid: &str) -> &'a str {
    let start = page.find(&format!("data-testid=\"{testid}\"")).expect("the section");
    let rest = &page[start..];
    rest.find("class=\"section\"").map_or(rest, |end| &rest[..end])
}

#[test]
fn about_names_the_author_breren_its_licence_and_the_links_only() {
    let page = settings_page(Setup::new());
    let about = section(&page, "about");
    for text in [
        "Timtapper",
        "By Ran#",
        "mailto:ran.hash@proton.me",
        "href=\"https://breren.com\"",
        "Made by Breren",
        "Licence: PayBack License v2.1",
        "https://github.com/Ran-n/timtapper/releases",
        "CHANGELOG.md",
        "CONTRIBUTING.md#reporting-bugs",
        "Not affiliated with or endorsed by Bandai, Eiichiro Oda or Shueisha.",
    ] {
        assert!(about.contains(text), "{text} missing from About: {about}");
    }
    // both palettes of the logo are on the page; the stylesheet shows the one for the brightness on screen
    assert!(
        about.contains("breren-logo-light") && about.contains("breren-logo-dark"),
        "{about}"
    );
}

#[test]
fn about_puts_the_app_and_its_author_first_and_the_notice_last() {
    let page = settings_page(Setup::new());
    let about = section(&page, "about");
    let places = [
        "about-name",
        "about-version",
        "about-author",
        "about-breren",
        "about-links",
        "about-fan-made",
    ]
    .map(|part| about.find(part).expect(part));
    assert!(places.is_sorted(), "{places:?}: {about}");
}

#[test]
fn what_is_not_breren_s_is_only_inside_the_licence_s_section() {
    let page = settings_page(Setup::new());
    let start = page.find("data-testid=\"licence-app\"").expect("the licence");
    let end = start + page[start..].find("class=\"about-links\"").expect("the links after it");
    let (inside, outside) = (&page[start..end], format!("{}{}", &page[..start], &page[end..]));
    for text in [
        "Third-party licences",
        "Poppins font: SIL Open Font License 1.1",
        "Material Icons: Apache License 2.0",
        "Bye jester: Microsoft&#39;s Fluent Emoji, MIT License",
        "Rust libraries the app is built with",
        "small crops of the official card art",
        "Leader data from optcgapi.com.",
    ] {
        assert!(inside.contains(text), "{text} missing from the licence: {inside}");
        assert!(!outside.contains(text), "{text} shown outside the licence: {outside}");
    }
    assert!(!page.contains("Credits"), "{page}");
    // no licence text is fetched until its section opens
    assert_eq!(inside.matches("Opening…").count(), 5, "{inside}");
}

#[test]
fn about_speaks_every_language() {
    for lang in [Lang::Es, Lang::Gl] {
        let page = settings_page(Setup::new().speaking(lang));
        for text in [
            "Made by Breren",
            "Third-party licences",
            "Report a problem",
            "Built from source",
        ] {
            let said = lang.translate(text);
            assert_ne!(said, text, "{} has no {text}", lang.code());
            assert!(page.contains(&said), "{said} missing: {page}");
        }
    }
    let gl = |s: &str| Lang::Gl.translate(s);
    assert_eq!(
        build_line(&Build::Release("windows-x86_64".into()), gl),
        "versión oficial para Windows x86_64"
    );
}

/// The SVG with its `<style>` block cut out: the shapes alone.
fn shapes(svg: &str) -> String {
    let start = svg.find("  <style>").expect("a style block");
    let end = svg.find("</style>").expect("its end") + "</style>".len();
    format!("{}{}", &svg[..start], &svg[end..])
}

fn asset(name: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(name)).expect("the asset")
}

#[test]
fn the_logo_is_breren_s_original_and_each_palette_keeps_its_shapes() {
    // the company's file, where the site's repository sits beside this one (not on CI)
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../breren/public/icons/breren-logo.svg");
    if let Ok(theirs) = std::fs::read_to_string(original) {
        assert_eq!(
            BREREN_LOGO_ORIGINAL, theirs,
            "the app's breren-logo.svg is the original, unchanged"
        );
    }
    for (name, colours, other) in [
        (
            "breren-logo-dark.svg",
            ["#b0a696", "#a39d95", "#928878", "#c9944f"],
            "#33302e",
        ),
        (
            "breren-logo-light.svg",
            ["#33302e", "#4a4542", "#635d59", "#6b4423"],
            "#b0a696",
        ),
    ] {
        let variant = asset(name);
        let without_comment = variant.replacen(variant.lines().nth(8).expect("the comment line"), "", 1);
        assert_eq!(
            shapes(&without_comment).replace("\n\n", "\n"),
            shapes(BREREN_LOGO_ORIGINAL).replace("\n\n", "\n"),
            "{name} has the original's shapes"
        );
        for colour in colours {
            assert!(variant.contains(colour), "{name} lacks {colour}");
        }
        assert!(
            !variant.contains(other) && !variant.contains("@media"),
            "{name} has one palette only"
        );
    }
}

#[test]
fn the_breren_logos_are_decorative_because_the_link_names_them() {
    let page = settings_page(Setup::new());
    let start = page.find("data-testid=\"about-breren\"").expect("the link");
    let link = &page[start..];
    let link = &link[..link.find("Made by Breren").expect("its text") + "Made by Breren".len()];
    assert_eq!(link.matches("<img").count(), 2, "{link}");
    assert_eq!(link.matches("alt=\"\"").count(), 2, "both logos are empty alt: {link}");
    assert!(!link.contains("alt=\"Breren\""), "{link}");
    assert!(link.contains("Made by Breren"), "{link}");
}

#[test]
fn the_app_s_logo_is_a_button_that_cheers_in_each_language() {
    for (lang, label) in [
        (Lang::En, "Make the champion cheer"),
        (Lang::Es, "Hacer que el campeón lo celebre"),
        (Lang::Gl, "Facer que o campión o celebre"),
    ] {
        let mut setup = Setup::new();
        setup.lang = lang;
        let page = settings_page(setup);
        let about = section(&page, "about");
        let logo = &about[about.find("data-testid=\"logo\"").expect("the logo's button")..];
        assert!(about.contains(&format!("aria-label=\"{label}\"")), "{lang:?}: {about}");
        assert!(
            logo.contains("class=\"champion\""),
            "drawn in place, still until tapped: {logo}"
        );
        assert!(
            !page.contains("data-testid=\"showcase\""),
            "full screen only once double tapped: {page}"
        );
    }
}
