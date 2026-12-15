/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.612301
+ Revised: 	2026/12/15 15:01:55.287246
*/

//! The Settings tab rendered to HTML (dioxus-ssr) in each language and mode (the Python app's (1.5.0)
//! `tests/ui/test_settings.py`).

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_ui_settings::SettingsTab;
use timtapper_ui_shared::{
    Mode, get_theme,
    test_support::{Harness, Setup, render_with},
};

fn settings_page(setup: Setup) -> String {
    render_with(|setup: Setup| rsx! { Harness { setup, SettingsTab {} } }, setup)
}

#[test]
fn every_section_shows_in_english() {
    let page = settings_page(Setup::new());
    for text in [
        "Appearance",
        "Language",
        "Theme",
        "Leaders",
        "Update leaders",
        "Backup",
        "Export backup",
        "Import backup",
    ] {
        assert!(page.contains(text), "{text} missing: {page}");
    }
    assert!(page.contains("0 leaders in the catalogue"));
}

#[test]
fn the_page_speaks_the_chosen_language_with_it_selected() {
    for lang in [Lang::Es, Lang::Gl] {
        let page = settings_page(Setup::new().speaking(lang));
        assert!(page.contains(&lang.translate("Update leaders")), "{page}");
        assert_ne!(lang.translate("Update leaders"), "Update leaders");
        assert!(page.contains(&format!("value=\"{}\" selected", lang.code())), "{page}");
    }
}

#[test]
fn every_language_is_offered_by_its_own_name() {
    let page = settings_page(Setup::new());
    for lang in Lang::ALL {
        assert!(page.contains(lang.native_name()), "{}", lang.code());
    }
}

#[test]
fn the_chosen_mode_and_theme_are_marked() {
    let mut setup = Setup::new();
    setup.mode = Mode::Dark;
    setup.theme = get_theme(Some("nord"));
    let page = settings_page(setup);
    assert!(
        page.contains("class=\"segment selected\" role=\"radio\" aria-checked=\"true\" data-testid=\"mode-dark\""),
        "{page}"
    );
    assert!(page.contains("class=\"swatch selected\""), "{page}");
    assert!(
        page.contains("aria-pressed=\"true\" data-testid=\"theme-nord\""),
        "{page}"
    );
    assert_eq!(page.matches("aria-pressed=\"true\"").count(), 1);
}

#[test]
fn every_theme_has_a_preview_in_both_brightnesses() {
    let page = settings_page(Setup::new());
    for theme in timtapper_ui_shared::themes() {
        assert!(
            page.contains(&format!("data-testid=\"theme-{}\"", theme.key)),
            "{}",
            theme.key
        );
        assert!(page.contains(&format!("--l-bg: {};", theme.light.bg)));
        assert!(page.contains(&format!("--d-bg: {};", theme.dark.bg)));
    }
}

#[test]
fn import_takes_only_json_files() {
    let page = settings_page(Setup::new());
    assert!(
        page.contains("type=\"file\"") && page.contains("accept=\".json,application/json\""),
        "{page}"
    );
}
