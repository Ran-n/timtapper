/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:26.820951
+ Revised: 	2026/12/15 11:36:58.162773
*/

//! Switching a round's best-of, directly or through its kind, and the games that come and go with it.

use timtapper_events::{EventStore, GameResult, Kind, Refusal, RoundChange};

use crate::harness::{LEADERS, at, fresh, played, refusal, result, sample_event};

fn change_kind(kind: Kind) -> RoundChange {
    RoundChange {
        kind: Some(kind),
        ..RoundChange::default()
    }
}

#[test]
fn switching_the_best_of_adds_or_removes_games() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let r = store.add_round(ev.id, &played(LEADERS[1])).expect("added");
    let here = at(&ev, r.round_no);
    store.update_game(here, 1, &result(Some(GameResult::Win))).expect("won");
    let best_of = |n| RoundChange {
        best_of: Some(n),
        ..RoundChange::default()
    };
    let r = store.update_round(here, &best_of(3)).expect("bo3");
    let games: Vec<_> = r.games.iter().map(|g| (g.game_no, g.result)).collect();
    assert_eq!(games, [(1, Some(GameResult::Win)), (2, None), (3, None)]);
    let r = store.update_round(here, &best_of(1)).expect("bo1");
    let games: Vec<_> = r.games.iter().map(|g| (g.game_no, g.result)).collect();
    assert_eq!(games, [(1, Some(GameResult::Win))]);
}

#[test]
fn top_cut_brings_its_usual_best_of_unless_that_drops_games() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let r = store.add_round(ev.id, &played(LEADERS[1])).expect("added");
    let here = at(&ev, r.round_no);
    assert_eq!(
        store
            .update_round(here, &change_kind(Kind::TopCut))
            .expect("top")
            .best_of,
        3
    );
    assert_eq!(
        store
            .update_round(here, &change_kind(Kind::Swiss))
            .expect("swiss")
            .best_of,
        1,
        "empty games"
    );
    store.update_round(here, &change_kind(Kind::TopCut)).expect("top");
    store
        .update_game(here, 2, &result(Some(GameResult::Loss)))
        .expect("game 2");
    let r = store.update_round(here, &change_kind(Kind::Swiss)).expect("swiss");
    assert_eq!(
        (r.best_of, r.game(2).result),
        (3, Some(GameResult::Loss)),
        "game 2 is kept"
    );
}

#[test]
fn saving_the_same_kind_keeps_the_best_of() {
    // regression: a Swiss best of 3 saved with kind "swiss" became a best of 1
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let three = RoundChange {
        best_of: Some(3),
        ..RoundChange::default()
    };
    store.update_round(at(&ev, 4), &three).expect("bo3");
    assert_eq!(
        store
            .update_round(at(&ev, 4), &change_kind(Kind::Swiss))
            .expect("same")
            .best_of,
        3
    );
}

#[test]
fn an_explicit_best_of_that_drops_a_noted_game_needs_confirmation() {
    let (_dir, mut store) = fresh();
    let ev = sample_event(&mut store);
    let r = store.add_round(ev.id, &played(LEADERS[1])).expect("added");
    let here = at(&ev, r.round_no);
    store.update_round(here, &change_kind(Kind::TopCut)).expect("top");
    store
        .update_game(here, 2, &result(Some(GameResult::Loss)))
        .expect("game 2");
    let explicit = RoundChange {
        kind: Some(Kind::TopCut),
        best_of: Some(1),
        ..RoundChange::default()
    };
    // game 2 holds a result: a best-of of 1 is refused until the person confirms dropping it
    assert!(matches!(
        refusal(store.update_round(here, &explicit)),
        Refusal::NotedGamesWouldBeDropped
    ));
    let confirmed = RoundChange {
        drop_noted: true,
        ..explicit
    };
    assert_eq!(
        store.update_round(here, &confirmed).expect("explicit").best_of,
        1,
        "an explicit, confirmed best-of wins"
    );
}
