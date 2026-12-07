/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.432195
+ Revised: 	2026/12/05 21:44:37.968950
*/

//! Suggested event names (`tests/events/test_naming.py`).

use proptest::prelude::*;
use timtapper_events::{numbered, suggest_name};

const TEMPLATE: &str = "Local #{n}";

#[test]
fn numbered_reads_the_number_where_the_template_puts_it() {
    let cases = [
        ("Local #{n}", "Local #3", Some(3)),
        ("Local #{n}", "Local #12", Some(12)),
        ("Local #{n}", "Local #", None),
        ("Local #{n}", "Local #3b", None),
        ("Local #{n}", "Sunday locals", None),
        ("Local #{n}", "Regional #3", None),
        ("En liña #{n}", "En liña #7", Some(7)),
        ("Event (#{n}).", "Event (#2).", Some(2)), // regex characters in a template are literal
        ("Event (#{n}).", "Event x#2).", None),
    ];
    for (template, name, expected) in cases {
        assert_eq!(numbered(template, name), expected, "{template} / {name}");
    }
}

#[test]
fn the_suggestion_is_past_both_the_count_and_the_highest_number() {
    let cases: [(&[&str], &str); 6] = [
        (&[], "Local #1"),
        (&["Local #1", "Local #2"], "Local #3"),
        (&["Sunday locals", "Store champs"], "Local #3"), // custom names still count
        (&["Local #1", "Local #3"], "Local #4"),          // #2 was deleted: no repeat of #3
        (&["Local #9"], "Local #10"),
        (&["Local #2", "Sunday locals"], "Local #3"),
    ];
    for (names, expected) in cases {
        assert_eq!(suggest_name("Local #{n}", names), expected, "{names:?}");
    }
}

#[test]
fn a_template_without_a_number_matches_nothing() {
    assert_eq!(numbered("Testing", "Testing"), None);
    assert_eq!(suggest_name("Testing", &["Testing"]), "Testing");
}

fn name() -> impl Strategy<Value = String> {
    prop_oneof![(1u32..=500).prop_map(|n| format!("Local #{n}")), ".{0,12}"]
}

proptest! {
    #[test]
    fn the_suggestion_is_never_a_name_in_use(names in prop::collection::vec(name(), 0..20)) {
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        // the template is a constant: prop_assert! would read its braces as a format string
        let suggested = suggest_name(TEMPLATE, &names);
        let number = numbered(TEMPLATE, &suggested).expect("numbered");
        prop_assert!(!names.contains(&suggested.as_str()));
        prop_assert!(number > names.len() as u64);
    }
}
