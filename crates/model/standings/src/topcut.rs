/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:27.744785
+ Revised: 	2026/12/21 14:20:50.838640
*/

//! The top cut as single elimination: seeded 1 against the last, 2 against the one before, best of three, no draws.
//! From a seed, the rounds to win the event and the first opponent; later opponents depend on the other brackets.

/// A seed's path through a top cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopCut {
    /// Players in the cut (a power of two).
    pub size: u32,
    /// Rounds to win the event: log2 of the cut.
    pub rounds: u32,
    /// The seed the path is for (1 is the best).
    pub seed: u32,
    /// The seed met in the first round: `size + 1 - seed`.
    pub first_opponent: u32,
}

/// The path of `seed` in a top cut of `size`; `None` unless `size` is a power of two of at least 2 and `seed` is in
/// the cut.
#[must_use]
pub fn top_cut(size: u32, seed: u32) -> Option<TopCut> {
    if size < 2 || !size.is_power_of_two() || seed == 0 || seed > size {
        return None;
    }
    Some(TopCut {
        size,
        rounds: size.trailing_zeros(),
        seed,
        first_opponent: size + 1 - seed,
    })
}

#[cfg(test)]
mod tests {
    use super::{TopCut, top_cut};

    #[test]
    fn the_path_of_the_eighth_seed_of_a_top_eight() {
        assert_eq!(
            top_cut(8, 8),
            Some(TopCut {
                size: 8,
                rounds: 3,
                seed: 8,
                first_opponent: 1
            })
        );
    }

    #[test]
    fn only_a_power_of_two_cut_with_a_seed_in_it() {
        assert_eq!(top_cut(6, 1), None);
        assert_eq!(top_cut(8, 9), None);
        assert_eq!(top_cut(8, 0), None);
        assert_eq!(top_cut(1, 1), None);
        assert_eq!(top_cut(2, 2).map(|t| t.rounds), Some(1));
    }
}
