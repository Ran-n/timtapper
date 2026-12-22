/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:47:12.699097
+ Revised: 	2026/12/23 00:18:02.322036
*/

//! The app's own dropdown: its field is a named combobox, its options are listed with the chosen one selected, and no
//! screen of the app draws a native `select` (the system's list ignores the app's colours). The keys and the highlight
//! are unit tests in `dropdown/keys.rs`; the open list, the picks and the outside tap are rendered tests.

use std::path::Path;

use dioxus::prelude::*;
use timtapper_ui_shared::{
    Dropdown,
    test_support::{Harness, Setup, chosen_option, render_with},
};

fn set_page(setup: Setup) -> Element {
    rsx! {
        Harness { setup,
            Dropdown {
                label: "Set",
                value: "OP05",
                options: vec![
                    (String::new(), "All sets".to_owned()),
                    ("OP01".to_owned(), "OP01".to_owned()),
                    ("OP05".to_owned(), "OP05".to_owned()),
                ],
                on_change: |_: String| {},
                testid: "set-filter",
            }
        }
    }
}

#[test]
fn the_field_is_a_named_closed_combobox_that_opens_a_listbox() {
    let html = render_with(set_page, Setup::new());
    let at = html.find("data-testid=\"set-filter\"").expect("the field");
    let tag = &html[html[..at].rfind('<').expect("its tag")..];
    let tag = tag.split('>').next().unwrap_or_default();
    for want in [
        "role=\"combobox\"",
        "aria-expanded=\"false\"",
        "aria-haspopup=\"listbox\"",
        "aria-label=\"Set\"",
    ] {
        assert!(tag.contains(want), "{want}: {tag}");
    }
    assert!(html.contains("role=\"listbox\""), "{html}");
}

#[test]
fn the_options_are_listed_with_the_chosen_one_selected_and_the_list_starts_hidden() {
    let html = render_with(set_page, Setup::new());
    assert!(chosen_option(&html, "set-filter-option-OP05"), "{html}");
    assert!(!chosen_option(&html, "set-filter-option-OP01"), "{html}");
    let list = html.find("class=\"dropdown-list\"").expect("the list");
    assert!(
        html[list..].split('>').next().is_some_and(|tag| tag.contains("hidden")),
        "{html}"
    );
}

#[test]
fn the_shown_label_is_the_chosen_option_label() {
    let html = render_with(set_page, Setup::new());
    assert!(html.contains("class=\"dropdown-value\">OP05</span>"), "{html}");
}

fn ui_sources(dir: &Path, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            ui_sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("select {") {
                found.push(path.display().to_string());
            }
        }
    }
}

#[test]
fn no_screen_draws_a_native_select() {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&ui).expect("the ui crates").flatten() {
        ui_sources(&entry.path().join("src"), &mut found);
    }
    assert!(found.is_empty(), "native selects left: {found:?}");
}
