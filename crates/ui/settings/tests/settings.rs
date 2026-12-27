/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:44.612301
+ Revised: 	2026/12/27 14:04:03.427665
*/

//! The Settings tab rendered to HTML (dioxus-ssr) in each language and mode (the Python app's (1.5.0)
//! `tests/ui/test_settings.py`).

use dioxus::prelude::*;
use timtapper_i18n::Lang;
use timtapper_ui_settings::SettingsTab;
use timtapper_ui_shared::{
    Mode, get_theme,
    test_support::{Harness, Setup, chosen_option, render_with},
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
        assert!(
            chosen_option(&page, &format!("language-option-{}", lang.code())),
            "{page}"
        );
    }
}

#[test]
fn every_language_is_offered_by_its_flag_and_its_own_name() {
    for spoken in Lang::ALL {
        let page = settings_page(Setup::new().speaking(spoken));
        for lang in Lang::ALL {
            let at = page
                .find(&format!("data-testid=\"language-option-{}\"", lang.code()))
                .expect("the option");
            let option = page[at..].split("</li>").next().unwrap_or_default();
            let flag = option.find("class=\"flag\"").expect("its flag");
            let name = option.find(lang.native_name()).expect("its own name");
            assert!(flag < name, "{option}");
        }
        let label = format!(
            "aria-label=\"{}: {}\"",
            spoken.translate("Language"),
            spoken.native_name()
        );
        assert!(page.contains(&label), "a flag says nothing to a screen reader: {label}");
    }
}

#[test]
fn the_chosen_mode_and_theme_are_marked() {
    let mut setup = Setup::new();
    setup.mode = Mode::Dark;
    setup.theme = get_theme(Some("nord"));
    let page = settings_page(setup);
    assert!(
        page.contains(
            "class=\"segment selected\" role=\"radio\" aria-checked=\"true\" tabindex=\"0\" data-testid=\"mode-dark\""
        ),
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

#[test]
fn the_mode_is_a_named_radio_group_with_one_tab_stop_on_the_checked_mode() {
    let page = settings_page(Setup::new());
    let at = page.find("data-testid=\"mode\"").expect("the mode group");
    let start = page[..at].rfind("<div").expect("the group's element");
    let group = &page[start..];
    let group = &group[..group.find("</div>").expect("its end")];
    assert!(
        group.contains("role=\"radiogroup\"") && group.contains("aria-label=\"Mode\""),
        "{group}"
    );
    assert_eq!(group.matches("role=\"radio\"").count(), 3, "{group}");
    assert_eq!(group.matches("tabindex=\"0\"").count(), 1, "{group}");
    assert_eq!(group.matches("tabindex=\"-1\"").count(), 2, "{group}");
    assert!(
        group.contains("aria-checked=\"true\" tabindex=\"0\""),
        "the checked mode holds the tab stop: {group}"
    );
}
