/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 01:08:08.345850
+ Revised: 	2026/12/23 02:16:46.802056
*/

//! The stage of a main set: the structure decks after it, counted by release day, and the labels that show it.

use std::collections::BTreeMap;

use timtapper_catalog::{Bundled, parse_stage_label, stage_count, stage_label, stage_label_on, stage_on};

use crate::BUNDLED;

/// The release days of OP17, OP18 and OP19, the structure decks around OP18, and an extra booster that must not count.
fn releases() -> BTreeMap<String, String> {
    [
        ("OP17", "2026-08-28"),
        ("ST31", "2026-07-31"),
        ("OP18", "2026-11-20"),
        ("EB05", "2026-11-25"),
        ("ST37", "2026-12-18"),
        ("ST38", "2026-12-18"),
        ("OP19", "2027-03-05"),
        ("ST40", "2027-04-01"),
    ]
    .into_iter()
    .map(|(code, day)| (code.to_owned(), day.to_owned()))
    .collect()
}

#[test]
fn before_any_structure_deck_after_the_set_the_stage_is_zero() {
    assert_eq!(stage_on("2026-11-20", "OP18", &releases()), Some(0));
    assert_eq!(stage_on("2026-12-17", "OP18", &releases()), Some(0));
}

#[test]
fn on_the_structure_deck_day_the_stage_is_one_and_the_two_decks_count_once() {
    assert_eq!(stage_on("2026-12-18", "OP18", &releases()), Some(1));
}

#[test]
fn a_structure_deck_dated_after_the_next_main_set_does_not_count_for_the_previous_one() {
    assert_eq!(stage_count("OP18", &releases()), Some(1), "ST40 is after OP19");
    assert_eq!(stage_on("2027-04-02", "OP18", &releases()), Some(1));
}

#[test]
fn a_second_structure_deck_day_makes_stage_two() {
    let mut dated = releases();
    dated.insert("ST39".to_owned(), "2027-01-10".to_owned());
    assert_eq!(stage_on("2027-01-10", "OP18", &dated), Some(2));
    assert_eq!(stage_on("2027-01-09", "OP18", &dated), Some(1));
}

#[test]
fn a_structure_deck_on_the_set_day_is_not_a_stage_of_it() {
    let mut dated = releases();
    dated.insert("ST30".to_owned(), "2026-11-20".to_owned());
    assert_eq!(stage_on("2026-11-20", "OP18", &dated), Some(0));
}

#[test]
fn extra_boosters_do_not_count() {
    assert_eq!(stage_count("OP18", &releases()), Some(1), "EB05 is not a stage");
}

#[test]
fn no_date_or_no_structure_deck_date_means_no_stage() {
    assert_eq!(stage_on("2026-12-18", "OP99", &releases()), None, "undated set");
    let without: BTreeMap<String, String> = [("OP18".to_owned(), "2026-11-20".to_owned())].into();
    assert_eq!(stage_on("2026-12-18", "OP18", &without), None, "no ST dates known");
}

#[test]
fn labels_show_the_stage_and_the_main_set_plainly() {
    assert_eq!(stage_label("OP18", Some(1)), "OP18.1");
    assert_eq!(stage_label("OP18", Some(0)), "OP18");
    assert_eq!(stage_label("OP18", None), "OP18");
    assert_eq!(stage_label_on("2026-12-18", "OP18", &releases()), "OP18.1");
    assert_eq!(stage_label_on("2026-11-21", "OP18", &releases()), "OP18");
}

#[test]
fn a_label_reads_back_to_its_set_and_stage() {
    assert_eq!(parse_stage_label("OP18.1"), ("OP18".to_owned(), Some(1)));
    assert_eq!(
        parse_stage_label("OP18"),
        ("OP18".to_owned(), None),
        "an old filter is the whole set"
    );
    assert_eq!(parse_stage_label("OP18.0"), ("OP18.0".to_owned(), None));
    assert_eq!(parse_stage_label("OP18.x"), ("OP18.x".to_owned(), None));
    assert_eq!(parse_stage_label("1.2"), ("1.2".to_owned(), None), "not a set code");
}

#[test]
fn the_bundled_release_dates_make_op18_one_from_the_structure_decks_on_the_day() {
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    assert_eq!(stage_label_on("2026-12-17", "OP18", &bundled.releases), "OP18");
    assert_eq!(stage_label_on("2026-12-18", "OP18", &bundled.releases), "OP18.1");
    assert_eq!(stage_count("OP18", &bundled.releases), Some(1));
}
