/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:10:29.465532
+ Revised: 	2026/12/25 17:59:58.020798
*/

//! The chance of winning a round, read from results: a win rate pulled towards an even one while there are few matches,
//! so three wins out of three never count as certain.

/// The even matches every record is mixed with: at 20 matches played, half the answer is the record's own.
const EVEN_MATCHES: f64 = 20.0;
/// The matches at the general chance a record against one person is mixed with.
const GENERAL_MATCHES: f64 = 8.0;

/// The fewest matches whose win rate stands on its own; with fewer, a screen says there are few.
pub const ENOUGH_MATCHES: usize = 20;

/// The chance of winning a round against anyone, from `wins` in `games` matches: one half with none.
#[must_use]
pub fn general_chance(wins: usize, games: usize) -> f64 {
    mixed(wins, games, 0.5, EVEN_MATCHES)
}

/// The chance against one person, from `wins` in `games` matches against them and the `general` chance.
#[must_use]
pub fn chance_against(general: f64, wins: usize, games: usize) -> f64 {
    mixed(wins, games, general, GENERAL_MATCHES)
}

fn mixed(wins: usize, games: usize, prior: f64, weight: f64) -> f64 {
    let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    (count(wins) + prior * weight) / (count(games) + weight)
}

#[cfg(test)]
mod tests {
    use super::{chance_against, general_chance};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn few_matches_stay_near_even_and_many_near_their_rate() {
        assert!(close(general_chance(0, 0), 0.5));
        assert!(close(general_chance(3, 3), 13.0 / 23.0));
        assert!(close(general_chance(120, 200), 130.0 / 220.0));
    }

    #[test]
    fn a_record_against_someone_moves_the_general_chance() {
        assert!(close(chance_against(0.6, 0, 0), 0.6));
        assert!(chance_against(0.6, 0, 4) < 0.45);
        assert!(chance_against(0.6, 4, 4) > 0.7);
    }
}
