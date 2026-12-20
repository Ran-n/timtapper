/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.739899
+ Revised: 	2026/12/20 17:15:17.255209
*/

//! Searching and filtering leaders, set order, main sets and the set an event was played in.

use std::collections::BTreeMap;

use proptest::prelude::*;
use timtapper_catalog::{
    Bundled, LeaderFilter, filter_leaders, is_main_set, search, set_codes, set_on, sort_set_codes,
};

use crate::{BUNDLED, leader};

fn catalogue() -> Vec<timtapper_catalog::Leader> {
    vec![
        leader(1, "OP01-001", "Roronoa Zoro", &["Red"]),
        leader(2, "OP01-002", "Trafalgar Law", &["Red", "Green"]),
        leader(3, "ST10-001", "Trafalgar Law", &["Red", "Purple"]),
        leader(4, "EB01-001", "Kouzuki Oden", &["Green"]),
    ]
}

fn ids(leaders: &[&timtapper_catalog::Leader]) -> Vec<i64> {
    leaders.iter().map(|l| l.id).collect()
}

#[test]
fn search_matches_every_word_in_name_code_or_colour_ignoring_case() {
    let all = catalogue();
    assert_eq!(ids(&search(&all, "")), [1, 2, 3, 4]);
    assert_eq!(ids(&search(&all, "  ")), [1, 2, 3, 4]);
    assert_eq!(ids(&search(&all, "law")), [2, 3]);
    assert_eq!(ids(&search(&all, "LAW purple")), [3]);
    assert_eq!(ids(&search(&all, "op01")), [1, 2]);
    assert_eq!(ids(&search(&all, "green")), [2, 4]);
    assert!(search(&all, "nobody").is_empty());
}

#[test]
fn filters_combine_search_every_colour_and_the_set_keeping_order() {
    let all = catalogue();
    let filter = |query: &str, colors: &[&str], set: Option<&str>| LeaderFilter {
        query: query.into(),
        colors: colors.iter().map(|c| (*c).to_owned()).collect(),
        set_code: set.map(Into::into),
    };
    assert_eq!(ids(&filter_leaders(&all, &filter("", &["Red"], None))), [1, 2, 3]);
    assert_eq!(ids(&filter_leaders(&all, &filter("", &["Red", "Green"], None))), [2]);
    assert_eq!(ids(&filter_leaders(&all, &filter("", &[], Some("ST10")))), [3]);
    assert_eq!(ids(&filter_leaders(&all, &filter("law", &["Red"], Some("OP01")))), [2]);
    assert_eq!(
        ids(&filter_leaders(&all, &filter("law", &[], Some("")))),
        ids(&search(&all, "law"))
    );
}

#[test]
fn labels_and_short_names() {
    let law = leader(2, "OP01-002", "Trafalgar Law", &["Red"]);
    assert_eq!(law.label(), "Trafalgar Law · OP01-002");
    assert_eq!(law.short_name(), "Trafalgar Law");
    assert_eq!(
        leader(5, "OP01-060", "Donquixote Doflamingo", &["Blue"]).short_name(),
        "Doflamingo"
    );
    assert_eq!(
        leader(6, "OP05-060", "Eustass\"Captain\"Kid", &["Red"]).short_name(),
        "Kid"
    );
}

#[test]
fn set_codes_sort_newest_main_sets_first_then_extra_starter_promo_other_and_unparsable() {
    let codes = [
        "ST01", "OP02", "PRB01", "EB01", "OP10", "XY3", "weird", "OP02", "ST10", "EB02",
    ];
    assert_eq!(
        sort_set_codes(codes),
        ["OP10", "OP02", "EB02", "EB01", "ST10", "ST01", "PRB01", "XY3", "weird"]
    );
    assert_eq!(set_codes(&catalogue()), ["OP01", "EB01", "ST10"]);
}

#[test]
fn a_code_of_digits_alone_has_no_prefix_and_sorts_with_the_unparsable_ones() {
    assert_eq!(sort_set_codes(["123", "XY3", "weird"]), ["XY3", "123", "weird"]);
    assert!(!is_main_set("01"));
}

