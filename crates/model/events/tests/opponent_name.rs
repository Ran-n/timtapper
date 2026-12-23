/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 00:48:45.592462
+ Revised: 	2026/12/23 00:59:26.889603
*/

//! The opponent's name of a round (item 47): the change trims it, blank clears it, a name past 120 characters is
//! refused, and a name that really changes is marked as the person's. Names are fake.

use std::collections::BTreeSet;

use timtapper_events::{
    Game, GameResult, Kind, LeaderRef, OPPONENT_NAME_MAX, Refusal, Round, RoundChange, RoundField, Source,
    checked_opponent_name, plan_round_change,
};

/// A manual Swiss round against "Donquixote", named `name`.
fn round(name: Option<&str>) -> Round {
    Round {
        round_no: 1,
        kind: Kind::Swiss,
        opponent: Some(LeaderRef {
            code: "OP01-060".into(),
            name: "Donquixote".into(),
        }),
        best_of: 1,
        notes: String::new(),
        games: vec![Game {
            game_no: 1,
            result: Some(GameResult::Win),
            ..Game::default()
        }],
        source: Source::Manual,
        table_no: None,
        opponent_name: name.map(str::to_owned),
        opponent_member: None,
        user_set: BTreeSet::new(),
    }
}

fn named(name: &str) -> RoundChange {
    RoundChange {
        opponent_name: Some(name.to_owned()),
        ..RoundChange::default()
    }
}

#[test]
fn a_typed_name_is_trimmed_and_kept_in_the_plan() {
    let plan = plan_round_change(&round(None), &named("  Alex Tester  ")).expect("planned");
    assert_eq!(plan.opponent_name, Some(Some("Alex Tester".to_owned())));
}

#[test]
fn a_blank_name_clears_it() {
    let plan = plan_round_change(&round(Some("Alex")), &named("   ")).expect("planned");
    assert_eq!(plan.opponent_name, Some(None));
}

#[test]
fn a_change_without_a_name_leaves_the_name_alone() {
    let plan = plan_round_change(&round(Some("Alex")), &RoundChange::default()).expect("planned");
    assert_eq!(plan.opponent_name, None);
}

#[test]
fn a_name_of_exactly_the_limit_is_kept_and_one_past_it_is_refused() {
    let longest = "a".repeat(OPPONENT_NAME_MAX);
    assert_eq!(checked_opponent_name(&longest), Ok(Some(longest.clone())));
    let too_long = format!("{longest}b");
    assert_eq!(checked_opponent_name(&too_long), Err(Refusal::OpponentNameTooLong));
    assert_eq!(
        plan_round_change(&round(None), &named(&too_long)),
        Err(Refusal::OpponentNameTooLong)
    );
}

#[test]
fn the_limit_counts_characters_not_bytes() {
    let accented = "é".repeat(OPPONENT_NAME_MAX);
    assert_eq!(checked_opponent_name(&accented), Ok(Some(accented.clone())));
}

#[test]
fn a_name_that_changes_is_marked_and_one_that_stays_is_not() {
    let now = round(Some("Alex Tester"));
    let same = plan_round_change(&now, &named("Alex Tester")).expect("planned");
    assert!(
        !named("Alex Tester")
            .touched(&now, &same)
            .contains(&RoundField::OpponentName)
    );
    let changed = plan_round_change(&now, &named("Alex  Tester!")).expect("planned");
    assert!(
        named("Alex  Tester!")
            .touched(&now, &changed)
            .contains(&RoundField::OpponentName)
    );
}

#[test]
fn a_cleared_name_is_marked_too() {
    let now = round(Some("Alex Tester"));
    let change = named("");
    let plan = plan_round_change(&now, &change).expect("planned");
    assert!(change.touched(&now, &plan).contains(&RoundField::OpponentName));
}

#[test]
fn the_field_has_its_stored_key_and_reads_back() {
    assert_eq!(RoundField::OpponentName.key(), "opponent_name");
    assert_eq!(RoundField::from_key("opponent_name"), Some(RoundField::OpponentName));
    assert!(RoundField::ALL.contains(&RoundField::OpponentName));
}
