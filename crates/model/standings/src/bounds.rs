/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:24.764701
+ Revised: 	2026/12/21 15:20:55.904956
*/

//! The best and worst finish a record can still reach, exactly, under the Swiss pairing rules (`pairing`).
//!
//! The field is tracked as win counts after each round (`pairing::round_outcomes` gives every count vector a round
//! can leave). The search runs forward from the first round, keeping every (counts, tracked player's wins) pair the
//! rules allow; the tracked player's first `played` rounds are the ones with exactly `wins` wins. For each final
//! win count `x` of the tracked player, over every reachable final state:
//!
//! - best rank = 1 + the fewest other players with more than `x` wins (ties are won: a tie puts them below);
//! - worst rank = 1 + the most other players with at least `x` wins (ties are lost).
//!
//! The rank is over win totals only, because the tiebreakers are not known while the event runs; the bounds
//! therefore hold for any tiebreaker order. Byes are wins here.

use std::collections::{BTreeMap, BTreeSet};

use crate::pairing::round_outcomes;

/// The most rounds a bound is computed for: no event has more, and the search stays small for the ones that do.
pub const MAX_ROUNDS: usize = 20;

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
/// rounds played, more rounds than [`MAX_ROUNDS`], no players, or played past the rounds).
#[must_use]
pub fn outlook(race: Race) -> Option<Outlook> {
    if !check(race) {
        return None;
    }
    let states = states_at_end(race);
    let finals = final_ranks(race.players, &states);
    (!finals.is_empty()).then_some(Outlook { finals })
}

/// Every (counts, tracked wins) the rules reach after `rounds`, from the counts after `played` rounds.
pub(crate) fn states_from(counts: Vec<u32>, played: usize, rounds: usize, wins: usize) -> BTreeSet<(Vec<u32>, usize)> {
    let mut states = BTreeSet::from([(counts, wins)]);
    for _ in played..rounds {
        states = advance(&states);
    }
    states
}

/// Every (counts, tracked wins) the rules reach after all of `race`'s rounds.
fn states_at_end(race: Race) -> BTreeSet<(Vec<u32>, usize)> {
    let mut counts = vec![0; race.rounds + 1];
    counts[0] = race.players;
    let mut states = BTreeSet::from([(counts, 0)]);
    for round in 0..race.rounds {
        if round == race.played {
            states.retain(|(_, wins)| *wins == race.wins);
        }
        states = advance(&states);
    }
    if race.played == race.rounds {
        states.retain(|(_, wins)| *wins == race.wins);
    }
    states
}

/// Every state one round on.
fn advance(states: &BTreeSet<(Vec<u32>, usize)>) -> BTreeSet<(Vec<u32>, usize)> {
    let mut next = BTreeSet::new();
    for (counts, tracked) in states {
        next.extend(round_outcomes(counts, *tracked));
    }
    next
}

/// The best and worst rank for each final win count the states reach.
pub(crate) fn final_ranks(players: u32, states: &BTreeSet<(Vec<u32>, usize)>) -> Vec<FinalRank> {
    let mut by_wins: BTreeMap<usize, (u32, u32)> = BTreeMap::new();
    for (counts, wins) in states {
        let above: u32 = counts[wins + 1..].iter().sum();
        let at_or_above: u32 = counts[*wins..].iter().sum::<u32>() - 1;
        let entry = by_wins.entry(*wins).or_insert((above, at_or_above));
        entry.0 = entry.0.min(above);
        entry.1 = entry.1.max(at_or_above);
    }
    debug_assert!(by_wins.values().all(|(a, b)| *a < players && *b < players));
    by_wins
        .into_iter()
        .map(|(wins, (above, at_or_above))| FinalRank {
            wins,
            best: above + 1,
            worst: at_or_above + 1,
        })
        .collect()
}

/// Whether `race` is a race [`outlook`] and the simulation can run on.
#[must_use]
pub(crate) fn check(race: Race) -> bool {
    race.players > 0 && race.rounds <= MAX_ROUNDS && race.played <= race.rounds && race.wins <= race.played
}
