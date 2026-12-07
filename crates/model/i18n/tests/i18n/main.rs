/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 22:31:34.261361
+ Revised: 	2026/12/05 22:26:54.529696
*/

//! Every text the code looks up exists in every language with the same placeholders, and the labels read as the
//! Python app's (`tests/test_i18n.py`).

use std::{collections::BTreeSet, path::Path};

use timtapper_events::{Event, EventType};
use timtapper_i18n::{
    Lang, bracket_label, color_label, event_name_template, event_type_label, fill, pick, standing_label,
};

/// The `{name}`s in a text.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect()
}

/// String literals passed to `t(…)`, `tf(…)`, `tr(…)` or `translate(…)` in every crate's sources. A text looked up
/// through a variable is invisible to this scan, so the code passes every text to one of these at the call site.
fn used_keys() -> BTreeSet<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut keys = BTreeSet::new();
    let mut dirs = vec![crates];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)
            .expect("readable")
            .map(|e| e.expect("entry").path())
        {
            let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if entry.is_dir() && name != "target" && name != "locales" && name != "tests" {
                dirs.push(entry);
            } else if entry.extension().is_some_and(|e| e == "rs") {
                keys.extend(literals(&std::fs::read_to_string(&entry).expect("utf-8")));
            }
        }
    }
    keys
}

/// The first string argument of every `t(`, `tf(`, `tr(` and `translate(` call in `source`.
fn literals(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for call in ["t(\"", "tf(\"", "tr(\"", "translate(\""] {
        for (at, _) in source.match_indices(call) {
            let before = source[..at].chars().next_back().unwrap_or(' ');
            if before.is_alphanumeric() || before == '_' {
                continue;
            }
            let rest = &source[at + call.len()..];
            if let Some(end) = rest.find('"') {
                found.push(rest[..end].to_owned());
            }
        }
    }
    found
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
fn every_text_the_code_looks_up_is_translated() {
    let mut used = used_keys();
    for key in EventType::ALL {
        used.insert(event_type_label(&|s: &str| s.to_owned(), key));
        used.insert(event_name_template(&|s: &str| s.to_owned(), key));
    }
    used.extend(
        timtapper_catalog::CARD_COLORS
            .iter()
            .map(|(name, _)| (*name).to_owned()),
    );
    let known: BTreeSet<&str> = Lang::Es.table().into_iter().map(|(k, _)| k).collect();
    let missing: Vec<&String> = used.iter().filter(|k| !known.contains(k.as_str())).collect();
    assert!(missing.is_empty(), "missing from every table: {missing:?}");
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
fn placeholders_are_filled_by_name() {
    assert_eq!(fill("{a} of {b}, {a}", &[("a", "1"), ("b", "2")]), "1 of 2, 1");
    assert_eq!(fill("no names", &[("a", "1")]), "no names");
}
