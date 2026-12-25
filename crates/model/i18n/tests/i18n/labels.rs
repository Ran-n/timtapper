/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:58:38.088405
+ Revised: 	2026/12/25 17:59:57.759694
*/

//! The labels the translated tables produce: event types and names, colours, standings, brackets, projections and the
//! simulated record (the Python app's `tests/test_i18n.py` labels).

use timtapper_events::{Event, EventType};
use timtapper_i18n::{Lang, bracket_label, color_label, event_name_template, event_type_label, standing_label};

use super::tr;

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
        source: timtapper_events::Source::Manual,
        tcg_plus_event_id: None,
        refreshed_at: None,
        user_set: std::collections::BTreeSet::default(),
        id: 1,
        name: "Locals".into(),
        event_type: EventType::from_key("locals").expect("a type"),
        date: "2026-12-02".into(),
        leader: None,
        notes: String::new(),
        store: String::new(),
        rounds: vec![],
        placement,
        players: None,
        dropped,
        finished: false,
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
