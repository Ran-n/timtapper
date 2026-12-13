/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/13 16:44:17.004236
+ Revised: 	2026/12/13 16:44:17.004236
*/

//! Where a Swiss record stands in its field, while the event is being played: which ranks the wins so far stand for.
//!
//! The OPTCG has no draws, so after `r` Swiss rounds about `players × C(r, k) / 2^r` players have won exactly `k`
//! (each round halves every score group). The players ahead are those with more wins; a record of `w` wins stands
//! for the ranks after them, as far as its own group reaches. Tiebreakers (opponents' win rates) aren't known, so it
//! is an estimate, and the screen says "about".

use crate::{Event, Kind, Round};

/// The most Swiss rounds counted: no event has more, and `C(r, k)` stays exact in `u64` far past it.
pub const MAX_SWISS_ROUNDS: usize = 20;

/// The ranks a record stands for in a field of `players`: from `from` to `to`, both counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Projection {
    /// The best rank the record stands for.
    pub from: u32,
    /// The worst rank the record stands for.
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

impl Event {
    /// Where the Swiss record stands while the event is being played (byes count as wins, top-cut rounds and
    /// rounds without a result don't count): `None` without a player count, once a placement is set, after
    /// dropping, or before a Swiss round has a result.
    #[must_use]
    pub fn projection(&self) -> Option<Projection> {
        let players = self.players?;
        if self.placement.is_some() || self.dropped {
            return None;
        }
        let swiss = self.rounds.iter().filter(|r| r.kind != Kind::TopCut);
        let decided: Vec<_> = swiss.filter_map(Round::result).collect();
        let wins = decided.iter().filter(|r| **r == crate::GameResult::Win).count();
        standing(players, decided.len(), wins)
    }
}

/// The ranks `wins` out of `rounds` Swiss rounds stand for among `players`; `None` for no rounds, more rounds than
/// [`MAX_SWISS_ROUNDS`], no players, or more wins than rounds.
#[must_use]
pub fn standing(players: u32, rounds: usize, wins: usize) -> Option<Projection> {
    if players == 0 || rounds == 0 || rounds > MAX_SWISS_ROUNDS || wins > rounds {
        return None;
    }
    let paths = 2f64.powi(i32::try_from(rounds).ok()?);
    let share = |k: usize| f64::from(players) * binomial(rounds, k) / paths;
    let ahead: f64 = (wins + 1..=rounds).map(share).sum();
    let own = share(wins);
    // both ends rounded the same way, so the groups of one round follow each other without a gap
    let from = rank(ahead.round() + 1.0, players);
    let to = rank((ahead + own).round(), players).max(from);
    Some(Projection { from, to, players })
}

/// `C(n, k)`, exact for every `n` up to [`MAX_SWISS_ROUNDS`].
fn binomial(n: usize, k: usize) -> f64 {
    let k = k.min(n - k) as u64;
    let n = n as u64;
    let exact = (0..k).fold(1u64, |c, i| c * (n - i) / (i + 1));
    #[expect(clippy::cast_precision_loss, reason = "C(20, 10) = 184 756, far below 2^52")]
    let as_float = exact as f64;
    as_float
}

/// `value` as a rank between 1 and `players`.
fn rank(value: f64, players: u32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 1..=players first, which a u32 holds"
    )]
    let rank = value.clamp(1.0, f64::from(players)) as u32;
    rank
}
