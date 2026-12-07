/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.898282
+ Revised: 	2026/12/05 21:44:40.257191
*/

//! A best of 3 counts once as a match and per game below it.

use proptest::prelude::*;
use timtapper_events::{GameResult, Kind, Record};
use timtapper_stats::{Filters, matchups, summarize};

use crate::builders::{L, Played, W, bo3, ev, leader, rnd, won_lost};

fn rec(wins: usize, losses: usize) -> Record {
    Record { wins, losses }
}

#[test]
fn a_best_of_three_counts_once_in_the_record_and_per_game_below() {
    // won 2-1: game 1 lost going first (you chose: higher seed), game 2 won going second (you chose: you lost
    // game 1), game 3 won going first (they chose: you won game 2)
    let rounds = vec![
        bo3(
            1,
            5,
            &[
                (L, Some(true), Some(true)),
                (W, Some(false), None),
                (W, Some(true), None),
            ],
            Kind::TopCut,
        ),
        rnd(2, 6, (L, Some(true), Some(false)), Kind::Swiss),
    ];
    let events = [ev(1, rounds)];
    let s = summarize(&events, &Filters::default());
    assert_eq!(s.record, rec(1, 1), "matches");
    assert_eq!(s.games, rec(2, 2));
    assert_eq!((s.first, s.second), (rec(1, 2), rec(1, 0)));
    assert_eq!((s.chose, s.opp_chose), (rec(1, 1), rec(1, 1)));
    assert_eq!(
        (s.die_won, s.die_lost),
        (rec(0, 0), rec(0, 1)),
        "only the Swiss game was decided by a die"
    );
    assert_eq!(s.recent, [GameResult::Win, GameResult::Loss]);
    let ms = matchups(&events, &Filters::default());
    let m5 = ms.iter().find(|m| m.opponent == Some(leader(5))).expect("leader 5");
    assert_eq!((m5.record, m5.first, m5.second), (rec(1, 0), rec(1, 1), rec(1, 0)));
}

#[test]
fn an_unfinished_best_of_three_counts_its_games_but_no_match() {
    let s = summarize(
        &[ev(1, vec![bo3(1, 5, &[(W, Some(true), Some(true))], Kind::TopCut)])],
        &Filters::default(),
    );
    assert_eq!((s.record, s.games, s.events), (rec(0, 0), rec(1, 0), 0));
}

#[test]
fn game_one_of_a_swiss_best_of_three_is_decided_by_the_die() {
    let r = bo3(1, 5, &[(W, Some(true), Some(true)), (W, Some(true), None)], Kind::Swiss);
    let s = summarize(&[ev(1, vec![r])], &Filters::default());
    assert_eq!(
        s.die_won,
        rec(1, 0),
        "game 1 only: game 2's chooser comes from game 1's result"
    );
}

#[test]
fn an_events_game_record_counts_games() {
    let e = ev(
        1,
        vec![
            bo3(1, 5, &[(W, None, None), (L, None, None), (W, None, None)], Kind::TopCut),
            won_lost(2, 6, L),
        ],
    );
    assert_eq!(e.games_record(), rec(2, 2));
}

fn played() -> impl Strategy<Value = Played> {
    let result = prop_oneof![Just(W), Just(L), Just(None)];
    let tri = || prop_oneof![Just(None), Just(Some(true)), Just(Some(false))];
    (result, tri(), tri())
}

proptest! {
    #[test]
    fn a_best_of_three_never_counts_more_than_one_match(gs in prop::collection::vec(played(), 3), top_cut in any::<bool>()) {
        let kind = if top_cut { Kind::TopCut } else { Kind::Swiss };
        let r = bo3(1, 5, &gs, kind);
        let decided = r.result().is_some();
        let s = summarize(&[ev(1, vec![r])], &Filters::default());
        prop_assert_eq!(s.record.games(), usize::from(decided));
        prop_assert_eq!(s.games.games(), gs.iter().filter(|g| g.0.is_some()).count());
        prop_assert!(s.first.games() + s.second.games() <= s.games.games());
        prop_assert!(s.chose.games() + s.opp_chose.games() <= s.games.games());
        prop_assert!(s.die_won.games() + s.die_lost.games() <= usize::from(!top_cut));
    }
}
