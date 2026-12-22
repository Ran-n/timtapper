/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:15:16.416899
+ Revised: 	2026/12/22 20:51:15.007124
*/

//! The games of a round from TCG+'s counts and result: every case the rounds can show (draws, both-lose, automatic
//! losses, hidden results).

use timtapper_events::{Game, GameResult};
use timtapper_tcg_import::{Games, Outcome};

use crate::helpers::{finished, no_set, played, running};

fn results(games: &[Game]) -> Vec<GameResult> {
    games.iter().filter_map(|g| g.result).collect()
}

#[test]
fn best_of_one_a_win_and_a_loss_are_one_game_each() {
    let mut event = running(1);
    event.rounds = vec![played(1, Some(true), 1, 0), played(2, Some(false), 0, 1)];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert_eq!(results(&mapped.event.rounds[0].games), [GameResult::Win]);
    assert_eq!(results(&mapped.event.rounds[1].games), [GameResult::Loss]);
    assert_eq!(mapped.event.rounds[0].best_of, 1);
}

#[test]
fn a_best_of_three_two_one_is_two_wins_and_a_loss() {
    let mut event = running(1);
    event.games = Some(Games::Three);
    event.rounds = vec![played(1, Some(true), 2, 1)];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert_eq!(
        results(&mapped.event.rounds[0].games),
        [GameResult::Win, GameResult::Win, GameResult::Loss]
    );
    assert_eq!(mapped.event.rounds[0].best_of, 3);
}

#[test]
fn a_both_lose_round_with_one_each_and_a_draw_is_a_loss_for_the_player() {
    let mut event = running(1);
    event.games = Some(Games::Three);
    let mut round = played(1, Some(false), 1, 1);
    round.draws = 1;
    event.rounds = vec![round];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    let games = &mapped.event.rounds[0].games;
    assert_eq!(results(games), [GameResult::Win, GameResult::Loss, GameResult::Loss]);
    assert_eq!(mapped.contradicted_rounds, 0, "the counts and the result agree");
}

#[test]
fn a_draw_in_best_of_one_is_a_loss() {
    let mut event = running(1);
    let mut round = played(1, Some(false), 0, 0);
    round.draws = 1;
    event.rounds = vec![round];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert_eq!(results(&mapped.event.rounds[0].games), [GameResult::Loss]);
}

#[test]
fn an_automatic_loss_gets_the_games_its_result_needs_and_no_opponent() {
    let mut event = running(1);
    event.games = Some(Games::Three);
    let mut round = played(1, Some(false), 0, 2);
    round.opponent = timtapper_tcg_import::TcgOpponent::Loss;
    event.rounds = vec![round];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    let round = &mapped.event.rounds[0];
    assert_eq!(results(&round.games), [GameResult::Loss, GameResult::Loss]);
    assert!(round.opponent_name.is_none() && round.opponent_member.is_none());
}

#[test]
fn a_hidden_result_is_a_round_with_no_game_result_not_a_loss() {
    let mut event = running(1);
    event.rounds = vec![played(4, None, 0, 0)];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert!(mapped.event.rounds[0].games.is_empty());
}

#[test]
fn a_result_the_counts_contradict_is_tcg_plus_result_with_games_to_match_and_is_counted() {
    let mut event = running(1);
    event.rounds = vec![played(1, Some(true), 0, 1)];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert_eq!(results(&mapped.event.rounds[0].games), [GameResult::Win]);
    assert_eq!(mapped.contradicted_rounds, 1);
}

#[test]
fn without_standings_a_round_of_several_games_makes_the_event_best_of_three() {
    let mut event = running(1);
    event.games = None;
    event.rounds = vec![played(1, Some(true), 2, 0), played(2, Some(true), 1, 0)];
    let mapped = timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &no_set).expect("maps");
    assert_eq!(mapped.event.rounds[0].best_of, 3);
    assert_eq!(mapped.event.rounds[1].best_of, 3);
}

#[test]
fn the_outcome_is_only_used_for_the_end_of_the_event() {
    assert_eq!(finished(1).outcome, Outcome::Finished);
}

#[test]
fn a_final_result_makes_the_event_finished_and_a_running_one_is_not() {
    let done = timtapper_tcg_import::map_event(&finished(1), &crate::helpers::no_leader, &crate::helpers::no_set)
        .expect("maps");
    assert!(done.event.finished);
    let running_event =
        timtapper_tcg_import::map_event(&running(2), &crate::helpers::no_leader, &crate::helpers::no_set)
            .expect("maps");
    assert!(!running_event.event.finished, "running whatever its date");
}

#[test]
fn the_organiser_is_the_store_and_the_notes_stay_empty() {
    let mut event = running(3);
    event.organizer = Some("Sample Store".into());
    let mapped =
        timtapper_tcg_import::map_event(&event, &crate::helpers::no_leader, &crate::helpers::no_set).expect("maps");
    assert_eq!(mapped.event.store, "Sample Store");
    assert_eq!(mapped.event.notes, "", "the notes are the person's alone");
}
