/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 21:44:46.672214
+ Revised: 	2026/12/21 00:58:35.843517
*/

//! The shared components render as the screens expect (the Python app's (1.5.0) `tests/ui/test_widgets.py`).

use dioxus::prelude::*;
use timtapper_catalog::Leader;
use timtapper_events::{GameResult, Record};
use timtapper_i18n::Lang;
use timtapper_ui_shared::{
    ByePortrait, ChooserBadge, DieBadge, EmptyState, EventTypePill, IconView, LeaderRow, Logo, RecordBadges,
    ResultBadge, RowLook, ScoreBadge, TurnBadge, breakable, cheer_class, color_bands, icons, portrait_border,
    test_support::{Harness, Setup, render, render_with},
};

fn kid() -> Leader {
    Leader {
        id: 1,
        code: "OP01-051".into(),
        name: "Eustass\"Captain\"Kid".into(),
        set_code: Some("OP-01".into()),
        colors: vec!["Green".into(), "Red".into()],
    }
}

#[component]
fn InHarness(lang: Lang, children: Element) -> Element {
    rsx! { Harness { setup: Setup::new().speaking(lang), {children} } }
}

#[test]
fn an_icon_is_its_glyph_hidden_from_screen_readers() {
    let page = render(|| rsx! { IconView { icon: icons::ADD, size: 18.0, color: "var(--primary)" } });
    assert!(page.contains(icons::ADD.0), "{page}");
    assert!(page.contains("aria-hidden=\"true\""));
    assert!(page.contains("font-size:18px;color:var(--primary);"), "{page}");
}

#[test]
fn names_without_spaces_can_wrap_between_their_parts() {
    assert_eq!(breakable("Monkey.D.Dragon"), "Monkey.\u{200b}D.\u{200b}Dragon");
    assert_eq!(
        breakable("Eustass\"Captain\"Kid"),
        "Eustass\"\u{200b}Captain\"\u{200b}Kid"
    );
    assert_eq!(breakable("Nami & Vivi"), "Nami & Vivi");
    assert_eq!(breakable("End."), "End.");
}

#[test]
fn frames_stay_readable_at_every_size() {
    assert!((portrait_border(56.0) - 3.0).abs() < f64::EPSILON);
    assert!((portrait_border(32.0) - 2.0).abs() < f64::EPSILON);
    assert!((portrait_border(16.0) - 2.0).abs() < f64::EPSILON);
}

#[test]
fn one_colour_is_solid_and_more_are_equal_hard_bands() {
    assert!(!color_bands(&["Red".into()], "to bottom").contains("gradient"));
    let two = color_bands(&["Red".into(), "Green".into()], "to bottom");
    assert!(two.starts_with("linear-gradient(to bottom,"), "{two}");
    assert!(two.contains("0.00% 50.00%") && two.contains("50.00% 100.00%"), "{two}");
}

#[test]
fn a_leader_row_shows_the_name_wrappable_and_its_code() {
    let page = render_with(
        |leader: Leader| rsx! { InHarness { lang: Lang::En, LeaderRow { leader, placeholder: "Choose" } } },
        kid(),
    );
    assert!(page.contains("Eustass&#34;\u{200b}Captain"), "{page}");
    assert!(page.contains("OP01-051"));
    assert!(page.contains("portrait-frame"));
}

#[test]
fn a_tight_row_shows_the_short_name_without_the_code() {
    let page = render_with(
        |leader: Leader| {
            rsx! {
                InHarness { lang: Lang::En,
                    LeaderRow { leader, placeholder: "Choose", look: RowLook { size: 14.0, short: true, hide_code: true, ..RowLook::default() } }
                }
            }
        },
        kid(),
    );
    assert!(page.contains(">Kid<"), "{page}");
    assert!(!page.contains("OP01-051"));
}

#[test]
fn no_leader_shows_the_placeholder_muted_and_a_silhouette() {
    let page =
        render(|| rsx! { InHarness { lang: Lang::En, LeaderRow { leader: None, placeholder: "Choose your leader" } } });
    assert!(page.contains("leader-name muted"), "{page}");
    assert!(page.contains("Choose your leader"));
    assert!(page.contains(icons::PERSON_ROUNDED.0));
    assert!(!page.contains("portrait-frame\""));
}

#[test]
fn a_bye_shows_the_joker() {
    let page = render(|| rsx! { ByePortrait { size: 40.0 } });
    assert!(page.contains("bye-portrait"), "{page}");
    assert!(page.contains("bye_joker"));
}

#[test]
fn event_types_are_translated_in_their_tier_colour() {
    let page = render(|| rsx! { InHarness { lang: Lang::Es, EventTypePill { type_key: "locals" } } });
    assert!(page.contains("var(--secondary)"), "{page}");
    assert!(page.contains(icons::STOREFRONT_OUTLINED.0));
    let spanish = timtapper_i18n::event_type_label(&|s: &str| Lang::Es.translate(s), "locals");
    assert_ne!(spanish, "Locals");
    assert!(page.contains(&spanish), "{page}");
}

