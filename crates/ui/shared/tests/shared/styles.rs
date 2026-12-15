/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:51.467936
+ Revised: 	2026/12/15 11:25:19.999880
*/

//! The look the stylesheets and the screens' Rust give, checked as text. Pills and badges are tinted with the theme's own
//! soft variables, never with a colour-mix (Android 11's `WebView 83` has none, and drops the fill); every colour a pill
//! is drawn in has its tint in every theme and mode. The keyboard focus ring is one rule of its own, so an old `WebView`
//! that drops a newer rule drops only that rule.

use std::path::{Path, PathBuf};

use dioxus::prelude::*;
use timtapper_ui_shared::{Brightness, Pill, test_support::render, themes};

/// The colours a pill or badge is drawn in: each needs its `--<name>-soft` tint.
const TINTED: [&str; 6] = ["primary", "secondary", "tertiary", "success", "error", "fg-muted"];

#[test]
fn every_tinted_colour_has_its_soft_variable_in_every_scheme() {
    for theme in themes() {
        for brightness in [Brightness::Light, Brightness::Dark] {
            let vars = theme.scheme(brightness).css_vars();
            for name in TINTED {
                assert!(vars.contains(&format!("--{name}-soft:")), "{name}: {vars}");
            }
        }
    }
}

#[test]
fn a_pill_takes_its_tint_from_the_theme() {
    let html = render(|| rsx! { Pill { text: "x", color: "var(--tertiary)" } });
    assert!(html.contains("background:var(--tertiary-soft)"), "{html}");
    let other = render(|| rsx! { Pill { text: "x", color: "var(--error)" } });
    assert!(other.contains("background:var(--error-soft)"), "{other}");
    let unknown = render(|| rsx! { Pill { text: "x", color: "#123456" } });
    assert!(unknown.contains("background:var(--fg-muted-soft)"), "{unknown}");
}

fn sources_under(dir: &Path, extensions: &[&str], found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir)
        .expect("readable")
        .map(|e| e.expect("entry").path())
    {
        if entry.is_dir() && entry.file_name().and_then(|n| n.to_str()) != Some("target") {
            sources_under(&entry, extensions, found);
        } else if entry.extension().is_some_and(|e| extensions.iter().any(|x| e == *x)) {
            found.push(entry);
        }
    }
}

#[test]
fn no_screen_draws_with_a_colour_mix_inline_or_in_a_sheet() {
    // the stylesheets' own check is the app's (`asset_types`); this one reads the screens' Rust and their CSS, so an
    // inline style is caught too
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for crate_dir in std::fs::read_dir(&ui)
        .expect("readable")
        .map(|e| e.expect("entry").path())
    {
        for part in ["src", "assets"] {
            let dir = crate_dir.join(part);
            if dir.is_dir() {
                sources_under(&dir, &["rs", "css"], &mut files);
            }
        }
    }
    assert!(files.len() > 10, "the screens' sources are found: {}", files.len());
    let needle = "color-mix(";
    let offenders: Vec<_> = files
        .iter()
        .filter(|f| std::fs::read_to_string(f).is_ok_and(|text| text.contains(needle)))
        .collect();
    assert!(
        offenders.is_empty(),
        "Android 11's WebView has no colour-mix: {offenders:?}"
    );
}

#[test]
fn the_focus_ring_is_one_rule_of_its_own() {
    // a browser without :focus-visible drops the whole rule it sits in, so the ring stands alone, grouped with nothing
    let sheet = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/shared.css");
    let css = std::fs::read_to_string(sheet).expect("readable");
    // rules only (a selector opens a block on its line); the comment above the rule names it too
    let rules: Vec<&str> = css
        .lines()
        .filter(|line| line.contains(":focus-visible") && line.contains('{'))
        .collect();
    assert_eq!(
        rules,
        [":focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }"],
        "one ungrouped ring rule in shared.css"
    );
}
