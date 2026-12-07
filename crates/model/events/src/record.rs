/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.344628
+ Revised: 	2026/12/05 21:44:37.629390
*/

//! Wins and losses, of rounds or of games. The OPTCG has no draws.

use crate::GameResult;

/// Wins and losses: of rounds (an event's standing, a matchup) or of games, whichever the caller counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Record {
    /// Won.
    pub wins: usize,
    /// Lost.
    pub losses: usize,
}

impl Record {
    /// The record of these results.
    pub fn of(results: impl IntoIterator<Item = GameResult>) -> Self {
        results.into_iter().fold(Self::default(), Self::counting)
    }

    /// This record with one more result.
    #[must_use]
    pub fn counting(self, result: GameResult) -> Self {
        match result {
            GameResult::Win => Self {
                wins: self.wins + 1,
                ..self
            },
            GameResult::Loss => Self {
                losses: self.losses + 1,
                ..self
            },
        }
    }

    /// How many results it holds.
    #[must_use]
    pub fn games(self) -> usize {
        self.wins + self.losses
    }

    /// Wins over results; `None` for an empty record.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "counts of games stay far below 2^52")]
    pub fn win_rate(self) -> Option<f64> {
        (self.games() > 0).then(|| self.wins as f64 / self.games() as f64)
    }

    /// Whether this record wins less often than `other`, compared exactly (no float rounding); an empty record
    /// counts as a rate of 0.
    #[must_use]
    pub fn rate_below(self, other: Self) -> bool {
        self.wins * other.games().max(1) < other.wins * self.games().max(1)
    }

    /// `5-2`: wins-losses.
    #[must_use]
    pub fn label(self) -> String {
        format!("{}-{}", self.wins, self.losses)
    }
}
