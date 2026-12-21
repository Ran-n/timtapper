/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:27.061316
+ Revised: 	2026/12/21 14:20:49.920656
*/

//! Whether a target rank (the cut, or a prize threshold such as "top 64") is still reachable from a record, and the
//! record it takes: built from the exact [`Outlook`], so it never promises what the rules forbid.

use crate::bounds::{Outlook, Race};

/// What a target rank means for the record now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Every remaining outcome finishes at or inside the target, even losing every tie.
    Guaranteed,
    /// Some outcome finishes inside the target; the others don't.
    Possible,
    /// No outcome finishes inside the target.
    OutOfReach,
}

/// The answer for one target rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// The target rank.
    pub rank: u32,
    /// Whether it is guaranteed, possible or out of reach.
    pub status: Status,
    /// The fewest rounds still to win that can reach it (some outcome; ties go our way).
    pub fewest_wins_needed: Option<usize>,
    /// The fewest rounds still to win that reach it whatever the other results (ties lost).
    pub surely_wins_needed: Option<usize>,
}

/// The status of `rank` for `race`, given its exact `outlook`.
#[must_use]
pub fn reach(race: Race, outlook: &Outlook, rank: u32) -> Target {
    let left = race.rounds - race.played;
    let fewest = outlook.finals.iter().filter(|f| f.best <= rank).map(|f| f.wins).min();
    let surely = outlook.finals.iter().filter(|f| f.worst <= rank).map(|f| f.wins).min();
    let status = if outlook.worst() <= rank {
        Status::Guaranteed
    } else if outlook.best() <= rank {
        Status::Possible
    } else {
        Status::OutOfReach
    };
    Target {
        rank,
        status,
        fewest_wins_needed: fewest.map(|w| w.saturating_sub(race.wins).min(left)),
        surely_wins_needed: surely.map(|w| w.saturating_sub(race.wins).min(left)),
    }
}
