/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:34.261361
+ Revised: 	2026/12/13 19:48:11.201297
*/

//! Every text the code looks up exists in every language with the same placeholders, and the labels read as the
//! Python app's (`tests/test_i18n.py`).

mod coverage;
mod scan;

use std::collections::BTreeSet;

use timtapper_events::{Event, EventType, Projection};
use timtapper_i18n::{
    Lang, bracket_label, color_label, event_name_template, event_type_label, fill, pick, projection_label, ranks_label,
    simulated_top, standing_label,
};

/// The `{name}`s in a text.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect()
}

fn tr(lang: Lang) -> impl Fn(&str) -> String {
    move |s: &str| lang.translate(s)
}

#[test]
fn every_table_is_sorted_and_has_the_same_keys() {
    let keys = |lang: Lang| lang.table().into_iter().map(|(k, _)| k).collect::<Vec<_>>();
    for lang in Lang::ALL {
        let k = keys(lang);
        assert!(k.windows(2).all(|w| w[0] < w[1]), "{lang:?} is sorted, without repeats");
        assert_eq!(k, keys(Lang::Es), "{lang:?} has every text");
    }
}

#[test]
fn every_text_keeps_its_placeholders() {
    for lang in Lang::ALL {
        for (key, text) in lang.table() {
            assert_eq!(placeholders(key), placeholders(text), "{lang:?}: {key}");
        }
    }
}

#[test]
fn a_missing_text_falls_back_to_english() {
    assert_eq!(Lang::Es.translate("Events"), "Eventos");
    assert_eq!(Lang::Es.translate("not a key"), "not a key");
    assert_eq!(Lang::En.translate("Events"), "Events");
}

#[test]
fn the_saved_language_wins_then_the_system_one_then_english() {
    assert_eq!(pick(Some("gl"), Some("es-ES")), Lang::Gl);
    assert_eq!(pick(None, Some("es_ES.UTF-8")), Lang::Es);
    assert_eq!(pick(Some("xx"), Some("GL-es")), Lang::Gl);
    assert_eq!(pick(None, Some("fr-FR")), Lang::En);
    assert_eq!(pick(None, None), Lang::En);
    for lang in Lang::ALL {
        assert_eq!(Lang::from_code(lang.code()), Some(lang));
        assert!(!lang.native_name().is_empty());
    }
}

#[test]
fn event_type_labels_and_names_read_as_python() {
    let gl = tr(Lang::Gl);
    assert_eq!(event_type_label(&gl, "worlds"), "Mundial");
    assert_eq!(
        event_type_label(&gl, "pirates_party"),
        "Pirates Party",
        "official names stay in English"
    );
    assert_eq!(event_type_label(&gl, "bogus"), "Outro");
    assert_eq!(
        event_type_label(&gl, "online"),
        "Outro",
        "a dropped type reads as other"
    );
    assert_eq!(event_type_label(&tr(Lang::En), "extra_battle"), "Extra Grand Battle");
    assert_eq!(event_name_template(&tr(Lang::En), "locals"), "Local #{n}");
    assert_eq!(event_name_template(&gl, "regional"), "Rexional #{n}");
    assert_eq!(event_name_template(&tr(Lang::Es), "bogus"), "Evento #{n}");
}

#[test]
fn colour_labels_are_translated() {
    assert_eq!(color_label(&tr(Lang::Gl), "Red"), "Vermello");
    assert_eq!(color_label(&tr(Lang::Es), "Yellow"), "Amarillo");
    for (name, _) in timtapper_catalog::CARD_COLORS {
        assert_eq!(color_label(&tr(Lang::En), name), name);
    }
}

#[test]
fn standings_read_as_python() {
    let en = tr(Lang::En);
    assert_eq!(standing_label(&en, Some(3), Some(32)).as_deref(), Some("#3 of 32"));
    assert_eq!(standing_label(&en, Some(3), None).as_deref(), Some("#3"));
    assert_eq!(standing_label(&en, None, Some(32)).as_deref(), Some("32 players"));
    assert_eq!(standing_label(&en, None, None), None);
    assert_eq!(
        standing_label(&tr(Lang::Es), Some(1), Some(8)).as_deref(),
        Some("#1 de 8")
    );
    assert_eq!(
        standing_label(&tr(Lang::Gl), None, Some(16)).as_deref(),
        Some("16 xogadores")
    );
}

fn at((placement, dropped): (Option<u32>, bool)) -> Event {
    Event {
        id: 1,
        name: "Locals".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-12-02".into(),
        leader: None,
        notes: String::new(),
        rounds: vec![],
        placement,
        players: None,
        dropped,
        set_code: None,
    }
}

