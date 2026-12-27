/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.609059
+ Revised: 	2026/12/27 14:04:08.069284
*/

//! Every palette is complete, matches its brightness and is readable; modes and theme keys read back safely.

use timtapper_ui_shared::{
    Brightness, DEFAULT_THEME, INK_AIM, MIN_TEXT_CONTRAST, Mode, contrast, get_theme, mix, themes,
};

pub(super) fn is_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

pub(super) fn every_scheme() -> impl Iterator<Item = (&'static str, Brightness)> {
    themes()
        .iter()
        .flat_map(|t| [(t.key, Brightness::Light), (t.key, Brightness::Dark)])
}

#[test]
fn the_default_theme_is_gruvbox_and_unknown_keys_fall_back_to_it() {
    assert_eq!(DEFAULT_THEME, "gruvbox");
    assert_eq!(get_theme(None).key, "gruvbox");
    assert_eq!(get_theme(Some("no-such-theme")).key, "gruvbox");
    assert_eq!(get_theme(Some("nord")).key, "nord");
    assert_eq!(themes().len(), 8);
}

#[test]
fn every_scheme_is_complete_and_matches_its_brightness() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        assert_eq!(s.dark, brightness == Brightness::Dark, "{key}");
        let colours = [
            s.bg,
            s.surface,
            s.surface_high,
            s.surface_highest,
            s.fg,
            s.fg_muted,
            s.outline,
            s.primary,
            s.secondary,
            s.tertiary,
            s.error,
            s.success,
        ];
        assert!(colours.iter().all(|c| is_hex(c)), "{key}: {colours:?}");
        assert_eq!(
            contrast(s.bg, "#000000") < contrast(s.fg, "#000000"),
            s.dark,
            "{key}: dark text on light"
        );
    }
}

#[test]
fn every_scheme_is_readable() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        assert!(contrast(s.fg, s.bg) >= 4.5, "{key} {brightness:?}: text on the page");
        assert!(contrast(s.fg, s.surface) >= 4.5, "{key} {brightness:?}: text on a card");
        assert!(
            contrast(s.fg_muted, s.surface) >= 2.5,
            "{key} {brightness:?}: muted text on a card"
        );
        for accent in [s.primary, s.success, s.error] {
            assert!(
                contrast(accent, &s.inks().on_accent) >= 3.0,
                "{key} {brightness:?}: {accent} under its text"
            );
        }
    }
}

#[test]
fn every_text_colour_reads_at_4_5_to_1_on_whatever_it_sits_on() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let inks = s.inks();
        for ink in [inks.fg_muted.as_str()].into_iter().chain(inks.accents()) {
            for back in s.backs_of(ink) {
                let ratio = contrast(ink, &back);
                assert!(
                    ratio >= MIN_TEXT_CONTRAST,
                    "{key} {brightness:?}: {ink} on {back} is {ratio:.2}"
                );
            }
        }
        // the main text on the primary's containers (tonal buttons, the FAB), and the selected tab's icon (a
        // graphic: 3:1) on the navigation indicator
        for (amount, least) in [(0.28, MIN_TEXT_CONTRAST), (0.35, 3.0)] {
            let container = s.container(&inks.primary, amount, least);
            let ratio = contrast(s.fg, &container);
            assert!(
                ratio >= least,
                "{key} {brightness:?}: text on {container} is {ratio:.2}"
            );
        }
        for fill in inks.accents() {
            let ratio = contrast(&inks.on_accent, fill);
            assert!(
                ratio >= MIN_TEXT_CONTRAST,
                "{key} {brightness:?}: {} on {fill} is {ratio:.2}",
                inks.on_accent
            );
        }
    }
}

#[test]
fn the_main_text_reads_on_every_raised_container() {
    for theme in themes() {
        for scheme in [&theme.light, &theme.dark] {
            let ink = scheme.inks().fg_raised;
            for raised in [scheme.surface_high, scheme.surface_highest] {
                let ratio = contrast(&ink, raised);
                assert!(
                    ratio >= MIN_TEXT_CONTRAST,
                    "{}: {ink} on {raised} is {ratio:.2}",
                    theme.key
                );
            }
        }
    }
}

#[test]
fn a_palette_that_already_reads_keeps_its_colours() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let inks = s.inks();
        for (given, ink) in [
            (s.primary, &inks.primary),
            (s.error, &inks.error),
            (s.fg_muted, &inks.fg_muted),
        ] {
            let reads = s.backs_of(given).iter().all(|b| contrast(given, b) >= INK_AIM);
            assert_eq!(reads, given == ink, "{key} {brightness:?}: {given} became {ink}");
        }
    }
}

#[test]
fn colours_blend_as_python_rounds() {
    assert_eq!(mix("#ffffff", "#000000", 0.0), "#000000");
    assert_eq!(mix("#ffffff", "#000000", 1.0), "#ffffff");
    assert_eq!(mix("#ff0000", "#0000ff", 0.5), "#800080");
}

#[test]
fn only_generic_theme_names_are_translated() {
    let shout = |s: &str| s.to_uppercase();
    assert_eq!(get_theme(Some("gruvbox")).label(&shout), "Gruvbox");
    assert_eq!(get_theme(Some("rosepine")).label(&shout), "Rosé Pine");
    assert_eq!(get_theme(Some("classic")).label(&shout), "CLASSIC");
}

#[test]
fn modes_read_back_and_unknown_ones_follow_the_system() {
    for mode in Mode::ALL {
        assert_eq!(Mode::from_key(Some(mode.key())), mode);
    }
    assert_eq!(Mode::from_key(Some("auto")), Mode::System);
    assert_eq!(Mode::from_key(None), Mode::System);
}

#[test]
fn the_page_style_carries_one_palette_or_both_for_the_system() {
    let nord = get_theme(Some("nord"));
    let light = nord.css(Mode::Light);
    assert!(light.contains(&format!("--primary: {};", nord.light.inks().primary)));
    assert!(!light.contains("prefers-color-scheme"));
    let system = nord.css(Mode::System);
    assert!(system.contains("@media (prefers-color-scheme: dark)"));
    // a platform that says the brightness itself wins over the media query (Android's WebView)
    let said_dark = system.find(":root[data-system=dark]").expect("data-system=dark");
    assert!(said_dark > system.find("@media").expect("media"));
    assert!(system.contains(":root[data-system=light]"));
    assert!(system.contains(&format!("--primary: {};", nord.dark.inks().primary)));
    assert!(nord.css(Mode::Dark).contains("color-scheme: dark"));
}

#[test]
fn the_on_accent_ink_the_page_renders_is_the_one_that_reads_on_the_accents() {
    for (key, brightness) in every_scheme() {
        let s = get_theme(Some(key)).scheme(brightness);
        let rendered = format!("--on-accent: {};", s.inks().on_accent);
        assert!(
            s.css_vars().contains(&rendered),
            "{key} {brightness:?}: {rendered} is not rendered"
        );
        for fill in s.inks().accents() {
            assert!(
                contrast(&s.inks().on_accent, fill) >= MIN_TEXT_CONTRAST,
                "{key} {brightness:?}: {fill}"
            );
        }
    }
}
