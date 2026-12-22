/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.862392
+ Revised: 	2026/12/23 00:17:57.513771
*/

//! The leader picker (the Python app's (1.5.0) `tests/ui/test_leader_picker.py`): opened from a screen, it lists the
//! catalogue most played first, opens with the search, colours and set it was left with and hands the pick back. Typing
//! and dot taps narrow through `timtapper_catalog::filter_leaders`, whose cases the catalog crate's tests cover; here
//! the sheet itself.

use timtapper_catalog::{Leader, LeaderStore};
use timtapper_i18n::Lang;
use timtapper_ui_shared::{Action, PickRequest};

use crate::harness::{after, leader, with_event};

fn open(h: &crate::harness::Hands, on_pick: impl Fn(Leader) + 'static) {
    h.picker.open(PickRequest {
        title: "Opponent's leader".into(),
        scope: None,
        on_pick: Action::new(on_pick),
    });
}

#[test]
fn the_sheet_lists_every_leader_with_six_colour_dots_and_the_sets() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup, id, |h| open(h, |_| {}));
    assert!(html.contains("data-testid=\"leader-picker\""), "{html}");
    assert!(
        html.contains("class=\"sheet-title\" id=\"leader-picker-sheet-title\">Opponent"),
        "{html}"
    );
    for code in ["OP01-001", "OP01-060", "OP01-024", "OP05-001"] {
        assert!(html.contains(&format!("pick-{code}")), "{code}");
    }
    assert_eq!(html.matches("class=\"color-dot\"").count(), 6);
    assert!(html.contains("data-testid=\"set-filter-option-OP05\""), "{html}");
}

#[test]
fn search_hint_is_short_enough_for_a_narrow_phone() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup, id, |h| open(h, |_| {}));
    assert!(html.contains("placeholder=\"Name, code or color\""), "{html}");
    for lang in [Lang::Es, Lang::Gl] {
        assert!(lang.translate("Name, code or color").chars().count() <= 26);
    }
}

#[test]
fn dot_names_are_translated() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup.clone().speaking(Lang::Es), id, |h| open(h, |_| {}));
    assert!(
        html.contains(&format!("title=\"{}\"", Lang::Es.translate("Red"))),
        "{html}"
    );
}

#[test]
fn every_dot_has_its_colour_and_a_readable_check() {
    for (color, hex) in timtapper_catalog::CARD_COLORS {
        assert!(hex.starts_with('#') && hex.len() == 7, "{color}");
    }
}

#[test]
fn a_pick_calls_back_and_closes_the_sheet() {
    let (setup, id) = with_event("Locals");
    let store = setup.store.clone();
    let html = after(&setup, id, move |h| {
        let edits = h.edits.clone();
        open(h, move |picked| {
            edits.add_round(timtapper_events::Kind::Swiss, Some(picked.code));
        });
        h.picker.pick(leader(&store, "OP01-024"));
        assert_eq!(h.picker.showing(), None);
    });
    assert!(!html.contains("data-testid=\"leader-picker\""));
    assert_eq!(crate::harness::stored(&setup, id).rounds.len(), 1);
}

#[test]
fn a_dismissed_sheet_picks_nothing_and_every_opening_starts_clean() {
    let (setup, id) = with_event("Locals");
    let html = after(&setup, id, |h| {
        let edits = h.edits.clone();
        open(h, move |picked| {
            edits.add_round(timtapper_events::Kind::Swiss, Some(picked.code));
        });
        h.picker.dismiss();
        open(h, |_| {});
    });
    assert_eq!(crate::harness::stored(&setup, id).rounds.len(), 0);
    assert!(
        !html.contains("color-dot chosen") && html.contains("data-testid=\"leader-search\""),
        "{html}"
    );
}

#[test]
fn the_most_played_opponent_comes_first() {
    let (setup, id) = with_event("Locals");
    let mut store = setup.store.clone();
    let new = timtapper_events::NewRound {
        opponent: Some("OP05-001".into()),
        kind: timtapper_events::Kind::Swiss,
        best_of: None,
    };
    timtapper_events::EventStore::add_round(&mut store, id, &new).expect("added");
    let html = after(&setup, id, |h| open(h, |_| {}));
    let kid = html.find("pick-OP05-001").expect("listed");
    let zoro = html.find("pick-OP01-001").expect("listed");
    assert!(kid < zoro, "a leader you played against comes before the rest");
}

/// The catalogue with the stand-in installed, as the app has it.
fn with_stand_in(lang: Lang) -> (timtapper_ui_shared::test_support::Setup, i64) {
    let (mut setup, id) = with_event("Locals");
    setup.lang = lang;
    setup
        .store
        .clone()
        .upsert_leaders(&[timtapper_catalog::stand_in()])
        .expect("installs");
    (setup, id)
}

#[test]
fn the_stand_in_is_under_the_list_without_its_code_or_a_set_of_its_own() {
    let (setup, id) = with_stand_in(Lang::En);
    let html = after(&setup, id, |h| open(h, |_| {}));
    let at = html.find("stand-in-leader").expect("offered");
    assert!(
        html.rfind("data-testid=\"pick-").expect("leaders") < at,
        "after every leader"
    );
    assert!(
        html.contains("Other leader") && html.contains("Not listed yet?"),
        "{html}"
    );
    assert!(!html.contains("OTHER"), "{html}");
}

#[test]
fn the_stand_in_is_offered_in_the_persons_language() {
    for (lang, name) in [(Lang::Es, "Otro líder"), (Lang::Gl, "Outro líder")] {
        let (setup, id) = with_stand_in(lang);
        let html = after(&setup, id, |h| open(h, |_| {}));
        assert!(html.contains(name) && !html.contains("Other leader"), "{html}");
    }
}