#[test]
fn placements_read_as_brackets() {
    let en = tr(Lang::En);
    let cases = [
        ((None, false), None),
        ((Some(1), false), Some("1st place")),
        ((Some(2), false), Some("2nd place")),
        ((Some(3), false), Some("Top 4")),
        ((Some(4), false), Some("Top 4")),
        ((Some(5), false), Some("Top 8")),
        ((Some(512), false), Some("Top 512")),
        ((Some(513), false), Some("Outside the top 512")),
        ((Some(3), true), Some("Dropped")),
        ((None, true), Some("Dropped")),
    ];
    for ((placement, dropped), expected) in cases {
        assert_eq!(
            bracket_label(&en, &at((placement, dropped))).as_deref(),
            expected,
            "{placement:?} {dropped}"
        );
    }
    assert_eq!(
        bracket_label(&tr(Lang::Es), &at((Some(1), false))).as_deref(),
        Some("1.º puesto")
    );
    assert_eq!(
        bracket_label(&tr(Lang::Gl), &at((Some(20), false))).as_deref(),
        Some("Top 32")
    );
}

#[test]
fn projections_name_the_bracket_their_middle_falls_in() {
    let en = tr(Lang::En);
    let line = |from, to, players| projection_label(&en, Projection { from, to, players });
    assert_eq!(line(1, 1, 8), "On track for the final · about #1 of 8");
    assert_eq!(line(2, 4, 8), "On track for Top 4 · about #2–#4 of 8");
    assert_eq!(line(20, 94, 300), "On track for Top 64 · about #20–#94 of 300");
    assert_eq!(
        line(500, 600, 900),
        "On track to finish outside the top 512 · about #500–#600 of 900"
    );
    assert_eq!(
        projection_label(
            &tr(Lang::Es),
            Projection {
                from: 20,
                to: 94,
                players: 300
            }
        ),
        "En camino al Top 64 · aprox. #20–#94 de 300"
    );
    assert!(
        projection_label(
            &tr(Lang::Gl),
            Projection {
                from: 1,
                to: 1,
                players: 8
            }
        )
        .contains("#1")
    );
}

#[test]
fn a_simulated_record_reads_as_its_top_and_ranks() {
    let en = tr(Lang::En);
    let p = |from, to, players| Projection { from, to, players };
    assert_eq!(simulated_top(&en, p(1, 1, 8)), "The final");
    assert_eq!(simulated_top(&en, p(2, 6, 32)), "Top 4");
    assert_eq!(simulated_top(&en, p(500, 600, 900)), "Outside the top 512");
    assert_eq!(ranks_label(&en, p(2, 6, 32)), "about #2–#6 of 32");
    assert_eq!(ranks_label(&en, p(1, 1, 8)), "about #1 of 8");
    assert_eq!(simulated_top(&tr(Lang::Es), p(1, 2, 8)), "La final");
    assert_eq!(simulated_top(&tr(Lang::Gl), p(500, 600, 900)), "Fóra do top 512");
}

#[test]
fn placeholders_are_filled_by_name() {
    assert_eq!(fill("{a} of {b}, {a}", &[("a", "1"), ("b", "2")]), "1 of 2, 1");
    assert_eq!(fill("no names", &[("a", "1")]), "no names");
}

#[test]
fn every_event_type_has_its_own_name_and_new_event_name() {
    let en = tr(Lang::En);
    for (key, label, template) in [
        ("testing", "Testing", "Testing #{n}"),
        ("pirates_party", "Pirates Party", "Pirates Party #{n}"),
        ("locals", "Locals", "Local #{n}"),
        ("release", "Release event", "Release #{n}"),
        ("sealed", "Sealed", "Sealed #{n}"),
        ("heroines_battle", "Heroines Battle", "Heroines Battle #{n}"),
        ("team", "Team battle", "Team battle #{n}"),
        ("store_championship", "Store Championship", "Store Championship #{n}"),
        ("treasure_cup", "Treasure Cup", "Treasure Cup #{n}"),
        ("flagship", "Flagship Battle", "Flagship #{n}"),
        ("extra_battle", "Extra Grand Battle", "Extra Battle #{n}"),
        ("regional", "Regional", "Regional #{n}"),
        ("national", "National", "National #{n}"),
        ("worlds", "World Championship", "Worlds #{n}"),
    ] {
        assert_eq!(event_type_label(&en, key), label, "{key}");
        assert_eq!(event_name_template(&en, key), template, "{key}");
    }
}

#[test]
fn each_language_is_named_in_itself() {
    let names: Vec<_> = Lang::ALL.iter().map(|lang| lang.native_name()).collect();
    assert_eq!(names, ["English", "Español", "Galego"]);
}

#[test]
fn a_text_marked_for_translation_is_returned_as_written() {
    assert_eq!(timtapper_i18n::to_translate("Events"), "Events");
}
