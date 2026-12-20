/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:34.261361
+ Revised: 	2026/12/20 12:27:07.546520
*/

//! Every text the code looks up exists in every language with the same placeholders, and the labels read as the
//! Python app's (`tests/test_i18n.py`).

mod coverage;
mod labels;
mod scan;

use std::collections::BTreeSet;

use timtapper_i18n::{Lang, event_name_template, event_type_label, fill, pick};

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
fn an_unreadable_release_answer_reads_as_version_information() {
    assert_eq!(
        Lang::Es.translate("the release's answer couldn't be read"),
        "no se pudo leer la información de la versión"
    );
    assert_eq!(
        Lang::Gl.translate("the release's answer couldn't be read"),
        "non se puido ler a información da versión"
    );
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
        ("store_treasure_cup", "Store Treasure Cup", "Store Treasure Cup #{n}"),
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
