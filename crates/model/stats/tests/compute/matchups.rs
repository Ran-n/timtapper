/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:27.093754
+ Revised: 	2026/12/21 14:27:56.162814
*/

//! Matchups and the best and worst of them.

use timtapper_events::{Kind, Record};
use timtapper_stats::{Filters, MIN_MATCHUP_GAMES, best_and_worst, matchups};

use crate::builders::{L, W, ev, leader, rnd, won_lost};

fn results(opp: u32, from: u32, letters: &str) -> Vec<timtapper_events::Round> {
    (from..)
        .zip(letters.chars())
        .map(|(no, c)| won_lost(no, opp, if c == 'W' { W } else { L }))
        .collect()
}

#[test]
fn matchups_are_sorted_by_matches_then_win_rate() {
    let events = [ev(
        1,
        vec![
            rnd(1, 5, (W, Some(true), None), Kind::Swiss),
            rnd(2, 5, (L, Some(false), None), Kind::Swiss),
            won_lost(3, 6, W),
            won_lost(4, 7, L),
            won_lost(5, 5, W),
        ],
    )];
    let ms = matchups(&events, &Filters::default());
    let order: Vec<_> = ms.iter().map(|m| m.opponent.clone()).collect();
    assert_eq!(order, [Some(leader(5)), Some(leader(6)), Some(leader(7))]);
    assert_eq!(ms[0].record, Record { wins: 2, losses: 1 });
    assert_eq!(ms[0].first, Record { wins: 1, losses: 0 });
    assert_eq!(ms[0].second, Record { wins: 0, losses: 1 });
}

#[test]
fn best_and_worst_need_enough_matches() {
    let mut rounds = results(5, 1, "WWWL");
    rounds.extend(results(6, 5, "LLW"));
    let ms = matchups(&[ev(1, rounds)], &Filters::default());
    let (best, worst) = best_and_worst(&ms, MIN_MATCHUP_GAMES);
    assert_eq!(best.and_then(|m| m.opponent.clone()), Some(leader(5)));
    assert_eq!(worst.and_then(|m| m.opponent.clone()), Some(leader(6)));
    assert_eq!(
        best_and_worst(&ms, 4),
        (Some(&ms[0]), None),
        "only one eligible: no separate worst"
    );
    assert_eq!(best_and_worst(&ms, 10), (None, None));
}

/// The stand-in can be several leaders, so its record is nobody's best or worst.
#[test]
fn the_stand_in_is_never_the_best_or_the_worst_matchup() {
    let mut ms = matchups(&[ev(1, results(5, 1, "WWW"))], &Filters::default());
    ms[0].opponent = Some(timtapper_events::LeaderRef {
        code: timtapper_events::STAND_IN_CODE.into(),
        name: "Other leader".into(),
    });
    assert_eq!(best_and_worst(&ms, MIN_MATCHUP_GAMES), (None, None));
}

#[test]
fn matchups_at_the_same_rate_are_not_a_best_and_a_worst() {
    // regression: two 2-1 matchups showed one as the best and the other as the worst
    let mut rounds = results(5, 1, "WWL");
    rounds.extend(results(6, 4, "WLW"));
    let ms = matchups(&[ev(1, rounds)], &Filters::default());
    let (best, worst) = best_and_worst(&ms, MIN_MATCHUP_GAMES);
    assert!(best.is_some() && worst.is_none());
}

#[test]
fn on_equal_rates_more_matches_win_the_best_and_the_worst() {
    let mut rounds = results(5, 1, "WWLL");
    rounds.extend(results(6, 5, "WLL"));
    rounds.extend(results(7, 8, "WWWWWW"));
    rounds.extend(results(8, 14, "WWW"));
    let ms = matchups(&[ev(1, rounds)], &Filters::default());
    let (best, worst) = best_and_worst(&ms, MIN_MATCHUP_GAMES);
    assert_eq!(best.and_then(|m| m.opponent.clone()), Some(leader(7)), "6-0 over 3-0");
    assert_eq!(
        worst.and_then(|m| m.opponent.clone()),
        Some(leader(6)),
        "1-2 is below 2-2"
    );
}

#[test]
fn a_round_with_no_noted_opponent_is_no_matchup_and_never_the_best_or_the_worst() {
    // regression: "Best matchup: Unknown leader 4-0" when the rounds without a leader noted were 4-0; such rounds stay
    // in the records (see the summary tests) and get no matchup row, as there is no "unknown" leader to compare
    let mut rounds = results(9, 1, "WWWW");
    for round in &mut rounds {
        round.opponent = None;
    }
    rounds.extend(results(5, 5, "WLW"));
    rounds.extend(results(6, 8, "LLL"));
    let ms = matchups(&[ev(1, rounds)], &Filters::default());
    assert!(ms.iter().all(|m| m.opponent.is_some()), "no unknown row");
    assert_eq!(ms.len(), 2, "only the two noted leaders");
    let (best, worst) = best_and_worst(&ms, MIN_MATCHUP_GAMES);
    assert_eq!(best.and_then(|m| m.opponent.clone()), Some(leader(5)));
    assert_eq!(worst.and_then(|m| m.opponent.clone()), Some(leader(6)));
}