#[test]
fn only_op_sets_are_main_sets() {
    for (code, main) in [
        ("OP01", true),
        ("OP16", true),
        ("EB01", false),
        ("ST10", false),
        ("PRB01", false),
        ("OP", false),
        ("P", false),
    ] {
        assert_eq!(is_main_set(code), main, "{code}");
    }
}

fn dates(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(c, d)| ((*c).to_owned(), (*d).to_owned())).collect()
}

fn owned(codes: &[&str]) -> Vec<String> {
    codes.iter().map(|c| (*c).to_owned()).collect()
}

#[test]
fn an_event_is_in_the_newest_main_set_out_by_its_day() {
    let codes = owned(&["OP01", "OP02", "EB01", "ST10"]);
    let releases = dates(&[("OP01", "2022-12-02"), ("OP02", "2023-03-10"), ("EB01", "2024-05-03")]);
    assert_eq!(set_on("2022-12-01", &codes, &releases), None);
    assert_eq!(set_on("2022-12-02", &codes, &releases).as_deref(), Some("OP01"));
    assert_eq!(set_on("2023-03-09", &codes, &releases).as_deref(), Some("OP01"));
    assert_eq!(
        set_on("2024-06-01", &codes, &releases).as_deref(),
        Some("OP02"),
        "an extra booster joins OP02"
    );
}

#[test]
fn without_dates_the_newest_set_and_without_sets_none() {
    let codes = owned(&["OP01", "OP03", "EB01"]);
    assert_eq!(set_on("2026-01-01", &codes, &BTreeMap::new()).as_deref(), Some("OP03"));
    assert_eq!(set_on("2026-01-01", &[], &BTreeMap::new()), None);
    let outside = dates(&[("OP09", "2024-01-01")]);
    assert_eq!(
        set_on("2026-01-01", &codes, &outside).as_deref(),
        Some("OP03"),
        "dates of sets not in the list"
    );
}

#[test]
fn the_bundled_dates_put_every_main_set_on_its_own_release_day() {
    let bundled = Bundled::parse(BUNDLED).expect("parses");
    let codes: Vec<String> = bundled.leaders.iter().map(|l| l.set_code.clone()).collect();
    for (code, day) in bundled
        .releases
        .iter()
        .filter(|(c, _)| is_main_set(c) && codes.contains(c))
    {
        assert_eq!(
            set_on(day, &codes, &bundled.releases).as_ref(),
            Some(code),
            "{code} out {day}"
        );
    }
}

proptest! {
    #[test]
    fn set_on_never_goes_back_in_time(a in 0u32..3000, b in 0u32..3000) {
        let bundled = Bundled::parse(BUNDLED).expect("parses");
        let codes: Vec<String> = bundled.leaders.iter().map(|l| l.set_code.clone()).collect();
        let day = |n: u32| timtapper_catalog::day_from_unix(1_640_995_200 + i64::from(n) * 86_400);
        let (early, late) = (day(a.min(b)), day(a.max(b)));
        let at = |d: &str| set_on(d, &codes, &bundled.releases).and_then(|c| bundled.releases.get(&c).cloned());
        prop_assert!(at(&early) <= at(&late));
    }
}

#[test]
fn a_code_is_parsed_only_as_letters_then_digits() {
    assert_eq!(
        sort_set_codes(["123", "OP+1", "OP", "OP01"]),
        ["OP01", "123", "OP", "OP+1"]
    );
}

#[test]
fn of_two_main_sets_out_the_same_day_the_newer_one_is_taken() {
    let codes = owned(&["OP02", "OP03"]);
    let releases = dates(&[("OP02", "2023-03-10"), ("OP03", "2023-03-10")]);
    assert_eq!(set_on("2023-04-01", &codes, &releases).as_deref(), Some("OP03"));
}

#[test]
fn the_stand_in_has_a_card_code_but_no_set_to_filter_by_and_a_label_without_its_code() {
    let record = timtapper_catalog::stand_in();
    assert!(timtapper_catalog::is_card_code(&record.code), "backups take it");
    let mut all = catalogue();
    all.push(timtapper_catalog::Leader {
        id: 99,
        code: record.code,
        name: record.name,
        set_code: Some(record.set_code),
        colors: record.colors,
    });
    assert_eq!(set_codes(&all), ["OP01", "EB01", "ST10"]);
    assert_eq!(all.pop().expect("pushed").label(), "Other leader");
}
