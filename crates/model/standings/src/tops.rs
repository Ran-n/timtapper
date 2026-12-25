/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:10:29.425366
+ Revised: 	2026/12/25 17:59:58.471014
*/

//! The tops people ask about (1st, top 2, 4, 8 …) in a field, and what a range of ranks says about them for sure.

use crate::bounds::FinalRank;

/// The largest top listed.
const LARGEST: u32 = 256;
/// The most players a field lists its top 2 and its winner for: in a bigger one they say nothing between rounds.
const SMALL_FIELD: u32 = 64;

/// The tops of a field of `players`, smallest first: the powers of two below it, from 1 in a small field and from 4 in a
/// bigger one, up to 256.
#[must_use]
pub fn tops(players: u32) -> Vec<u32> {
    let smallest = if players <= SMALL_FIELD { 1 } else { 4 };
    std::iter::successors(Some(smallest), |top| Some(top * 2))
        .take_while(|top| *top < players && *top <= LARGEST)
        .collect()
}

/// What a final record says for sure about the top it finishes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sure {
    /// Inside this top even when every tie is lost.
    Inside(u32),
    /// Outside this top even when every tie is won.
    Outside(u32),
    /// Neither: the range spans every top of the field.
    Nothing,
}

impl FinalRank {
    /// The smallest top this record makes for sure in a field of `players`, else the largest it surely misses.
    #[must_use]
    pub fn sure(self, players: u32) -> Sure {
        let inside = self.worst.next_power_of_two();
        if inside < players {
            return Sure::Inside(inside);
        }
        // the largest power of two below the best rank
        match self.best.checked_sub(1).filter(|above| *above > 0) {
            Some(above) => Sure::Outside(1 << above.ilog2()),
            None => Sure::Nothing,
        }
    }

    /// The top percentage this record makes for sure among `players`: its worst rank as a share of them, rounded up.
    #[must_use]
    pub fn top_percent(self, players: u32) -> u32 {
        let share = (u64::from(self.worst) * 100).div_ceil(u64::from(players.max(1)));
        u32::try_from(share).unwrap_or(100).min(100)
    }
}

#[cfg(test)]
mod tests {
    use super::{Sure, tops};
    use crate::bounds::FinalRank;

    fn rank(best: u32, worst: u32) -> FinalRank {
        FinalRank { wins: 0, best, worst }
    }

    #[test]
    fn a_small_field_lists_from_the_winner_and_a_big_one_from_the_top_four() {
        assert_eq!(tops(8), [1, 2, 4]);
        assert_eq!(tops(17), [1, 2, 4, 8, 16]);
        assert_eq!(tops(300), [4, 8, 16, 32, 64, 128, 256]);
        assert_eq!(tops(2048).last(), Some(&256));
        assert_eq!(tops(1), Vec::<u32>::new());
    }

    #[test]
    fn a_range_is_named_by_its_worst_rank_never_by_its_middle() {
        // 4-1 of 32 players: its middle is #4, but #6 is possible
        assert_eq!(rank(2, 6).sure(32), Sure::Inside(8));
        assert_eq!(rank(1, 1).sure(8), Sure::Inside(1));
        assert_eq!(rank(17, 26).sure(32), Sure::Outside(16));
        assert_eq!(rank(18, 26).sure(32), Sure::Outside(16));
        assert_eq!(rank(16, 26).sure(32), Sure::Outside(8));
        assert_eq!(rank(1, 8).sure(8), Sure::Nothing);
    }

    #[test]
    fn the_percentage_is_the_worst_ranks_rounded_up() {
        assert_eq!(rank(2, 6).top_percent(32), 19);
        assert_eq!(rank(1, 1).top_percent(1000), 1);
        assert_eq!(rank(30, 32).top_percent(32), 100);
    }
}
