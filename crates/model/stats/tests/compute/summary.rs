/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:27.141136
+ Revised: 	2026/12/23 02:16:39.422807
*/

//! The summary, the percent text, games in order and own leaders.

use proptest::prelude::*;
use timtapper_events::GameResult::{Loss, Win};
use timtapper_events::{Event, GameResult, Kind, Record};
use timtapper_stats::{Filters, RECENT_FORM, games, matchups, own_leaders, percent, summarize};

use crate::builders::{L, W, bye, ev, leader, of_type, rnd, won_lost};

const ALL: Filters = Filters {
    own_leader: None,
    event_type: None,
    query: String::new(),
    set_code: None,
    stage: None,
};

fn rec(wins: usize, losses: usize) -> Record {
    Record { wins, losses }
}

#[test]
fn percent_rounds_halves_up() {
    let cases = [
        (None, "—"),
        (Some(0.0), "0%"),
        (Some(0.666), "67%"),
        (Some(1.0), "100%"),
        (Some(5.0 / 8.0), "63%"), // half-to-even rounding showed 62%
        (Some(1.0 / 8.0), "13%"),
        (Some(3.0 / 8.0), "38%"),
        (Some(0.285), "29%"), // 0.285 * 100 is 28.499999…
    ];
    for (rate, text) in cases {
        assert_eq!(percent(rate), text, "{rate:?}");
    }
}

#[test]
fn an_events_record_skips_pending_rounds() {
    let e = ev(1, vec![won_lost(1, 2, W), won_lost(2, 3, None), won_lost(3, 2, L)]);
    assert_eq!(e.record(), rec(1, 1));
}

#[test]
fn games_are_filtered_and_in_the_order_played() {
    let events = vec![
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            date: "2026-02-01".into(),
            ..ev(2, vec![won_lost(1, 5, L)])
        },
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            leader: Some(leader(2)),
            event_type: of_type("treasure_cup"),
            ..ev(1, vec![won_lost(2, 6, W), won_lost(1, 5, W)])
        },
    ];
    let results = |f: &Filters| games(&events, f).iter().map(|g| g.result).collect::<Vec<_>>();
    assert_eq!(results(&ALL), [Win, Win, Loss]);
    let opponents: Vec<_> = games(&events, &ALL).into_iter().map(|g| g.opponent).collect();
    assert_eq!(opponents, [Some(leader(5)), Some(leader(6)), Some(leader(5))]);
    let own = |n| Filters {
        own_leader: Some(leader(n).code),
        ..Filters::default()
    };
    assert_eq!(results(&own(1)), [Loss]);
    let cup = Filters {
        event_type: Some(of_type("treasure_cup")),
        ..Filters::default()
    };
    assert_eq!(results(&cup), [Win, Win]);
    let none = Filters {
        event_type: Some(of_type("locals")),
        ..own(2)
    };
    assert!(games(&events, &none).is_empty());
}

#[test]
fn the_summary_splits_turn_order_and_the_die() {
    let events = vec![
        ev(
            1,
            vec![
                rnd(1, 5, (W, Some(true), Some(true)), Kind::Swiss),
                rnd(2, 6, (L, Some(false), Some(false)), Kind::Swiss),
                rnd(3, 5, (W, Some(false), Some(true)), Kind::Swiss),
                won_lost(4, 7, None),
            ],
        ),
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            date: "2026-02-01".into(),
            ..ev(2, vec![rnd(1, 5, (L, Some(true), None), Kind::Swiss)])
        },
    ];
    let s = summarize(&events, &ALL);
    assert_eq!(s.record, rec(2, 2));
    assert_eq!((s.first, s.second), (rec(1, 1), rec(1, 1)));
    assert_eq!((s.die_won, s.die_lost), (rec(2, 0), rec(0, 1)));
    assert_eq!(s.recent, [Win, Loss, Win, Loss]);
    assert_eq!(s.events, 2);
}

#[test]
fn an_empty_summary() {
    let s = summarize(&[], &ALL);
    assert_eq!(s.record.games(), 0);
    assert!(s.recent.is_empty());
    assert_eq!((s.best, s.worst, s.events), (None, None, 0));
}

#[test]
fn recent_form_keeps_the_last_ten() {
    let results = [L; 5].into_iter().chain([W; RECENT_FORM]);
    let rounds = (1..).zip(results).map(|(no, r)| won_lost(no, 5, r)).collect();
    let s = summarize(&[ev(1, rounds)], &ALL);
    assert_eq!(s.recent, vec![GameResult::Win; RECENT_FORM]);
}

#[test]
fn own_leaders_most_used_first() {
    let events = vec![
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            leader: Some(leader(3)),
            ..ev(1, vec![])
        },
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            leader: Some(leader(4)),
            ..ev(2, vec![])
        },
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            leader: Some(leader(4)),
            ..ev(3, vec![])
        },
        Event {
            source: timtapper_events::Source::Manual,
            tcg_plus_event_id: None,
            refreshed_at: None,
            user_set: std::collections::BTreeSet::default(),
            leader: None,
            ..ev(4, vec![])
        },
    ];
    assert_eq!(own_leaders(&events), [leader(4).code, leader(3).code]);
}

#[test]
fn a_bye_wins_the_events_standing_but_stays_out_of_the_stats() {
    let e = ev(1, vec![won_lost(1, 5, W), bye(2), won_lost(3, 6, L)]);
    assert_eq!(e.record(), rec(2, 1), "the standing: a bye is a win");
    let s = summarize(std::slice::from_ref(&e), &ALL);
    assert_eq!(
        (s.record, s.byes, s.games),
        (rec(1, 1), 1, rec(1, 1)),
        "nothing was played in it"
    );
    let opponents: Vec<_> = matchups(&[e], &ALL).into_iter().map(|m| m.opponent).collect();
    assert_eq!(opponents, [Some(leader(5)), Some(leader(6))]);
}

fn result() -> impl Strategy<Value = Option<GameResult>> {
    prop_oneof![Just(W), Just(L), Just(None)]
}

fn tristate() -> impl Strategy<Value = Option<bool>> {
    prop_oneof![Just(None), Just(Some(true)), Just(Some(false))]
}

proptest! {
    #[test]
    fn the_splits_partition_the_record(
        results in prop::collection::vec(result(), 0..40),
        firsts in prop::collection::vec(tristate(), 40),
    ) {
        let rounds: Vec<_> = (0u32..)
            .zip(&results)
            .map(|(i, r)| rnd(i + 1, i % 4 + 1, (*r, firsts[i as usize], None), Kind::Swiss))
            .collect();
        let events = [ev(1, rounds)];
        let s = summarize(&events, &ALL);
        let decided = results.iter().filter(|r| r.is_some()).count();
        prop_assert_eq!(s.record.games(), decided);
        prop_assert!(s.first.games() + s.second.games() <= s.record.games());
        prop_assert_eq!(matchups(&events, &ALL).iter().map(|m| m.record.games()).sum::<usize>(), s.record.games());
        if let Some(rate) = s.record.win_rate() {
            prop_assert!((0.0..=1.0).contains(&rate));
        }
        prop_assert_eq!(s.recent.len(), decided.min(RECENT_FORM));
    }

    #[test]
    fn percent_is_within_half_a_point(wins in 0u32..=60, extra in 1u32..=60) {
        let played = wins + extra;
        let exact = f64::from(wins) * 100.0 / f64::from(played);
        let shown: f64 = percent(Some(f64::from(wins) / f64::from(played))).trim_end_matches('%').parse().expect("a number");
        prop_assert!(shown - 0.5 <= exact && exact < shown + 0.5);
    }
}
