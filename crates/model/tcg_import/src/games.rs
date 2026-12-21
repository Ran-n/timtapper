/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 15:01:11.457551
+ Revised: 	2026/12/21 15:24:53.311952
*/

//! The games of a round, from TCG+'s counts and its result. TCG+ gives the games won and lost, not their order, so the
//! games are written as the wins first, then the losses; the games record is right, the order is not known.

use timtapper_events::{Game, GameResult};

/// The result that decides a best-of `best_of` round's games: the side with more than half of them.
fn decided(results: &[GameResult], best_of: usize) -> Option<GameResult> {
    let to_win = best_of / 2 + 1;
    let wins = results.iter().filter(|r| **r == GameResult::Win).count();
    let losses = results.len() - wins;
    if wins >= to_win {
        Some(GameResult::Win)
    } else if losses >= to_win {
        Some(GameResult::Loss)
    } else {
        None
    }
}

/// The games of a round with `best_of` games, `wins` won and `losses` lost (draws count as losses), for TCG+'s result
/// `won`. The games give that result: a missing game is added as the result says (an automatic loss has no counts, only
/// the result), and counts that give the other result are replaced by the games of TCG+'s result (`contradicted`).
/// A round without a result gets only the games it has counts for.
#[must_use]
pub fn games_of(best_of: u8, wins: u32, losses: u32, won: Option<bool>) -> (Vec<Game>, bool) {
    let best_of = usize::from(best_of);
    let mut results: Vec<GameResult> = std::iter::repeat_n(GameResult::Win, wins as usize)
        .chain(std::iter::repeat_n(GameResult::Loss, losses as usize))
        .take(best_of)
        .collect();
    let Some(won) = won else {
        return (numbered(&results), false);
    };
    let expected = if won { GameResult::Win } else { GameResult::Loss };
    let other = if won { GameResult::Loss } else { GameResult::Win };
    if decided(&results, best_of) == Some(other) {
        let to_win = best_of / 2 + 1;
        return (numbered(&vec![expected; to_win]), true);
    }
    while decided(&results, best_of) != Some(expected) && results.len() < best_of {
        results.push(expected);
    }
    (numbered(&results), false)
}

/// The results as games 1 to n.
fn numbered(results: &[GameResult]) -> Vec<Game> {
    results
        .iter()
        .zip(1u8..)
        .map(|(result, game_no)| Game {
            game_no,
            result: Some(*result),
            ..Game::default()
        })
        .collect()
}
