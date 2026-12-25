/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:33:11.783285
+ Revised: 	2026/12/25 17:59:59.140862
*/

//! A list searched, narrowed and ordered.

use timtapper_events::{GameResult, Record};
use timtapper_stats::{ListKey, Listing, Order, arranged};

type Row = (&'static str, usize, usize, &'static str);

const ROWS: [Row; 4] = [
    ("Álex", 3, 3, "2026-01-05"),
    ("Bea", 2, 0, "2026-01-01"),
    ("Carlos", 1, 0, "2026-01-09"),
    ("Dani", 0, 2, "2026-01-03"),
];

fn names(listing: &Listing) -> Vec<&'static str> {
    let key = |row: &Row| ListKey {
        text: row.0.to_owned(),
        record: Record::of(
            std::iter::repeat_n(GameResult::Win, row.1).chain(std::iter::repeat_n(GameResult::Loss, row.2)),
        ),
        last_played: row.3.to_owned(),
    };
    arranged(ROWS.to_vec(), listing, key)
        .into_iter()
        .map(|row| row.0)
        .collect()
}

fn ordered(order: Order) -> Vec<&'static str> {
    names(&Listing {
        order,
        ..Listing::default()
    })
}

#[test]
fn each_order_puts_its_own_first() {
    assert_eq!(ordered(Order::MostPlayed), ["Álex", "Bea", "Dani", "Carlos"]);
    assert_eq!(
        ordered(Order::BestRate),
        ["Bea", "Carlos", "Álex", "Dani"],
        "2-0 before 1-0"
    );
    assert_eq!(ordered(Order::WorstRate), ["Dani", "Álex", "Bea", "Carlos"]);
    assert_eq!(ordered(Order::Recent), ["Carlos", "Álex", "Dani", "Bea"]);
}

#[test]
fn a_search_ignores_case_accents_and_spaces_around_it() {
    let listing = Listing {
        query: " ALE ".into(),
        ..Listing::default()
    };
    assert!(listing.narrows());
    assert_eq!(names(&listing), ["Álex"]);
}

#[test]
fn a_minimum_drops_the_rows_with_fewer_matches() {
    let listing = Listing {
        at_least: 2,
        order: Order::BestRate,
        ..Listing::default()
    };
    assert!(listing.narrows());
    assert_eq!(names(&listing), ["Bea", "Álex", "Dani"]);
    assert!(!Listing::default().narrows());
}

#[test]
fn every_order_reads_back_from_its_key() {
    for order in Order::ALL {
        assert_eq!(Order::from_key(order.key()), Some(order));
    }
    assert_eq!(Order::from_key("junk"), None);
}
