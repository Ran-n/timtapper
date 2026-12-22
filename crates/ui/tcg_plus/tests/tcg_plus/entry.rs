/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:30:00.000000
+ Revised: 	2026/12/22 19:30:00.000000
*/

//! The Events top bar's "From TCG+" entry: an image-only button, the player's initial when the name is cached and the
//! cloud icon when it isn't, labelled with the account; nothing when signed out.

use timtapper_ui_shared::test_support::Setup;

use crate::fake::{Scene, Show, page};

fn entry(scene: Scene) -> String {
    page(scene, Show::Entry, Setup::new())
}

/// The entry's button tag, from `<button` to its closing `>`.
fn button_tag(html: &str) -> &str {
    let start = html.find("<button").expect("a button");
    let end = html[start..].find('>').expect("the tag's end");
    &html[start..=start + end]
}

#[test]
fn with_a_cached_name_the_button_shows_the_initial_and_names_the_account() {
    let html = entry(Scene::default());
    let tag = button_tag(&html);
    assert!(tag.contains("data-testid=\"tcg-plus-entry\""), "{tag}");
    assert!(tag.contains("aria-label=\"From TCG+ · Ana Ejemplo\""), "{tag}");
    assert!(html.contains("initial-badge bar"), "{html}");
    assert!(html.contains(">A<"), "{html}");
}

#[test]
fn with_no_cached_name_the_button_is_the_cloud_icon_and_says_from_tcg_plus() {
    let html = entry(Scene {
        account: None,
        ..Scene::default()
    });
    let tag = button_tag(&html);
    assert!(tag.contains("aria-label=\"From TCG+\""), "{tag}");
    assert!(!html.contains("initial-badge"), "{html}");
}

#[test]
fn the_button_shows_only_the_initial_as_text() {
    let html = entry(Scene::default());
    let start = html.find("<button").expect("a button");
    let end = html[start..].find("</button>").expect("the button's end") + start;
    let inside = &html[start..end];
    let content = &inside[inside.find('>').expect("the tag's end") + 1..];
    assert_eq!(text_of(content), "A", "{inside}");
}

/// The text between the tags of some markup, trimmed.
fn text_of(markup: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in markup.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.trim().to_owned()
}

#[test]
fn signed_out_the_entry_renders_nothing() {
    let html = entry(Scene {
        signed_in: false,
        account: None,
        ..Scene::default()
    });
    assert!(!html.contains("tcg-plus-entry"), "{html}");
}

#[test]
fn the_entry_speaks_the_chosen_language() {
    let html = page(
        Scene::default(),
        Show::Entry,
        Setup::new().speaking(timtapper_i18n::Lang::Es),
    );
    assert!(html.contains("aria-label=\"De TCG+ · Ana Ejemplo\""), "{html}");
}
