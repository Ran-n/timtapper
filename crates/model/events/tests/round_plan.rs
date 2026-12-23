/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 16:08:37.926897
+ Revised: 	2026/12/23 00:59:22.055163
*/

//! What adding or changing a round does to its opponent, kind, best-of and games.

use timtapper_events::{
    Game, GameResult, Kind, LeaderRef, NewRound, Refusal, Round, RoundChange, RoundPlan, plan_new_round,
    plan_round_change,
};

const OPPONENT: &str = "OP01-060";

fn new(kind: Kind, opponent: Option<&str>, best_of: Option<u8>) -> NewRound {
    NewRound {
        opponent: opponent.map(str::to_owned),
        kind,
        best_of,
    }
}

fn plan(opponent: Option<&str>, kind: Kind, best_of: u8, games: Option<u8>) -> RoundPlan {
    RoundPlan {
        opponent: opponent.map(str::to_owned),
        kind,
        best_of,
        games,
        opponent_name: None,
    }
}

/// A round of `kind` and `best_of` with its empty games; `noted` games have a result.
fn round(kind: Kind, best_of: u8, noted: &[u8]) -> Round {
    let games = if kind == Kind::Bye { 0 } else { best_of };
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind,
        opponent: (kind != Kind::Bye).then(|| LeaderRef {
            code: OPPONENT.into(),
            name: "Donquixote".into(),
        }),
        best_of,
        notes: String::new(),
        games: (1..=games)
            .map(|game_no| Game {
                game_no,
                result: noted.contains(&game_no).then_some(GameResult::Win),
                ..Game::default()
            })
            .collect(),
    }
}

#[test]
fn a_new_round_gets_its_kinds_usual_best_of_and_that_many_games() {
    let swiss = plan_new_round(&new(Kind::Swiss, Some(OPPONENT), None));
    assert_eq!(swiss, Ok(plan(Some(OPPONENT), Kind::Swiss, 1, Some(1))));
    let top_cut = plan_new_round(&new(Kind::TopCut, Some(OPPONENT), None));
    assert_eq!(top_cut, Ok(plan(Some(OPPONENT), Kind::TopCut, 3, Some(3))));
    let chosen = plan_new_round(&new(Kind::Swiss, Some(OPPONENT), Some(3)));
    assert_eq!(chosen, Ok(plan(Some(OPPONENT), Kind::Swiss, 3, Some(3))));
}

#[test]
fn a_new_bye_has_no_opponent_and_no_games() {
    assert_eq!(
        plan_new_round(&new(Kind::Bye, None, None)),
        Ok(plan(None, Kind::Bye, 1, Some(0)))
    );
    assert_eq!(
        plan_new_round(&new(Kind::Bye, Some(OPPONENT), None)),
        Err(Refusal::ByeHasNoOpponent)
    );
}

#[test]
fn a_new_played_round_needs_an_opponent_and_a_best_of_the_rules_allow() {
    assert_eq!(
        plan_new_round(&new(Kind::Swiss, None, None)),
        Err(Refusal::OpponentRequired)
    );
    assert_eq!(
        plan_new_round(&new(Kind::Swiss, Some(OPPONENT), Some(2))),
        Err(Refusal::InvalidBestOf)
    );
}

#[test]
fn swiss_to_top_cut_takes_the_top_cuts_best_of() {
    let change = RoundChange {
        kind: Some(Kind::TopCut),
        ..RoundChange::default()
    };
    let planned = plan_round_change(&round(Kind::Swiss, 1, &[1]), &change);
    assert_eq!(planned, Ok(plan(Some(OPPONENT), Kind::TopCut, 3, Some(3))));
}

#[test]
fn top_cut_to_swiss_takes_swiss_best_of_unless_that_drops_noted_games() {
    let change = RoundChange {
        kind: Some(Kind::Swiss),
        ..RoundChange::default()
    };
    let unplayed = plan_round_change(&round(Kind::TopCut, 3, &[1]), &change);
    assert_eq!(unplayed, Ok(plan(Some(OPPONENT), Kind::Swiss, 1, Some(1))));
    let second_noted = plan_round_change(&round(Kind::TopCut, 3, &[1, 2]), &change);
    assert_eq!(
        second_noted,
        Ok(plan(Some(OPPONENT), Kind::Swiss, 3, None)),
        "game 2 would be lost"
    );
}

#[test]
fn a_switch_with_a_best_of_given_keeps_that_best_of() {
    let change = RoundChange {
        kind: Some(Kind::TopCut),
        best_of: Some(1),
        ..RoundChange::default()
    };
    let planned = plan_round_change(&round(Kind::Swiss, 1, &[]), &change);
    assert_eq!(
        planned,
        Ok(plan(Some(OPPONENT), Kind::TopCut, 1, None)),
        "the games stay as they are"
    );
}

#[test]
fn a_change_that_keeps_the_kind_keeps_the_best_of_and_games() {
    let notes = RoundChange {
        notes: Some("close one".into()),
        ..RoundChange::default()
    };
    let three = plan_round_change(&round(Kind::Swiss, 3, &[]), &notes);
    assert_eq!(
        three,
        Ok(plan(Some(OPPONENT), Kind::Swiss, 3, None)),
        "not cut to Swiss' usual best of 1"
    );
    let same_kind = RoundChange {
        kind: Some(Kind::Swiss),
        ..RoundChange::default()
    };
    let unchanged = plan_round_change(&round(Kind::Swiss, 3, &[]), &same_kind);
    assert_eq!(unchanged, Ok(plan(Some(OPPONENT), Kind::Swiss, 3, None)));
}

