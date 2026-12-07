/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 21:15:19.914971
+ Revised: 	2026/12/05 21:44:36.899774
*/

//! When a check is due, what is new, and which sets still need a date.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_catalog::{CHECK_INTERVAL_SECS, is_due, new_sources, undated_main_sets};

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn new_sources_are_the_remote_ids_not_known_sorted() {
    assert_eq!(
        new_sources(&set(&["OP-01"]), &set(&["OP-02", "OP-01", "EB-01"])),
        ["EB-01", "OP-02"]
    );
    assert!(new_sources(&set(&["OP-01", "X"]), &set(&["OP-01"])).is_empty());
    assert!(new_sources(&set(&[]), &set(&[])).is_empty());
}

#[test]
fn a_check_is_due_when_never_made_or_a_day_old() {
    let now = 1_800_000_000;
    assert!(is_due(None, now));
    assert!(is_due(Some(now - CHECK_INTERVAL_SECS), now));
    assert!(!is_due(Some(now - CHECK_INTERVAL_SECS + 1), now));
    assert!(!is_due(Some(now), now));
    assert!(
        !is_due(Some(now + 60), now),
        "a clock set back doesn't check every start"
    );
}

#[test]
fn undated_main_sets_are_the_main_sets_without_a_day_sorted_once() {
    let codes: Vec<String> = ["OP03", "OP01", "EB01", "OP03", "ST10"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let releases: BTreeMap<String, String> = [("OP01".to_owned(), "2022-12-02".to_owned())].into();
    assert_eq!(undated_main_sets(&codes, &releases), ["OP03"]);
    assert!(undated_main_sets(&[], &releases).is_empty());
}

#[test]
fn unix_seconds_name_their_utc_day() {
    use timtapper_catalog::day_from_unix;
    assert_eq!(day_from_unix(0), "1970-01-01");
    assert_eq!(day_from_unix(951_782_400), "2000-02-29");
    assert_eq!(day_from_unix(1_798_761_599), "2026-12-31");
    assert_eq!(day_from_unix(1_798_761_600), "2027-01-01");
    assert_eq!(day_from_unix(-1), "1969-12-31");
}
