/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:44:11.427877
+ Revised: 	2026/12/24 19:27:23.748256
*/

//! One final record's search: the most and the fewest players who can finish above it, over every round the Swiss
//! rules allow. Used by `bounds`, one search per final record.
//!
//! The rules (Bandai Tournament Rules Manual): round 1 is random; after that players pair within their win group; an
//! odd group sends one player down to the next group, where that player plays one of its players (the pair-down);
//! with an odd total, one player of the lowest group gets a bye, which is a win. Players are interchangeable, so a
//! round is tracked as how many players have at least each number of wins, and the one player asked about (the
//! tracked one) by their own wins. Rematches are not ruled out (the rule only avoids them where it can, and the bounds
//! must not depend on that choice).
//!
//! Two facts keep the search small, and it still visits every case:
//!
//! - All a round leaves open is who wins each pair-down: a pair inside a group gives one winner and one loser whoever
//!   wins. So a round has one outcome per way its pair-downs can end.
//! - A player's wins grow by one at most per round, so with `left` rounds to play only the players with at least
//!   `target - left` wins can still finish level with `target`. The groups below that, and all those already above
//!   `target`, are each one crowd whose inside no longer matters: only that band is kept (`Band`).

use std::collections::HashSet;

use crate::bounds::{MAX_ROUNDS, Start};

/// The win counts a band can hold: 0 to `MAX_ROUNDS`, and one above them.
const WIDTH: usize = MAX_ROUNDS + 2;

/// A field between two rounds, as far as the target can feel it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Band {
    /// `at_least[w]`: the players with `w` wins or more, for `w` from the band's floor to `target + 1`; 0 elsewhere.
    at_least: [u32; WIDTH],
    /// The tracked player's wins.
    tracked: usize,
}

/// A final record to search for: `target` wins after `rounds`, in a field of `players`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Search {
    /// Everyone entered.
    pub(crate) players: u32,
    /// Swiss rounds in all.
    pub(crate) rounds: usize,
    /// The tracked player's wins at the end.
    pub(crate) target: usize,
}

/// The players who can finish above the target: `above` the fewest with more wins, `level` the most with as many or
/// more, the tracked one left out of both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Extremes {
    /// The fewest others with more wins.
    pub(crate) above: u32,
    /// The most others with at least as many wins.
    pub(crate) level: u32,
}

/// The round outcomes the searches of one answer may still try.
#[derive(Debug)]
pub(crate) struct Budget(pub(crate) u32);

impl Budget {
    /// Takes `outcomes` off; whether there were that many left.
    fn spend(&mut self, outcomes: u32) -> bool {
        let enough = self.0 >= outcomes;
        self.0 = self.0.saturating_sub(outcomes);
        enough
    }
}

/// Why a search has no extremes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoAnswer {
    /// No round the rules allow leads to the record.
    Unreachable,
    /// The budget ran out.
    TooBig,
}

impl Search {
    /// The lowest win count that matters with `left` rounds to play.
    fn floor(self, left: usize) -> usize {
        self.target.saturating_sub(left)
    }

    /// Searches from `start`, trying at most what is left of `budget`.
    pub(crate) fn run(self, start: &Start<'_>, budget: &mut Budget) -> Result<Extremes, NoAnswer> {
        let mut bands = HashSet::new();
        bands.insert(self.band_of(start.counts, start.wins, self.rounds - start.played));
        for round in start.played..self.rounds {
            keep_held(&mut bands, start.held, round);
            bands = self.play(&bands, self.rounds - round, budget)?;
        }
        keep_held(&mut bands, start.held, self.rounds);
        self.extremes(&bands).ok_or(NoAnswer::Unreachable)
    }

    /// The band of a whole field with `left` rounds to play.
    fn band_of(self, counts: &[u32], tracked: usize, left: usize) -> Band {
        let mut at_least = [0; WIDTH];
        for (wins, slot) in at_least
            .iter_mut()
            .enumerate()
            .take(self.target + 2)
            .skip(self.floor(left))
        {
            *slot = counts.iter().skip(wins).sum();
        }
        Band { at_least, tracked }
    }

    /// The extremes over the final bands of the tracked players who made the target.
    fn extremes(self, bands: &HashSet<Band>) -> Option<Extremes> {
        let made = || bands.iter().filter(|b| b.tracked == self.target);
        Some(Extremes {
            above: made().map(|b| b.at_least[self.target + 1]).min()?,
            level: made().map(|b| b.at_least[self.target] - 1).max()?,
        })
    }

