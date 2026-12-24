/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 11:14:51.467936
+ Revised: 	2026/12/25 00:04:30.138734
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
fn the_focus_rules_stand_alone_so_an_old_browser_drops_only_one() {
    // a browser without :focus-visible drops the whole rule it sits in, so each ring rule is its own line; the comments
    // above them name the selectors too, but without a brace
    let css = read_stylesheet("shared/assets/shared.css");
    let rules: Vec<&str> = css
        .lines()
        .filter(|line| line.contains(":focus") && !line.contains(":focus-within") && line.contains('{'))
        .collect();
    assert_eq!(
        rules,
        [
            ".fab:focus-visible { outline: 2px solid var(--primary); outline-offset: 3px; }",
            ".dropdown:focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }",
            ".segment:focus { outline-offset: -2px; }",
            ":focus-visible { outline: 2px solid var(--primary); outline-offset: 2px; }",
            ":focus { outline: 2px solid var(--primary); outline-offset: 2px; }",
            ":focus:not(:focus-visible) { outline: 0; }",
            ".leader-option:focus { outline-offset: -2px; }",
            ".switch input:focus-visible + .switch-track { outline: 2px solid var(--primary); outline-offset: 2px; }",
            ".switch input:focus + .switch-track { outline: 2px solid var(--primary); outline-offset: 2px; }",
            ".switch input:focus:not(:focus-visible) + .switch-track { outline: 0; }",
        ],
        "the ring rules, each on its own"
    );
}

/// The declarations of the first rule of `css` whose selector is `selector`, or none.
fn declarations_of(css: &str, selector: &str) -> Option<String> {
    rule_blocks(css)
        .into_iter()
        .find(|(s, _)| s == selector)
        .map(|(_, body)| body)
}

#[test]
fn a_segmented_control_does_not_clip_its_focus_ring() {
    // `overflow: hidden` clipped the ring of a segment (outline offset 2px lies outside the control's box); the end
    // segments round their own corners instead, and a focused segment's ring is drawn inside it
    let css = read_stylesheet("shared/assets/shared.css");
    let segmented = declarations_of(&css, ".segmented").expect("the segmented control has a rule");
    assert!(!segmented.contains("overflow"), "{segmented}");
    let focus = declarations_of(&css, ".segment:focus").expect("a segment's focus rule");
    assert!(focus.contains("outline-offset: -2px"), "{focus}");
    assert!(declarations_of(&css, ".segment:first-child").is_some_and(|d| d.contains("border-radius")));
    assert!(declarations_of(&css, ".segment:last-child").is_some_and(|d| d.contains("border-radius")));
}

#[test]
fn a_leader_option_in_the_scrolling_list_has_an_inset_focus_ring() {
    // the list scrolls (overflow-y: auto clips what lies outside it), so the option's ring is drawn within it
    let css = read_stylesheet("shared/assets/shared.css");
    let focus = declarations_of(&css, ".leader-option:focus").expect("an option's focus rule");
    assert!(focus.contains("outline-offset: -2px"), "{focus}");
}

/// The text of a stylesheet under `crates/ui`, given from there (`shared/assets/shared.css`).
fn read_stylesheet(path: &str) -> String {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::read_to_string(ui.join(path)).expect("readable")
}

/// Every stylesheet of every UI crate, as (its path, its text).
fn stylesheets() -> Vec<(PathBuf, String)> {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut sheets = Vec::new();
    for crate_dir in std::fs::read_dir(&ui)
        .expect("readable")
        .map(|e| e.expect("entry").path())
    {
        let assets = crate_dir.join("assets");
        if !assets.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(&assets)
            .expect("readable")
            .map(|e| e.expect("entry").path())
        {
            if entry.extension().is_some_and(|e| e == "css") {
                let text = std::fs::read_to_string(&entry).expect("readable");
                sheets.push((entry, text));
            }
        }
    }
    sheets
}

/// The text of `css` without its comments.
fn without_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start..].find("*/").map_or("", |end| &rest[start + end + 2..]);
    }
    out.push_str(rest);
    out
}

/// Each innermost rule of `css` as (its selector, its declarations), in order.
fn rule_blocks(css: &str) -> Vec<(String, String)> {
    without_comments(css)
        .split('}')
        .filter_map(|piece| {
            let (head, body) = piece.rsplit_once('{')?;
            // the selector is what follows the last `{`, `}` or `;` before the block's brace (an @media's `{` too)
            let selector = head.rsplit(['}', ';', '{']).next().unwrap_or(head).trim();
            Some((selector.to_owned(), body.to_owned()))
        })
        .collect()
}

/// The selectors in `css` that set a gap without being a grid, which Android 11's `WebView` 83 does not support for flex.
fn flex_gap_selectors(css: &str) -> Vec<String> {
    rule_blocks(css)
        .into_iter()
        .filter(|(_, body)| {
            let declarations: Vec<(&str, &str)> = body.split(';').filter_map(|d| d.split_once(':')).collect();
            let sets_gap = declarations
                .iter()
                .any(|(name, _)| matches!(name.trim(), "gap" | "row-gap" | "column-gap"));
            let grid = declarations
                .iter()
                .any(|(name, value)| name.trim() == "display" && matches!(value.trim(), "grid" | "inline-grid"));
            sets_gap && !grid
        })
        .map(|(selector, _)| selector)
        .collect()
}

