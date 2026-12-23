/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:20:18.797647
+ Revised: 	2026/12/23 00:59:23.352670
*/

//! The Opponents list: the order, best of 3 counted once, byes and unfinished rounds left out, the filters, and each
//! person's rounds and last game.

use timtapper_events::{Event, Kind};
use timtapper_stats::{Filters, OpponentStats, any_named, opponents};

use crate::builders::{L, W, bo3, bye, ev, leader, named, of_type, rnd, won_lost};

fn names(list: &[OpponentStats]) -> Vec<&str> {
    list.iter().map(|o| o.name.as_str()).collect()
}

#[test]
fn rows_order_by_matches_then_win_rate_then_name() {
    let events = [ev(
        1,
        vec![
            named(won_lost(1, 1, W), "Ann", Some("1")),
            named(won_lost(2, 1, W), "Ann", Some("1")),
            named(won_lost(3, 2, W), "Cy", Some("2")),
            named(won_lost(4, 2, L), "Cy", Some("2")),
            named(won_lost(5, 3, W), "Dee", Some("3")),
            named(won_lost(6, 4, L), "Ben", Some("4")),
        ],
    )];
    let list = opponents(&events, &Filters::default());
    assert_eq!(names(&list), ["Ann", "Cy", "Dee", "Ben"]);
}

#[test]
fn a_best_of_three_is_one_match() {
    let round = named(
        bo3(1, 5, &[(W, None, None), (L, None, None), (W, None, None)], Kind::TopCut),
        "Eve",
        Some("9"),
    );
    let list = opponents(&[ev(1, vec![round])], &Filters::default());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].record.label(), "1-0");
    assert_eq!(list[0].rounds.len(), 1);
}

#[test]
fn byes_nameless_and_unfinished_rounds_are_left_out() {
    let events = [ev(
        1,
        vec![
            named(bye(1), "Ghost", None),
            won_lost(2, 5, W),
            named(rnd(3, 5, (None, None, None), Kind::Swiss), "Pending", None),
        ],
    )];
    assert!(opponents(&events, &Filters::default()).is_empty());
    assert!(
        !any_named(&[ev(1, vec![named(bye(1), "Ghost", None)])]),
        "a bye's name doesn't count"
    );
}

#[test]
fn any_named_sees_a_name_on_a_played_round() {
    assert!(any_named(&[ev(1, vec![named(won_lost(1, 5, W), "Ann", None)])]));
    assert!(!any_named(&[ev(1, vec![won_lost(1, 5, W)])]));
}

#[test]
fn the_filters_apply() {
    let locals = ev(1, vec![named(won_lost(1, 5, W), "Ann", Some("1"))]);
    let regional = Event {
        event_type: of_type("regional"),
        ..ev(2, vec![named(won_lost(1, 5, L), "Bo", Some("2"))])
    };
    let filters = Filters {
        event_type: Some(of_type("regional")),
        ..Filters::default()
    };
    let list = opponents(&[locals, regional], &filters);
    assert_eq!(names(&list), ["Bo"]);
}

#[test]
fn last_played_and_the_rounds_newest_first() {
    let first = ev(1, vec![named(won_lost(1, 5, W), "Ann", Some("1"))]);
    let later = Event {
        name: "Later".into(),
        date: "2026-03-05".into(),
        ..ev(2, vec![named(won_lost(1, 6, L), "Ann", Some("1"))])
    };
    let list = opponents(&[first, later], &Filters::default());
    assert_eq!(list.len(), 1);
    let ann = &list[0];
    assert_eq!(ann.last_played, "2026-03-05");
    assert_eq!(ann.rounds.len(), 2);
    assert_eq!(ann.rounds[0].event_name, "Later");
    assert_eq!(ann.rounds[0].date, "2026-03-05");
    assert_eq!(ann.rounds[0].leader, Some(leader(6)));
    assert_eq!(ann.rounds[1].event_name, "e1");
}

#[test]
fn a_round_added_by_hand_with_a_typed_name_is_a_person_in_the_list() {
    let mut manual = won_lost(1, 1, W);
    manual.opponent_name = Some("Gus Typed".into());
    let list = opponents(&[ev(1, vec![manual])], &Filters::default());
    assert_eq!(names(&list), ["Gus Typed"]);
    assert_eq!(list[0].record.label(), "1-0");
}
