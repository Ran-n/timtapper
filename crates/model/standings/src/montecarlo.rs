/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:25.970374
+ Revised: 	2026/12/26 02:25:13.933403
*/

//! The likely finish of a record in progress: seeded simulation of the rounds left, with the same pairing rules as
//! `band`. It starts from a standings table when there is one, else from a fresh field whose tracked player's played
//! rounds are drawn to hold its record. The tracked player wins each round to come with the chance it is given (a coin
//! when none is); every match between others is a coin, since nothing is known about them beyond their record.
//!
//! The trials run in steps ([`Simulation::step`]), so a screen can draw between them. Every simulated finish of a fresh
//! field lies inside the exact bounds of [`crate::outlook`], and of a table inside those of [`crate::field_outlook`].

use tracing::debug;

use crate::bounds::{Race, check};
use crate::play::{Field, attempt};
use crate::rng::SplitMix;

/// A player of a standings table, as the simulation starts from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    /// Rounds won (byes count).
    pub wins: usize,
    /// The opponents' match-win rate so far (0.0 to 1.0), when the table has it.
    pub omw: Option<f64>,
}

/// The field after a round, from its standings table.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// The round the table is of.
    pub round: usize,
    /// The tracked player's row.
    pub own: Seat,
    /// Everyone else's.
    pub others: Vec<Seat>,
}

/// What to simulate.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// The tracked record. With a table, it may hold more rounds than the table does (results known since).
    pub race: Race,
    /// The field to start from; `None` for a fresh one.
    pub table: Option<Table>,
    /// The tracked player's chance (0.0 to 1.0) of winning each round to come, the next first. The last one stands for
    /// every round after it; empty means a coin.
    pub chances: Vec<f64>,
}

/// The tracked player's place in the field: the band between the 10th and 90th percentile of the simulated finishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    /// The best rank in the band.
    pub from: u32,
    /// The worst rank in the band.
    pub to: u32,
}

/// The simulated finishes, best first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estimate {
    ranks: Vec<u32>,
}

impl Estimate {
    /// Trials run.
    #[must_use]
    pub fn trials(&self) -> usize {
        self.ranks.len()
    }

    /// The median finish.
    #[must_use]
    pub fn median(&self) -> u32 {
        self.at(50)
    }

    /// The 10th to 90th percentile.
    #[must_use]
    pub fn band(&self) -> Band {
        Band {
            from: self.at(10),
            to: self.at(90),
        }
    }

    /// The share of trials (0.0 to 1.0) that finish at `top` or better.
    #[must_use]
    pub fn chance(&self, top: u32) -> f64 {
        share_of(self.ranks.partition_point(|rank| *rank <= top), self.ranks.len())
    }

    fn at(&self, percent: usize) -> u32 {
        self.ranks[(self.ranks.len() * percent / 100).min(self.ranks.len() - 1)]
    }
}

/// `hits` out of `total` as a fraction.
fn share_of(hits: usize, total: usize) -> f64 {
    let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    count(hits) / count(total)
}

/// A simulation in progress.
#[derive(Debug, Clone)]
pub struct Simulation {
    field: Field,
    rng: SplitMix,
    ranks: Vec<u32>,
    trials: usize,
    /// The results played, thrown away or not.
    spent: usize,
    /// The attempts thrown away since the last that held.
    misses: usize,
}

/// The trials of one answer: enough for a chance to settle within about four points.
pub const TRIALS: usize = 500;
/// The fewest trials worth showing a chance from.
const FEWEST_TRIALS: usize = 50;
/// The most results played for one answer, those of attempts thrown away too: about half a second on a PC in all. A
/// record hard to draw (the only winless player of an odd field, who must get the bye) throws nearly all of them away.
const MOST_RESULTS: usize = 5_000_000;
/// The attempts thrown away in a row before the record is taken for one no draw reaches.
const MOST_MISSES: usize = 1_000;
/// The results played between two looks at the screen: about a frame or two on a phone.
const STEP_RESULTS: usize = 40_000;

impl Simulation {
    /// A simulation of `ask` from `seed`: [`TRIALS`] trials, fewer for a very big field. `None` for a record that can't be
    /// (see [`crate::outlook`]), a table that doesn't fit it, or a field too big for a useful number of trials.
    #[must_use]
    pub fn new(ask: &Ask, seed: u64) -> Option<Self> {
        if !check(ask.race) {
            return None;
        }
        let field = Field::of(ask)?;
        let trials = (MOST_RESULTS / field.results().max(1)).min(TRIALS);
        (trials >= FEWEST_TRIALS).then(|| Self {
            field,
            rng: SplitMix::new(seed),
            ranks: Vec::with_capacity(trials),
            trials,
            spent: 0,
            misses: 0,
        })
    }

    /// Plays about `STEP_RESULTS` results more; whether there are more to play. `None` when no draw reaches the record.
    pub fn step(&mut self) -> Option<bool> {
        let until = self.spent + STEP_RESULTS;
        while self.more() && self.spent < until {
            if let Some(rank) = attempt(&self.field, &mut self.rng, &mut self.spent) {
                self.ranks.push(rank);
                self.misses = 0;
            } else {
                self.misses += 1;
            }
            if self.misses >= MOST_MISSES {
                return None;
            }
        }
        Some(self.more())
    }

    fn more(&self) -> bool {
        self.ranks.len() < self.trials && self.spent < MOST_RESULTS
    }

    /// The estimate of the trials run so far; `None` with too few to say a chance from.
    #[must_use]
    pub fn finish(mut self) -> Option<Estimate> {
        if self.ranks.len() < FEWEST_TRIALS {
            return None;
        }
        self.ranks.sort_unstable();
        let estimate = Estimate { ranks: self.ranks };
        debug!(
            trials = estimate.trials(),
            median = estimate.median(),
            "simulated a record's finish"
        );
        Some(estimate)
    }
}

/// The whole simulation of `ask` at once, for callers with no screen to keep drawing.
#[must_use]
pub fn simulate(ask: &Ask, seed: u64) -> Option<Estimate> {
    let mut simulation = Simulation::new(ask, seed)?;
    while simulation.step()? {}
    simulation.finish()
}