#[test]
fn flex_containers_space_their_children_with_margins_not_gap() {
    let sheets = stylesheets();
    assert!(sheets.len() >= 6, "the UI's stylesheets are found: {}", sheets.len());
    let offenders: Vec<String> = sheets
        .iter()
        .flat_map(|(path, css)| {
            flex_gap_selectors(css)
                .into_iter()
                .map(move |selector| format!("{} {selector}", path.display()))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "a flex container must not use gap (WebView 83): {offenders:#?}"
    );
}

#[test]
fn the_gap_check_takes_flex_and_spares_grid_and_media_rules() {
    assert_eq!(flex_gap_selectors(".a { display: flex; gap: 4px; }"), [".a"]);
    assert_eq!(flex_gap_selectors(".a { display: flex; column-gap: 4px; }"), [".a"]);
    assert!(flex_gap_selectors(".a { display: grid; gap: 4px; }").is_empty());
    assert!(flex_gap_selectors(".a { display: flex; margin-left: 4px; }").is_empty());
    // inside an @media rule the selector is the inner rule's, not the at-rule's
    assert_eq!(
        flex_gap_selectors("@media (width > 1px) { .b { display: flex; gap: 2px; } }"),
        [".b"]
    );
    // a comment is not a declaration
    assert!(flex_gap_selectors("/* .c { display: flex; gap: 2px; } */ .d { display: flex; }").is_empty());
}

#[test]
fn no_button_rule_lifts_its_opacity_back_over_a_disabled_one() {
    // `button:disabled` dims a control by opacity; a button rule that sets `opacity: 1` would undo that dimming
    let offenders: Vec<String> = stylesheets()
        .iter()
        .flat_map(|(path, css)| {
            rule_blocks(css)
                .into_iter()
                .filter(|(selector, body)| {
                    selector.contains("button")
                        && body.split(';').any(|d| {
                            d.split_once(':')
                                .is_some_and(|(name, value)| name.trim() == "opacity" && value.trim() == "1")
                        })
                })
                .map(move |(selector, _)| format!("{} {selector}", path.display()))
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "a disabled button must look dimmed: {offenders:#?}"
    );
}

#[test]
fn no_stylesheet_sets_an_accent_colour_that_chrome_83_lacks() {
    // `accent-color` is Chrome 93's: WebView 83 ignores it and draws a checkbox in the browser's blue, so a control is
    // drawn with its own rules instead (the update switch, `settings.css`)
    const NEWER: &str = "accent-color";
    assert!(
        without_comments(".a { accent-color: red; }").contains(NEWER),
        "the check sees the property"
    );
    assert!(
        !without_comments("/* accent-color */ .a { color: red; }").contains(NEWER),
        "a comment is not a rule"
    );
    let offenders: Vec<String> = stylesheets()
        .iter()
        .filter(|(_, css)| without_comments(css).contains(NEWER))
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(offenders.is_empty(), "Chrome 83 has no accent-color: {offenders:#?}");
}

/// Whether `css` has a `:not()` holding a list of selectors.
fn lists_inside_not(css: &str) -> bool {
    css.split(":not(")
        .skip(1)
        .any(|rest| rest.split(')').next().is_some_and(|inside| inside.contains(',')))
}

#[test]
fn no_stylesheet_puts_a_selector_list_inside_not_which_chrome_83_lacks() {
    // a list inside `:not()` is Chrome 88's: WebView 83 drops the whole rule, so each selector takes a `:not()` of its own
    assert!(
        lists_inside_not(".a > :not(.b, .c) { margin: 0; }"),
        "the check sees a list"
    );
    assert!(!lists_inside_not(".a > :not(.b):not(.c), .d { margin: 0; }"));
    let offenders: Vec<String> = stylesheets()
        .iter()
        .filter(|(_, css)| lists_inside_not(&without_comments(css)))
        .map(|(path, _)| path.display().to_string())
        .collect();
    assert!(
        offenders.is_empty(),
        "Chrome 83 has no list inside :not(): {offenders:#?}"
    );
}

#[test]
fn no_text_is_cut_off_with_an_ellipsis() {
    let cut: Vec<_> = stylesheets()
        .into_iter()
        .filter(|(_, css)| without_comments(css).contains("ellipsis"))
        .map(|(path, _)| path)
        .collect();
    assert!(cut.is_empty(), "long text wraps, it is never cut: {cut:?}");
}

#[test]
fn every_colour_variable_a_stylesheet_uses_exists() {
    // an unknown one drops its declaration: the state tags lost their background that way
    let themes = themes();
    let known = themes[0].scheme(Brightness::Dark).css_vars();
    let mut unknown = Vec::new();
    for (path, css) in stylesheets() {
        let css = without_comments(&css);
        for name in css
            .split("var(--")
            .skip(1)
            .filter_map(|rest| rest.split([')', ',']).next())
        {
            let defined = known.contains(&format!("--{name}:")) || css.contains(&format!("--{name}:"));
            // the Settings' theme previews set theirs in Rust: light, dark and system
            let preview = ["l-", "d-", "s-"].iter().any(|prefix| name.starts_with(prefix));
            // a surface that holds fields sets it, and its use has a default
            if !defined && !preview && name != "field-bg" {
                unknown.push(format!("{}: --{name}", path.display()));
            }
        }
    }
    assert!(unknown.is_empty(), "{unknown:?}");
}
