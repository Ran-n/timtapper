/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:24.764701
+ Revised: 	2026/12/24 19:27:24.060091
*/

//! The best and worst finish a record can still reach, exactly, under the Swiss pairing rules.
//!
//! For each final win count `x` the tracked player can have, `band` searches every final field the rules allow:
//!
//! - best rank = 1 + the fewest other players with more than `x` wins (ties are won: a tie puts them below);
//! - worst rank = 1 + the most other players with at least `x` wins (ties are lost).
//!
//! The rank is over win totals only, because the tiebreakers are not known while the event runs; the bounds
//! therefore hold for any tiebreaker order. Byes are wins here.

use crate::band::{Budget, NoAnswer, Search};

/// The most rounds a bound is computed for: no event has more, and the search stays small for the ones that do.
pub const MAX_ROUNDS: usize = 20;

/// The most round outcomes one answer tries, over all its final records: about half a second on a PC. The search runs while the screen waits: past
/// this it gives up and there is no answer. Every field of the rules' table stays well inside it (`tests/limits.rs`).
const MOST_OUTCOMES: u32 = 1_500_000;

/// A tracked record in a field: `players` entered, `rounds` in all, `played` of them done with `wins` won.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Race {
    /// Players entered.
    pub players: u32,
    /// Swiss rounds in all.
    pub rounds: usize,
    /// Rounds already played.
    pub played: usize,
    /// Rounds won so far (byes count).
    pub wins: usize,
}

/// The best and worst rank for one final win count of the tracked player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalRank {
    /// The tracked player's wins at the end of the Swiss rounds.
    pub wins: usize,
    /// The best rank that wins of ties.
    pub best: u32,
    /// The worst rank that loses ties.
    pub worst: u32,
}

/// Every final win count still reachable, with its best and worst rank, ascending by wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outlook {
    /// The reachable finals.
    pub finals: Vec<FinalRank>,
}

impl Outlook {
    /// The best rank over every reachable final.
    #[must_use]
    pub fn best(&self) -> u32 {
        self.finals.iter().map(|f| f.best).min().unwrap_or(1)
    }

    /// The worst rank over every reachable final.
    #[must_use]
    pub fn worst(&self) -> u32 {
        self.finals.iter().map(|f| f.worst).max().unwrap_or(1)
    }

    /// The final for `wins`, if it is reachable.
    #[must_use]
    pub fn at(&self, wins: usize) -> Option<FinalRank> {
        self.finals.iter().copied().find(|f| f.wins == wins)
    }
}

/// The best and worst ranks for every reachable final of `race`; `None` for a race that cannot be (more wins than
/// rounds played, more rounds than [`MAX_ROUNDS`], no players, or played past the rounds), for a record no pairing
/// reaches, and for a field too big to search ([`MOST_OUTCOMES`]).
#[must_use]
pub fn outlook(race: Race) -> Option<Outlook> {
    if !check(race) {
        return None;
    }
    let start = Start {
        counts: &[race.players],
        played: 0,
        wins: 0,
        held: Some((race.played, race.wins)),
    };
    final_ranks(
        race.players,
        race.rounds,
        &start,
        race.wins..=race.wins + race.rounds - race.played,
    )
}

/// Where a search starts: the players per win count after `played` rounds and the tracked player's `wins`, with the
/// round and the wins the tracked player is `held` to when they come later.
pub(crate) struct Start<'a> {
    pub(crate) counts: &'a [u32],
    pub(crate) played: usize,
    pub(crate) wins: usize,
    pub(crate) held: Option<(usize, usize)>,
}

/// The best and worst rank of each of the final win counts `targets` that can be reached; `None` when none can, or
/// the field is too big to search.
pub(crate) fn final_ranks(
    players: u32,
    rounds: usize,
    start: &Start<'_>,
    targets: std::ops::RangeInclusive<usize>,
) -> Option<Outlook> {
    let mut budget = Budget(MOST_OUTCOMES);
    let mut finals = Vec::new();
    for target in targets {
        let search = Search {
            players,
            rounds,
            target,
        };
        match search.run(start, &mut budget) {
            Ok(found) => finals.push(FinalRank {
                wins: target,
                best: found.above + 1,
                worst: found.level + 1,
            }),
            Err(NoAnswer::Unreachable) => {}
            Err(NoAnswer::TooBig) => {
                tracing::warn!(players, rounds, "the field is too big for its exact bounds");
                return None;
            }
        }
    }
    (!finals.is_empty()).then_some(Outlook { finals })
}

/// Whether `race` is a race [`outlook`] and the simulation can run on.
#[must_use]
pub(crate) fn check(race: Race) -> bool {
    race.players > 0 && race.rounds <= MAX_ROUNDS && race.played <= race.rounds && race.wins <= race.played
}
