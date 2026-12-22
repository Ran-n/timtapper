/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 17:43:22.335489
+ Revised: 	2026/12/22 17:46:31.117820
*/

//! Entering dice on a gathered game never blocks TCG+'s results: a refresh still writes every game's result, and a
//! result the person changed by hand is the only one a refresh leaves alone (item 41).

use timtapper_events::{EventStore, Game, GameChange, GameResult, ImportedEvent, RoundAt};
use timtapper_storage::SqliteStore;

use super::harness::{gathered, store_in};

/// A gathered event whose round 1 is a best of 3 won, lost, won, as TCG+ gave it.
fn bo3(results: [GameResult; 3]) -> ImportedEvent {
    let mut event = gathered(1);
    event.rounds[0].best_of = 3;
    event.rounds[0].games = results
        .into_iter()
        .zip(1..)
        .map(|(result, game_no)| Game {
            game_no,
            result: Some(result),
            ..Game::default()
        })
        .collect();
    event
}

fn at() -> RoundAt {
    RoundAt {
        event_id: 0,
        round_no: 1,
    }
}

fn results(store: &SqliteStore, id: i64) -> Vec<Option<GameResult>> {
    let round = store
        .event(id)
        .expect("reads")
        .rounds
        .into_iter()
        .next()
        .expect("round 1");
    (1..=3).map(|game_no| round.game(game_no).result).collect()
}

#[test]
fn dice_on_game_one_leave_every_result_for_the_refresh_to_write() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let start = [GameResult::Win, GameResult::Loss, GameResult::Win];
    let id = store.create_imported_event(&bo3(start)).expect("created").id;
    let dice = GameChange {
        went_first: Some(Some(true)),
        chose_turn: Some(Some(true)),
        ..GameChange::default()
    };
    store
        .update_game(
            RoundAt {
                event_id: id,
                round_no: 1,
            },
            1,
            &dice,
        )
        .expect("dice entered");
    // TCG+ now reports game 2 as a win and game 3 as a loss
    let later = [GameResult::Win, GameResult::Win, GameResult::Loss];
    store.merge_imported_event(id, &bo3(later)).expect("refreshed");
    assert_eq!(results(&store, id), later.map(Some).to_vec(), "games 2 and 3 arrive");
    let round = store
        .event(id)
        .expect("reads")
        .rounds
        .into_iter()
        .next()
        .expect("round 1");
    assert_eq!(round.game(1).went_first, Some(true), "the dice survive the refresh");
    assert_eq!(round.game(1).chose_turn, Some(true));
}

#[test]
fn a_result_changed_by_hand_survives_while_the_other_games_update() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = store
        .create_imported_event(&bo3([GameResult::Win, GameResult::Win, GameResult::Win]))
        .expect("created")
        .id;
    let by_hand = GameChange {
        result: Some(Some(GameResult::Loss)),
        ..GameChange::default()
    };
    store.update_game(at_event(id), 2, &by_hand).expect("changed by hand");
    store
        .merge_imported_event(id, &bo3([GameResult::Win, GameResult::Win, GameResult::Loss]))
        .expect("refreshed");
    assert_eq!(
        results(&store, id),
        [Some(GameResult::Win), Some(GameResult::Loss), Some(GameResult::Loss)],
        "game 2 keeps the person's loss, game 3 takes TCG+'s"
    );
}

fn at_event(id: i64) -> RoundAt {
    RoundAt { event_id: id, ..at() }
}

#[test]
fn a_dice_mark_is_on_the_turn_order_only() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut store = store_in(dir.path());
    let id = store
        .create_imported_event(&bo3([GameResult::Win, GameResult::Loss, GameResult::Win]))
        .expect("created")
        .id;
    let dice = GameChange {
        went_first: Some(Some(false)),
        ..GameChange::default()
    };
    let round = store.update_game(at_event(id), 1, &dice).expect("dice entered");
    assert!(round.user_set.contains(&timtapper_events::RoundField::TurnOrder(1)));
    assert!(!round.user_set.contains(&timtapper_events::RoundField::Results(1)));
}
