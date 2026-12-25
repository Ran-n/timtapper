/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 19:48:10.813962
+ Revised: 	2026/12/25 18:00:02.230544
*/

//! The record the simulator asks about: wins and losses, at least one round and at most [`MAX_ROUNDS`], kept as
//! `"<wins>-<losses>"`.

use timtapper_standings::MAX_ROUNDS;

/// A Swiss record of `wins` and `losses`; the rounds played are their sum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimRecord {
    /// Rounds won.
    pub wins: usize,
    /// Rounds lost.
    pub losses: usize,
}

/// Which of the two counts a stepper changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The wins.
    Wins,
    /// The losses.
    Losses,
}

impl Default for SimRecord {
    /// 3-1: four rounds, a common locals.
    fn default() -> Self {
        Self { wins: 3, losses: 1 }
    }
}

impl SimRecord {
    /// The rounds this record took.
    #[must_use]
    pub fn rounds(self) -> usize {
        self.wins + self.losses
    }

    /// The record kept as `text` (`"4-1"`); `None` for anything else, no rounds or too many.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (wins, losses) = text.trim().split_once('-')?;
        let record = Self {
            wins: wins.trim().parse().ok()?,
            losses: losses.trim().parse().ok()?,
        };
        (1..=MAX_ROUNDS).contains(&record.rounds()).then_some(record)
    }

    /// The record as it is kept and shown: `"4-1"`.
    #[must_use]
    pub fn key(self) -> String {
        format!("{}-{}", self.wins, self.losses)
    }

    /// One more round of `side`: `None` past [`MAX_ROUNDS`].
    #[must_use]
    pub fn more(self, side: Side) -> Option<Self> {
        (self.rounds() < MAX_ROUNDS).then(|| self.with(side, self.count(side) + 1))
    }

    /// One round fewer of `side`: `None` below zero or with no rounds left.
    #[must_use]
    pub fn fewer(self, side: Side) -> Option<Self> {
        let count = self.count(side).checked_sub(1)?;
        Some(self.with(side, count)).filter(|r| r.rounds() > 0)
    }

    /// How many of `side`.
    #[must_use]
    pub fn count(self, side: Side) -> usize {
        match side {
            Side::Wins => self.wins,
            Side::Losses => self.losses,
        }
    }

    fn with(self, side: Side, count: usize) -> Self {
        match side {
            Side::Wins => Self { wins: count, ..self },
            Side::Losses => Self { losses: count, ..self },
        }
    }
}