#[test]
fn a_new_best_of_sets_the_games_and_the_same_one_leaves_them() {
    let to_three = RoundChange {
        best_of: Some(3),
        ..RoundChange::default()
    };
    let planned = plan_round_change(&round(Kind::Swiss, 1, &[]), &to_three);
    assert_eq!(planned, Ok(plan(Some(OPPONENT), Kind::Swiss, 3, Some(3))));
    let again = plan_round_change(&round(Kind::Swiss, 3, &[]), &to_three);
    assert_eq!(again, Ok(plan(Some(OPPONENT), Kind::Swiss, 3, None)));
    let invalid = RoundChange {
        best_of: Some(2),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 1, &[]), &invalid),
        Err(Refusal::InvalidBestOf)
    );
}

#[test]
fn making_a_round_a_bye_drops_its_opponent_and_games() {
    let bye = RoundChange {
        kind: Some(Kind::Bye),
        ..RoundChange::default()
    };
    let noted = round(Kind::TopCut, 3, &[1]);
    assert_eq!(plan_round_change(&noted, &bye), Err(Refusal::NotedGamesWouldBeDropped));
    let confirmed = RoundChange {
        drop_noted: true,
        ..bye.clone()
    };
    let planned = plan_round_change(&noted, &confirmed);
    assert_eq!(planned, Ok(plan(None, Kind::Bye, 1, Some(0))));
    let with_opponent = RoundChange {
        kind: Some(Kind::Bye),
        opponent: Some(Some(OPPONENT.into())),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 1, &[]), &with_opponent),
        Err(Refusal::ByeHasNoOpponent)
    );
    let clearing = RoundChange {
        kind: Some(Kind::Bye),
        opponent: Some(None),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 1, &[]), &clearing),
        Ok(plan(None, Kind::Bye, 1, Some(0)))
    );
}

#[test]
fn a_bye_made_a_played_round_needs_an_opponent_and_gets_its_games() {
    let swiss = RoundChange {
        kind: Some(Kind::Swiss),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Bye, 1, &[]), &swiss),
        Err(Refusal::OpponentRequired)
    );
    let with_opponent = RoundChange {
        kind: Some(Kind::Swiss),
        opponent: Some(Some(OPPONENT.into())),
        ..RoundChange::default()
    };
    let planned = plan_round_change(&round(Kind::Bye, 1, &[]), &with_opponent);
    assert_eq!(
        planned,
        Ok(plan(Some(OPPONENT), Kind::Swiss, 1, Some(1))),
        "game 1 is made"
    );
    let top_cut = RoundChange {
        kind: Some(Kind::TopCut),
        opponent: Some(Some(OPPONENT.into())),
        ..RoundChange::default()
    };
    let planned = plan_round_change(&round(Kind::Bye, 1, &[]), &top_cut);
    assert_eq!(planned, Ok(plan(Some(OPPONENT), Kind::TopCut, 3, Some(3))));
}

#[test]
fn a_lower_best_of_that_would_drop_a_noted_game_is_refused_unless_confirmed() {
    let lower = RoundChange {
        best_of: Some(1),
        ..RoundChange::default()
    };
    let noted = round(Kind::Swiss, 3, &[2]);
    assert_eq!(
        plan_round_change(&noted, &lower),
        Err(Refusal::NotedGamesWouldBeDropped)
    );
    let confirmed = RoundChange {
        drop_noted: true,
        ..lower
    };
    assert_eq!(
        plan_round_change(&noted, &confirmed),
        Ok(plan(Some(OPPONENT), Kind::Swiss, 1, Some(1)))
    );
}

#[test]
fn a_bye_over_noted_games_is_refused_unless_confirmed_and_an_unnoted_drop_is_not() {
    let bye = RoundChange {
        kind: Some(Kind::Bye),
        opponent: Some(None),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 3, &[1]), &bye),
        Err(Refusal::NotedGamesWouldBeDropped)
    );
    assert!(
        plan_round_change(&round(Kind::Swiss, 3, &[]), &bye).is_ok(),
        "nothing noted is dropped"
    );
    let lower = RoundChange {
        best_of: Some(1),
        ..RoundChange::default()
    };
    assert!(plan_round_change(&round(Kind::Swiss, 3, &[]), &lower).is_ok());
}

#[test]
fn a_best_of_given_with_a_bye_is_checked_then_ignored_and_the_bye_has_no_games() {
    let change = RoundChange {
        kind: Some(Kind::Bye),
        best_of: Some(3),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 3, &[]), &change),
        Ok(plan(None, Kind::Bye, 1, Some(0))),
        "the bye stores no games, whatever best-of came with it"
    );
    let bad = RoundChange {
        kind: Some(Kind::Bye),
        best_of: Some(2),
        ..RoundChange::default()
    };
    assert_eq!(
        plan_round_change(&round(Kind::Swiss, 3, &[]), &bad),
        Err(Refusal::InvalidBestOf),
        "a best-of is still checked"
    );
}
