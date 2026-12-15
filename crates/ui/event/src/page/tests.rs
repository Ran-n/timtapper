/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/14 19:24:16.612740
+ Revised: 	2026/12/14 20:45:41.246027
*/

//! The opened rounds kept per event, the latest shown first.

use std::collections::BTreeSet;

use crate::open_rounds::{KEPT_EVENTS, kept_open_rounds, open_rounds_key};

#[test]
fn each_events_opened_rounds_come_back_for_it_alone() {
    let kept = open_rounds_key(None, 7, &BTreeSet::from([1, 3]));
    assert_eq!(kept, "7:1,3");
    let kept = open_rounds_key(Some(&kept), 8, &BTreeSet::from([2]));
    assert_eq!(kept, "8:2;7:1,3", "the latest shown first");
    assert_eq!(kept_open_rounds(Some(&kept), 7), BTreeSet::from([1, 3]));
    assert_eq!(kept_open_rounds(Some(&kept), 8), BTreeSet::from([2]));
    assert!(
        kept_open_rounds(Some(&kept), 9).is_empty(),
        "another event starts folded"
    );
    let closed = open_rounds_key(Some(&kept), 7, &BTreeSet::new());
    assert_eq!(closed, "8:2", "an event with nothing open is left out");
}

#[test]
fn only_the_latest_events_are_kept() {
    let mut kept = String::new();
    for event in 0..100 {
        kept = open_rounds_key(Some(&kept), event, &BTreeSet::from([1]));
    }
    assert_eq!(kept.split(';').count(), KEPT_EVENTS);
    assert_eq!(kept_open_rounds(Some(&kept), 99), BTreeSet::from([1]));
    assert!(kept_open_rounds(Some(&kept), 0).is_empty());
}

#[test]
fn nothing_kept_or_a_mangled_value_opens_nothing() {
    assert!(kept_open_rounds(None, 7).is_empty());
    assert!(kept_open_rounds(Some(""), 7).is_empty());
    assert!(kept_open_rounds(Some("seven:1"), 7).is_empty());
    assert_eq!(kept_open_rounds(Some("7:1,x,4"), 7), BTreeSet::from([1, 4]));
    assert_eq!(open_rounds_key(Some("junk;;8"), 7, &BTreeSet::new()), "");
}
