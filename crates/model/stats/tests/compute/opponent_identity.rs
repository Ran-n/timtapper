/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:20:16.397667
+ Revised: 	2026/12/22 19:33:18.425524
*/

//! Who one person is across rounds: the member number, the folded name, and the name shared by two member numbers.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_stats::{Filters, OpponentKey, fold_name, members_by_name, opponent_key, opponents};

use crate::builders::{L, W, ev, named, won_lost};

fn index(pairs: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    pairs
        .iter()
        .map(|(name, numbers)| ((*name).to_owned(), numbers.iter().map(|n| (*n).to_owned()).collect()))
        .collect()
}

#[test]
fn one_member_number_is_one_person_whatever_the_spelling() {
    let events = [ev(
        1,
        vec![
            named(won_lost(1, 5, W), "Alex Tester", Some("1001")),
            named(won_lost(2, 6, L), "Alex T.", Some("1001")),
        ],
    )];
    let list = opponents(&events, &Filters::default());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].key, OpponentKey::Member("1001".into()));
    assert_eq!(list[0].name, "Alex T.", "the newest spelling");
    assert_eq!(list[0].record.label(), "1-1");
}

#[test]
fn names_that_fold_alike_are_one_person_without_a_member_number() {
    let events = [ev(
        1,
        vec![
            named(won_lost(1, 5, W), "Alex Tester", None),
            named(won_lost(2, 6, W), "alex  tester", None),
            named(won_lost(3, 7, L), "Álex Tester ", None),
        ],
    )];
    let list = opponents(&events, &Filters::default());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].key, OpponentKey::Name("alex tester".into()));
    assert_eq!(list[0].name, "Álex Tester", "the newest spelling, trimmed");
    assert_eq!(list[0].record.label(), "2-1");
}

#[test]
fn a_nameless_member_number_round_joins_the_one_member_its_name_belongs_to() {
    let events = [ev(
        1,
        vec![
            named(won_lost(1, 5, W), "Kim Lee", Some("77")),
            named(won_lost(2, 6, L), "kim  LEE", None),
        ],
    )];
    let list = opponents(&events, &Filters::default());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].key, OpponentKey::Member("77".into()));
    assert_eq!(list[0].name, "kim  LEE");
}

#[test]
fn a_name_shared_by_two_member_numbers_is_not_joined() {
    let events = [ev(
        1,
        vec![
            named(won_lost(1, 5, W), "Sam", Some("1")),
            named(won_lost(2, 6, W), "Sam", Some("2")),
            named(won_lost(3, 7, L), "Sam", None),
        ],
    )];
    let list = opponents(&events, &Filters::default());
    assert_eq!(list.len(), 3);
    assert!(
        list.iter()
            .any(|o| o.key == OpponentKey::Name("sam".into()) && o.record.label() == "0-1")
    );
}

#[test]
fn a_member_number_is_known_from_every_event_not_only_the_filtered_ones() {
    let events = [
        ev(1, vec![named(won_lost(1, 5, W), "Mo", Some("5"))]),
        ev(2, vec![named(won_lost(1, 5, W), "Mo", None)]),
    ];
    let members = members_by_name(&events);
    assert_eq!(members.get("mo").map(BTreeSet::len), Some(1));
    let list = opponents(&events, &Filters::default());
    assert_eq!(list.len(), 1, "the unnumbered round joins the numbered one");
}

#[test]
fn opponent_key_follows_the_identity_rules() {
    let members = index(&[("alex tester", &["1001"]), ("sam", &["1", "2"])]);
    assert_eq!(
        opponent_key(Some("12"), "whatever", &members),
        OpponentKey::Member("12".into())
    );
    assert_eq!(
        opponent_key(Some("  "), "alex tester", &members),
        OpponentKey::Member("1001".into()),
        "a blank member number is no number"
    );
    assert_eq!(opponent_key(None, "sam", &members), OpponentKey::Name("sam".into()));
    assert_eq!(
        opponent_key(None, "nobody", &members),
        OpponentKey::Name("nobody".into())
    );
}

#[test]
fn fold_name_trims_collapses_and_drops_accents() {
    assert_eq!(fold_name("  Álex   Tester "), "alex tester");
    assert_eq!(fold_name("Alex Tester"), fold_name("alex\tTESTER"));
}
