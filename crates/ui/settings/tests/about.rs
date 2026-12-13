/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 23:29:58.190556
+ Revised: 	2026/12/13 20:42:42.288962
*/

//! Settings › About and Thanks rendered to HTML (dioxus-ssr): About's version and build, author, Breren, licence
//! and links; Thanks' credits and their licences, in each language; and the logo files beside it.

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
        "Licence: PayBack License v2.0",
        "https://github.com/Ran-n/timtapper/releases",
        "CHANGELOG.md",
        "CONTRIBUTING.md#reporting-bugs",
    ] {
        assert!(about.contains(text), "{text} missing from About: {about}");
    }
    for elsewhere in [
        "Poppins",
        "Material Icons",
        "Fluent Emoji",
        "Rust libraries",
        "Bandai",
        "optcgapi",
    ] {
        assert!(
            !about.contains(elsewhere),
            "{elsewhere} belongs in Thanks, not About: {about}"
        );
    }
    // both palettes of the logo are on the page; the stylesheet shows the one for the brightness on screen
    assert!(
        about.contains("breren-logo-light") && about.contains("breren-logo-dark"),
        "{about}"
    );
}

#[test]
fn thanks_credits_everything_that_is_not_breren_s() {
    let page = settings_page(Setup::new());
    let thanks = section(&page, "thanks");
    for text in [
        "Poppins font: SIL Open Font License 1.1",
        "Material Icons: Creative Commons Attribution 4.0",
        "Bye jester: Microsoft&#39;s Fluent Emoji, MIT License",
        "Rust libraries the app is built with",
        "small crops of the official card art",
        "Not affiliated with or endorsed by Bandai",
        "optcgapi.com",
    ] {
        assert!(thanks.contains(text), "{text} missing from Thanks: {thanks}");
    }
    assert!(
        page.find("data-testid=\"about\"") < page.find("data-testid=\"thanks\""),
        "Thanks follows About"
    );
    // no licence text is fetched until its section opens: the app's own and the four credited
    assert_eq!(page.matches("Opening…").count(), 5, "{page}");
}

#[test]
fn about_speaks_every_language() {
    for lang in [Lang::Es, Lang::Gl] {
        let page = settings_page(Setup::new().speaking(lang));
        for text in ["Made by Breren", "Thanks", "Report a problem", "Built from source"] {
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
