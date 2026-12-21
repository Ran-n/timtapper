/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 16:44:17.004236
+ Revised: 	2026/12/21 15:50:26.444754
*/

//! The ranks a record can still finish at, as the screens show them: the exact bounds are the standings math's
//! (`timtapper_standings`), and this is the shape they are passed in. The most Swiss rounds any event has is
//! [`MAX_SWISS_ROUNDS`].

/// The most Swiss rounds counted: no event has more.
pub const MAX_SWISS_ROUNDS: usize = 20;

/// A range of ranks: from `from` (the best) to `to` (the worst), counted from 1, in a field of `players`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Projection {
    /// The best rank the record can finish at.
    pub from: u32,
    /// The worst rank the record can finish at.
    pub to: u32,
    /// How many entered.
    pub players: u32,
}

impl Projection {
    /// The rank in the middle of the range, which the screen reads as a top.
    #[must_use]
    pub fn middle(self) -> u32 {
        self.from.midpoint(self.to)
    }
}

#[cfg(test)]
mod tests {
    use super::Projection;

    #[test]
    fn the_middle_of_a_range_is_its_midpoint_rounded_down() {
        let range = Projection {
            from: 7,
            to: 16,
            players: 32,
        };
        assert_eq!(range.middle(), 11);
        assert_eq!(
            Projection {
                from: 3,
                to: 3,
                players: 8
            }
            .middle(),
            3
        );
    }
}
