/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:25.970374
+ Revised: 	2026/12/21 14:20:47.498590
*/

//! The likely finish of a record in progress: seeded simulation of the rounds left, with the same pairing rules as
//! `pairing` and a coin for every match. The tracked player's played rounds are drawn to hold its record (a random
//! order of its wins and losses); the rest of the field's results are coins.
//!
//! Every simulated finish lies inside the exact bounds of [`crate::outlook`]: the simulation only plays what the
//! rules allow, and its ranks break ties the way the tiebreakers do, which the bounds allow either way.

use tracing::debug;

use crate::bounds::{Race, check};
use crate::play::one_finish;
use crate::rng::SplitMix;

/// The tracked player's place in the field: the band between the 10th and 90th percentile of the simulated finishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    /// The best rank in the band.
    pub from: u32,
    /// The worst rank in the band.
    pub to: u32,
}

/// The chance of finishing at or above a threshold rank.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Within {
    /// The threshold rank: finishing this or better.
    pub top: u32,
    /// The share of trials that finish that high (0.0 to 1.0).
    pub chance: f64,
}

/// The simulated finishes: the median, the 10th to 90th percentile band, and the chance of each threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// Trials run.
    pub trials: u32,
    /// The median finish.
    pub median: u32,
    /// The 10th to 90th percentile.
    pub band: Band,
    /// One chance per threshold asked for, in the order asked.
    pub within: Vec<Within>,
}

/// Simulates `trials` finishes of `race` from `seed`; `thresholds` are the ranks to report a chance for. `None` for
/// zero trials or a race that cannot be (see [`crate::outlook`]), or when the record can't be drawn in the rounds
/// played.
#[must_use]
pub fn simulate(race: Race, thresholds: &[u32], trials: u32, seed: u64) -> Option<Estimate> {
    if trials == 0 || !check(race) {
        return None;
    }
    let mut rng = SplitMix::new(seed);
    let mut ranks = Vec::with_capacity(trials as usize);
    for _ in 0..trials {
        ranks.push(one_finish(race, &mut rng)?);
    }
    ranks.sort_unstable();
    let estimate = summarise(&ranks, thresholds);
    debug!(trials, median = estimate.median, "simulated a record's finish");
    Some(estimate)
}

/// The estimate of the sorted finishes.
fn summarise(ranks: &[u32], thresholds: &[u32]) -> Estimate {
    let at = |share: usize| ranks[(ranks.len() * share / 100).min(ranks.len() - 1)];
    let trials = u32::try_from(ranks.len()).unwrap_or(u32::MAX);
    let within = thresholds
        .iter()
        .map(|top| {
            let hits = ranks.iter().filter(|r| *r <= top).count();
            Within {
                top: *top,
                chance: share_of(hits, ranks.len()),
            }
        })
        .collect();
    Estimate {
        trials,
        median: at(50),
        band: Band {
            from: at(10),
            to: at(90),
        },
        within,
    }
}

/// `hits` out of `total` as a fraction.
fn share_of(hits: usize, total: usize) -> f64 {
    let hits = u32::try_from(hits).unwrap_or(u32::MAX);
    let total = u32::try_from(total).unwrap_or(u32::MAX);
    f64::from(hits) / f64::from(total)
}