    /// Every band one round on from `bands`, which have `left` rounds to play.
    fn play(self, bands: &HashSet<Band>, left: usize, budget: &mut Budget) -> Result<HashSet<Band>, NoAnswer> {
        let mut next = HashSet::with_capacity(bands.len());
        for band in bands {
            let round = Round::of(self, band, self.floor(left));
            let outcomes = 1_u32 << round.crosses;
            if !budget.spend(outcomes) {
                return Err(NoAnswer::TooBig);
            }
            for ended in 0..outcomes {
                next.extend(self.after(&round, ended, left - 1));
            }
        }
        Ok(next)
    }

    /// The bands after `round` when its pair-downs end as `ended` says (a bit each, set when the player sent down
    /// wins), with `left` rounds then to play: one for each result the tracked player can have.
    fn after(self, round: &Round<'_>, ended: u32, left: usize) -> impl Iterator<Item = Band> + use<> {
        let mut winners = round.winners;
        for (n, cross) in round.crosses().enumerate() {
            let sent_won = ended & (1 << n) != 0;
            if let Some(group) = if sent_won { Some(cross.from) } else { cross.against } {
                winners[group] += 1;
            }
        }
        let floor = self.floor(left);
        let mut at_least = [0; WIDTH];
        for wins in floor..=self.target + 1 {
            let won_up = if wins > 0 { winners[wins - 1] } else { 0 };
            at_least[wins] = round.band.at_least[wins] + won_up;
        }
        let before = round.band.tracked;
        round
            .results(before, ended)
            .map(move |won| before + usize::from(won))
            // one below the floor can't make the target any more, and one past it has overshot
            .filter(move |tracked| (floor..=self.target).contains(tracked))
            .map(move |tracked| Band { at_least, tracked })
    }
}

/// Keeps the bands whose tracked player has the wins `held` gives after `round`.
fn keep_held(bands: &mut HashSet<Band>, held: Option<(usize, usize)>, round: usize) {
    if let Some((_, wins)) = held.filter(|(at, _)| *at == round) {
        bands.retain(|b| b.tracked == wins);
    }
}

/// A pair-down: the group that sent a player down, and the group of the opponent (`None`: below the band).
#[derive(Debug, Clone, Copy, Default)]
struct Cross {
    from: usize,
    against: Option<usize>,
}

/// A round's pairing, before its pair-downs are played.
struct Round<'a> {
    /// The band being paired.
    band: &'a Band,
    /// Each group's winners from the pairs inside it, and the bye's.
    winners: [u32; WIDTH],
    /// The pairs inside each group.
    pairs: [u32; WIDTH],
    /// The group whose player has the bye, when it is in the band.
    bye: Option<usize>,
    cross: [Cross; WIDTH],
    crosses: usize,
}

impl<'a> Round<'a> {
    /// Pairs `band` from the top: the crowd above the target, then each group down to `floor`, then the crowd below.
    fn of(search: Search, band: &'a Band, floor: usize) -> Self {
        let top = search.target + 1;
        let mut round = Self {
            band,
            winners: [0; WIDTH],
            pairs: [0; WIDTH],
            bye: None,
            cross: [Cross::default(); WIDTH],
            crosses: 0,
        };
        let size = |group: usize| band.at_least[group] - if group < top { band.at_least[group + 1] } else { 0 };
        let whole = band.at_least[floor] == search.players;
        if whole && search.players % 2 == 1 {
            round.bye = (floor..=top).find(|g| size(*g) > 0);
        }
        let mut sent: Option<usize> = None;
        for group in (floor..=top).rev() {
            let mut free = size(group);
            if round.bye == Some(group) {
                free -= 1;
                round.winners[group] += 1;
            }
            if free == 0 {
                continue;
            }
            if let Some(from) = sent.take() {
                round.add(from, Some(group));
                free -= 1;
            }
            round.pairs[group] = free / 2;
            round.winners[group] += free / 2;
            sent = (free % 2 == 1).then_some(group);
        }
        if let Some(from) = sent {
            round.add(from, None);
        }
        round
    }

    fn add(&mut self, from: usize, against: Option<usize>) {
        self.cross[self.crosses] = Cross { from, against };
        self.crosses += 1;
    }

    fn crosses(&self) -> impl Iterator<Item = Cross> + '_ {
        self.cross[..self.crosses].iter().copied()
    }

    /// The results (won or not) a player of `group` can have when the pair-downs end as `ended` says: both from a pair
    /// inside the group, else those of the places it can have: the bye, the player sent down, or that one's opponent.
    fn results(&self, group: usize, ended: u32) -> impl Iterator<Item = bool> + use<> {
        let inside = self.pairs[group] > 0;
        let mut can = [inside, inside || self.bye == Some(group)];
        for (n, cross) in self.crosses().enumerate() {
            let sent_won = ended & (1 << n) != 0;
            if cross.from == group {
                can[usize::from(sent_won)] = true;
            }
            if cross.against == Some(group) {
                can[usize::from(!sent_won)] = true;
            }
        }
        [false, true].into_iter().filter(move |won| can[usize::from(*won)])
    }
}
