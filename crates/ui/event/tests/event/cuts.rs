/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.486495
+ Revised: 	2026/12/15 15:01:54.052226
*/

//! Changing a round's kind or best-of, and asking before noted games are dropped (the Python app's (1.5.0)
//! `tests/ui/test_event_view.py`).

use timtapper_events::{EventStore, GameChange, GameResult, Kind, NewRound, RoundAt, RoundChange};
use timtapper_ui_shared::test_support::Setup;

use crate::harness::{after, leader, stored, with_event};

fn round(setup: &Setup, id: i64, kind: Kind) {
    let new = NewRound {
        opponent: Some("OP01-060".into()),
        kind,
        best_of: None,
    };
    setup.store.clone().add_round(id, &new).expect("added");
}

fn note_game(setup: &Setup, id: i64, game_no: u8) {
    let at = RoundAt {
        event_id: id,
        round_no: 1,
    };
    let change = GameChange {
        result: Some(Some(GameResult::Win)),
        ..GameChange::default()
    };
    setup.store.clone().update_game(at, game_no, &change).expect("noted");
}

#[test]
fn the_best_of_switch_turns_a_round_into_a_best_of_3_and_back() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::Swiss);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            3,
            RoundChange {
                best_of: Some(3),
                ..RoundChange::default()
            },
        );
    });
    assert_eq!(stored(&setup, id).rounds[0].best_of, 3);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            1,
            RoundChange {
                best_of: Some(1),
                ..RoundChange::default()
            },
        );
    });
    assert_eq!(stored(&setup, id).rounds[0].best_of, 1);
}

#[test]
fn a_best_of_1_that_would_drop_noted_games_asks_first() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::TopCut);
    note_game(&setup, id, 2);
    let html = after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            1,
            RoundChange {
                best_of: Some(1),
                ..RoundChange::default()
            },
        );
        assert_eq!(h.confirmer.asking().as_deref(), Some("Remove noted games?"));
    });
    assert!(
        html.contains("Round 1: the games this change drops hold results or turn orders"),
        "{html}"
    );
    assert_eq!(
        stored(&setup, id).rounds[0].best_of,
        3,
        "nothing changes until answered"
    );
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            1,
            RoundChange {
                best_of: Some(1),
                ..RoundChange::default()
            },
        );
        h.confirmer.answer_yes();
    });
    assert_eq!(stored(&setup, id).rounds[0].best_of, 1);
}

#[test]
fn a_best_of_1_with_nothing_noted_past_game_1_needs_no_asking() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::TopCut);
    note_game(&setup, id, 1);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            1,
            RoundChange {
                best_of: Some(1),
                ..RoundChange::default()
            },
        );
        assert_eq!(h.confirmer.asking(), None);
    });
    assert_eq!(stored(&setup, id).rounds[0].best_of, 1);
}

#[test]
fn making_a_round_a_bye_and_back() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::Swiss);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            0,
            RoundChange {
                kind: Some(Kind::Bye),
                ..RoundChange::default()
            },
        );
    });
    let bye = &stored(&setup, id).rounds[0];
    assert_eq!(
        (bye.kind, bye.opponent.is_none(), bye.games.len()),
        (Kind::Bye, true, 0)
    );
    let store = setup.store.clone();
    after(&setup, id, move |h| {
        let opponent = leader(&store, "OP01-024").code;
        h.edits.round(
            1,
            &RoundChange {
                kind: Some(Kind::Swiss),
                opponent: Some(Some(opponent)),
                ..RoundChange::default()
            },
        );
    });
    let back = &stored(&setup, id).rounds[0];
    assert_eq!(
        (back.kind, back.opponent.as_ref().map(|o| o.code.as_str())),
        (Kind::Swiss, Some("OP01-024"))
    );
}

#[test]
fn a_bye_from_a_round_with_noted_games_asks_first() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::Swiss);
    note_game(&setup, id, 1);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            0,
            RoundChange {
                kind: Some(Kind::Bye),
                ..RoundChange::default()
            },
        );
        assert!(h.confirmer.asking().is_some());
        h.confirmer.answer_no();
    });
    assert_eq!(stored(&setup, id).rounds[0].kind, Kind::Swiss);
}

#[test]
fn top_cut_to_swiss_keeps_noted_games_without_asking() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::TopCut);
    note_game(&setup, id, 2);
    after(&setup, id, |h| {
        let r = &h.event.rounds[0];
        h.edits.cut_round(
            r,
            r.best_of,
            RoundChange {
                kind: Some(Kind::Swiss),
                ..RoundChange::default()
            },
        );
        assert_eq!(h.confirmer.asking(), None);
    });
    let r = &stored(&setup, id).rounds[0];
    assert_eq!(
        (r.kind, r.best_of, r.game(2).result),
        (Kind::Swiss, 3, Some(GameResult::Win))
    );
}

#[test]
fn a_top_cut_best_of_1_asks_who_chose_instead_of_the_die() {
    let (setup, id) = with_event("Locals");
    round(&setup, id, Kind::TopCut);
    after(&setup, id, |h| {
        h.edits.cut_round(
            &h.event.rounds[0],
            1,
            RoundChange {
                best_of: Some(1),
                ..RoundChange::default()
            },
        );
    });
    let html = crate::harness::page(&setup, id);
    assert!(
        html.contains("data-testid=\"chooser-cycle\"") && !html.contains("data-testid=\"die-cycle\""),
        "{html}"
    );
}