#[test]
fn a_record_shows_wins_losses_and_rate_coloured_by_it() {
    let winning = render_with(
        |record: Record| rsx! { RecordBadges { record } },
        Record { wins: 3, losses: 1 },
    );
    assert!(winning.contains("3-1") && winning.contains("75%"), "{winning}");
    assert!(winning.contains("var(--success)"));
    let losing = render_with(
        |record: Record| rsx! { RecordBadges { record } },
        Record { wins: 1, losses: 2 },
    );
    assert!(losing.contains("var(--error)"), "{losing}");
}

#[test]
fn no_games_is_one_muted_dash() {
    let page = render_with(|record: Record| rsx! { RecordBadges { record } }, Record::default());
    assert!(page.contains("record-badge") && !page.contains("rate-badge"), "{page}");
    assert!(page.contains("—"));
}

#[test]
fn results_read_without_colour() {
    let win = render(|| rsx! { InHarness { lang: Lang::En, ResultBadge { result: GameResult::Win } } });
    let open = render(|| rsx! { InHarness { lang: Lang::En, ResultBadge { result: None } } });
    assert!(win.contains(">W<") && win.contains("var(--success)"), "{win}");
    assert!(
        open.contains(">…<") && open.contains("var(--surface-highest)"),
        "{open}"
    );
}

#[test]
fn the_die_shows_six_pips_won_and_one_lost() {
    let won = render(|| rsx! { DieBadge { won: true } });
    let lost = render(|| rsx! { DieBadge { won: false } });
    let unknown = render(|| rsx! { DieBadge { won: None } });
    assert_eq!(won.matches("class=\"pip\"").count(), 6, "{won}");
    assert_eq!(lost.matches("class=\"pip\"").count(), 1, "{lost}");
    assert!(unknown.contains(icons::CASINO.0));
}

#[test]
fn turns_are_keycaps_named_for_screen_readers() {
    let first = render(|| rsx! { TurnBadge { went_first: true, first: "First", second: "Second" } });
    let unknown = render(|| rsx! { TurnBadge { went_first: None, first: "First", second: "Second" } });
    assert!(
        first.contains(icons::LOOKS_ONE.0) && first.contains("aria-label=\"First\""),
        "{first}"
    );
    assert!(unknown.contains("—"));
}

#[test]
fn who_chose_reads_you_or_them() {
    let you = render(|| rsx! { ChooserBadge { chose: true, you: "You", them: "Them" } });
    let open = render(|| rsx! { ChooserBadge { chose: None, you: "You", them: "Them" } });
    assert!(you.contains(">You<") && you.contains("var(--primary)"), "{you}");
    assert!(open.contains(icons::FRONT_HAND_OUTLINED.0));
}

#[test]
fn a_best_of_three_shows_its_score() {
    let page = render(|| rsx! { ScoreBadge { wins: 2, losses: 1, result: GameResult::Win } });
    assert!(page.contains(">2-1<") && page.contains("var(--success)"), "{page}");
}

#[test]
fn an_empty_screen_has_its_icon_title_and_help() {
    let page = render(
        || rsx! { EmptyState { icon: icons::SEARCH_OFF, title: "No events match", body: "Try another search." } },
    );
    assert!(
        page.contains(icons::SEARCH_OFF.0) && page.contains("No events match") && page.contains("Try another search.")
    );
}

#[test]
fn the_bundled_pictures_are_the_shared_ones() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (copy, original) in [
        ("assets/bye_joker.png", "../../../assets/bye_joker.png"),
        (
            "assets/fonts/Poppins-Regular.ttf",
            "../../../assets/fonts/Poppins-Regular.ttf",
        ),
        (
            "assets/fonts/Poppins-SemiBold.ttf",
            "../../../assets/fonts/Poppins-SemiBold.ttf",
        ),
        (
            "assets/fonts/Poppins-ExtraBold.ttf",
            "../../../assets/fonts/Poppins-ExtraBold.ttf",
        ),
    ] {
        let a = std::fs::read(root.join(copy)).expect("copy");
        let b = std::fs::read(root.join(original)).expect("original");
        assert!(a == b, "{copy} differs from {original}: copy it again");
    }
}

#[test]
fn each_tap_starts_the_cheer_again_under_the_other_name() {
    assert_eq!(cheer_class(0), "champion", "still until the first tap");
    assert_eq!(cheer_class(1), "champion cheer-a");
    assert_eq!(cheer_class(2), "champion cheer-b");
    assert_eq!(cheer_class(3), "champion cheer-a");
}

#[test]
fn the_logo_is_the_champion_drawn_with_parts_that_move() {
    let html = render(|| rsx! { Harness { setup: Setup::new(), Logo { size: 48.0 } } });
    let start = html.find("<button class=\"logo\"").expect("the logo");
    let page = &html[start..start + html[start..].find("</button>").expect("its end")];
    for part in [
        "class=\"jump\"",
        "class=\"arm-l\"",
        "class=\"arm-r\"",
        "class=\"leg-l\"",
        "class=\"leg-r\"",
        "class=\"crown\"",
        "class=\"mouth\"",
    ] {
        assert!(page.contains(part), "{part}: {page}");
    }
    assert!(page.contains("width: 48px; height: 48px;"), "{page}");
    assert!(page.contains("aria-label=\"Make the champion cheer\""), "{page}");
    assert!(
        !page.contains(" id=\""),
        "shown more than once a page, so no ids: {page}"
    );
}
