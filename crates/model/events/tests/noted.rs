/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.474146
+ Revised: 	2026/12/21 14:27:54.059464
*/

//! What counts as noted about a game, and what cutting a round's games would lose (`tests/events/test_domain.py`).

use proptest::prelude::*;
use timtapper_events::{Game, GameResult, Kind, Round};

fn game(game_no: u8) -> Game {
    Game {
        game_no,
        ..Game::default()
    }
}

fn bo3(games: Vec<Game>) -> Round {
    Round {
        source: timtapper_events::Source::Manual,
        table_no: None,
        opponent_name: None,
        opponent_member: None,
        user_set: std::collections::BTreeSet::default(),
        round_no: 1,
        kind: Kind::TopCut,
        opponent: None,
        best_of: 3,
        notes: String::new(),
        games,
    }
}

#[test]
fn a_game_is_noted_when_anything_about_it_is() {
    assert!(!game(1).noted());
    let won = Game {
        result: Some(GameResult::Win),
        ..game(1)
    };
    let second = Game {
        went_first: Some(false),
        ..game(1)
    };
    let they_chose = Game {
        chose_turn: Some(false),
        ..game(2)
    };
    assert!(won.noted());
    assert!(second.noted(), "false is something noted, not nothing");
    assert!(they_chose.noted());
}

#[test]
fn noted_beyond_looks_only_past_the_cut() {
    let r = bo3(vec![
        Game {
            result: Some(GameResult::Win),
            ..game(1)
        },
        game(2),
        Game {
            went_first: Some(true),
            ..game(3)
        },
    ]);
    let cuts: Vec<bool> = (0..=3).map(|n| r.noted_beyond(n)).collect();
    assert_eq!(cuts, [true, true, true, false]);
}

#[test]
fn an_empty_round_loses_nothing_at_any_cut() {
    let r = bo3(vec![game(1), game(2), game(3)]);
    assert!((0..=3).all(|n| !r.noted_beyond(n)));
}

#[test]
fn the_die_decides_only_game_one_of_a_swiss_round() {
    let mut r = bo3(vec![]);
    assert!(!r.die_decided(1), "top cut goes by seed");
    r.kind = Kind::Swiss;
    assert!(r.die_decided(1));
    assert!(!r.die_decided(2), "later games go by the result before");
}

#[test]
fn a_later_games_chooser_comes_from_the_rules_unless_noted() {
    let mut r = bo3(vec![game(1), game(2)]);
    assert!(!r.chose_by_rule(1));
    assert!(r.chose_by_rule(2));
    r.games[1].chose_turn = Some(true);
    assert!(!r.chose_by_rule(2));
}

fn tristate() -> impl Strategy<Value = Option<bool>> {
    prop_oneof![Just(None), Just(Some(true)), Just(Some(false))]
}

fn any_game() -> impl Strategy<Value = Game> {
    let result = prop_oneof![Just(None), Just(Some(GameResult::Win)), Just(Some(GameResult::Loss))];
    (1u8..=3, result, tristate(), tristate()).prop_map(|(game_no, result, went_first, chose_turn)| Game {
        game_no,
        result,
        went_first,
        chose_turn,
    })
}

proptest! {
    #[test]
    fn noted_beyond_is_whether_any_dropped_game_is_noted(gs in prop::collection::vec(any_game(), 0..=3), keep in 0u8..=3) {
        let mut gs = gs;
        gs.sort_by_key(|g| g.game_no);
        gs.dedup_by_key(|g| g.game_no);
        let r = bo3(gs.clone());
        prop_assert_eq!(r.noted_beyond(keep), gs.iter().any(|g| g.game_no > keep && g.noted()));
        prop_assert!(!r.noted_beyond(3), "keeping every game loses none");
    }
}
