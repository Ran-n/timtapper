/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/05 22:13:57.959684
+ Revised: 	2026/12/25 00:04:28.902233
*/

//! The rounds: rows, cycling badges, adding and deleting (the Python app's (1.5.0) `tests/ui/test_event_view.py`).

use timtapper_events::{EventStore, GameChange, GameResult, Kind, NewRound, RoundAt, RoundChange};
use timtapper_ui_event::{RESULT_CYCLE, TRISTATE_CYCLE, next_in, next_kind};
use timtapper_ui_shared::test_support::Setup;

use crate::harness::{after, leader, page, stored, with_event};

fn add(setup: &Setup, id: i64, kind: Kind, opponent: Option<&str>) {
    let new = NewRound {
        opponent: opponent.map(str::to_owned),
        kind,
        best_of: None,
    };
    setup.store.clone().add_round(id, &new).expect("added");
}

fn at(id: i64, round_no: u32) -> RoundAt {
    RoundAt { event_id: id, round_no }
}

#[test]
fn rounds_start_collapsed_even_when_pending() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = page(&setup, id);
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("data-testid=\"round-notes\""));
}

#[test]
fn empty_event_hint() {
    let (setup, id) = with_event("Locals");
    assert!(page(&setup, id).contains("No rounds yet — add one when you sit down to play."));
}

#[test]
fn a_round_row_shows_the_short_name_die_turn_and_result() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = page(&setup, id);
    assert!(html.contains(">R1<") && html.contains(">Doflamingo<"), "{html}");
    for slot in ["die-cycle", "turn-cycle", "result-cycle"] {
        assert!(html.contains(&format!("data-testid=\"{slot}\"")), "{slot}");
    }
    assert!(
        html.contains("title=\"Die roll — tap to change\""),
        "every badge says what a tap does"
    );
    // the title is only a tooltip: the name a screen reader reads is the same text
    assert!(html.contains("aria-label=\"Die roll — tap to change\""), "{html}");
}

#[test]
fn next_steps_and_wraps_and_restarts_on_unknown() {
    assert_eq!(next_in(None, &RESULT_CYCLE), Some(GameResult::Win));
    assert_eq!(next_in(Some(GameResult::Win), &RESULT_CYCLE), Some(GameResult::Loss));
    assert_eq!(next_in(Some(GameResult::Loss), &RESULT_CYCLE), None);
    assert_eq!(next_in(Some(false), &TRISTATE_CYCLE), None);
    assert_eq!(next_in(7, &[1, 2, 3]), 1, "an unknown value starts over");
}

#[test]
fn a_known_badge_says_its_value_before_what_a_tap_does() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = after(&setup, id, |h| {
        let change = GameChange {
            result: Some(Some(GameResult::Win)),
            went_first: Some(Some(false)),
            chose_turn: Some(Some(true)),
        };
        h.edits.game(1, 1, &change);
    });
    for name in [
        "Win · Result — tap to change",
        "Went 2nd · Turn order — tap to change",
        "Won die roll · Die roll — tap to change",
    ] {
        assert!(html.contains(&format!("aria-label=\"{name}\"")), "{name}: {html}");
    }
}

#[test]
fn result_turn_and_die_are_saved_per_game() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = after(&setup, id, |h| {
        let change = GameChange {
            result: Some(Some(GameResult::Win)),
            went_first: Some(Some(true)),
            chose_turn: Some(Some(false)),
        };
        h.edits.game(1, 1, &change);
    });
    let game = stored(&setup, id).rounds[0].game(1);
    assert_eq!(
        (game.result, game.went_first, game.chose_turn),
        (Some(GameResult::Win), Some(true), Some(false))
    );
    assert!(
        html.contains("data-testid=\"die-face-1\""),
        "a lost die shows one pip: {html}"
    );
    assert!(html.contains(">W<"));
}

#[test]
fn a_refused_cycle_shows_an_error_and_keeps_the_game() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = after(&setup, id, |h| {
        h.edits.game(
            1,
            3,
            &GameChange {
                result: Some(Some(GameResult::Win)),
                ..GameChange::default()
            },
        );
    });
    assert!(html.contains("game 3 is not part of a best of 1"), "{html}");
    assert_eq!(stored(&setup, id).rounds[0].games.len(), 1);
}

