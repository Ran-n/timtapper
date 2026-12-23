/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:49:54.455708
+ Revised: 	2026/12/23 00:59:27.313046
*/

//! The round editor's name suggestions: one per person, the most played first, filtered by what is typed and folded
//! the way Stats › Opponents folds names ("alex" offers "Alex Tester"). Names are fake.

use timtapper_events::NameCount;
use timtapper_stats::name_suggestions;

fn count(name: &str, member: Option<&str>, count: u32) -> NameCount {
    NameCount {
        name: name.into(),
        member: member.map(Into::into),
        count,
    }
}

#[test]
fn typing_a_folded_part_of_a_name_offers_it() {
    let names = [count("Alex Tester", None, 1), count("Sam Oak", None, 1)];
    assert_eq!(name_suggestions(&names, "alex", 8), ["Alex Tester"]);
    assert_eq!(name_suggestions(&names, "ÁLEX", 8), ["Alex Tester"]);
}

#[test]
fn the_most_played_come_first_and_a_limit_cuts_the_list() {
    let names = [count("Ann", None, 1), count("Bo", None, 4), count("Cy", None, 2)];
    assert_eq!(name_suggestions(&names, "", 2), ["Bo", "Cy"]);
}

#[test]
fn one_person_with_two_spellings_is_one_suggestion_in_the_most_used_spelling() {
    let names = [
        count("Dvořák", Some("77"), 1),
        count("Dvorak", Some("77"), 3),
        count("Dvorak Pete", None, 1),
    ];
    let offered = name_suggestions(&names, "dvo", 8);
    assert_eq!(offered, ["Dvorak", "Dvorak Pete"]);
}

#[test]
fn a_name_without_a_number_joins_the_one_number_its_name_belongs_to() {
    let names = [count("Eve", None, 2), count("Eve", Some("9"), 1)];
    assert_eq!(name_suggestions(&names, "eve", 8), ["Eve"]);
}

#[test]
fn nothing_matching_offers_nothing() {
    assert!(name_suggestions(&[count("Ann", None, 1)], "zz", 8).is_empty());
}