#[test]
fn round_notes_save_and_show_on_the_row() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    let html = after(&setup, id, |h| {
        h.edits.round(
            1,
            &RoundChange {
                notes: Some("Misplayed turn 4".into()),
                ..RoundChange::default()
            },
        );
    });
    assert_eq!(stored(&setup, id).rounds[0].notes, "Misplayed turn 4");
    assert!(html.contains("data-testid=\"row-notes\">Misplayed turn 4<"), "{html}");
}

#[test]
fn delete_round_after_confirmation_and_cancel_keeps_it() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    for (yes, left) in [(false, 1), (true, 0)] {
        after(&setup, id, move |h| {
            let confirmer = h.confirmer;
            let edits = h.edits.clone();
            confirmer.ask(timtapper_ui_shared::Question {
                title: "Delete round 1?".into(),
                body: String::new(),
                confirm: "Delete".into(),
                cancel: "Cancel".into(),
                on_yes: timtapper_ui_shared::Action::new(move |()| {
                    assert!(edits.delete_round(1), "the round is deleted");
                }),
            });
            if yes {
                confirmer.answer_yes();
            } else {
                confirmer.answer_no();
            }
        });
        assert_eq!(stored(&setup, id).rounds.len(), left);
    }
}

#[test]
fn add_round_via_picker_and_a_bye_without_one() {
    let (setup, id) = with_event("Locals");
    let store = setup.store.clone();
    after(&setup, id, move |h| {
        h.edits
            .add_round(next_kind(&h.event), Some(leader(&store, "OP01-024").code));
        h.edits.add_round(Kind::Bye, None);
    });
    let rounds = stored(&setup, id).rounds;
    assert_eq!(rounds.len(), 2);
    assert_eq!(rounds[0].opponent.as_ref().map(|o| o.code.as_str()), Some("OP01-024"));
    assert_eq!((rounds[1].kind, rounds[1].opponent.is_none()), (Kind::Bye, true));
}

#[test]
fn a_new_round_continues_the_top_cut() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Swiss, Some("OP01-060"));
    assert_eq!(next_kind(&stored(&setup, id)), Kind::Swiss);
    add(&setup, id, Kind::TopCut, Some("OP01-024"));
    assert_eq!(next_kind(&stored(&setup, id)), Kind::TopCut);
    add(&setup, id, Kind::Bye, None);
    assert_eq!(next_kind(&stored(&setup, id)), Kind::Swiss, "a bye is a Swiss round");
}

#[test]
fn a_bye_shows_the_joker_and_its_automatic_win() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::Bye, None);
    let html = page(&setup, id);
    assert!(
        html.contains("bye-portrait") && html.contains("Automatic win") && html.contains("bye-result"),
        "{html}"
    );
}

#[test]
fn a_best_of_3_row_shows_each_games_badges_and_the_score() {
    let (setup, id) = with_event("Locals");
    add(&setup, id, Kind::TopCut, Some("OP01-060"));
    let mut store = setup.store.clone();
    for (no, result) in [(1, GameResult::Win), (2, GameResult::Loss), (3, GameResult::Win)] {
        store
            .update_game(
                at(id, 1),
                no,
                &GameChange {
                    result: Some(Some(result)),
                    ..GameChange::default()
                },
            )
            .expect("saved");
    }
    let html = page(&setup, id);
    assert!(
        html.contains(">2-1<") && html.contains("data-testid=\"game-3\""),
        "{html}"
    );
    assert!(html.contains("data-testid=\"top-cut-tag\">TC<"));
    assert!(
        html.contains("g2-chooser-cycle"),
        "later games show who chose by the rule"
    );
}

#[test]
fn delete_event_after_confirmation() {
    let (setup, id) = with_event("Locals");
    after(&setup, id, move |h| {
        let edits = h.edits.clone();
        h.confirmer.ask(timtapper_ui_shared::Question {
            title: String::new(),
            body: String::new(),
            confirm: String::new(),
            cancel: String::new(),
            on_yes: timtapper_ui_shared::Action::new(move |()| {
                assert!(edits.guard(|s| s.delete_event(id)));
            }),
        });
        h.confirmer.answer_yes();
    });
    assert!(setup.store.event(id).is_err());
}
