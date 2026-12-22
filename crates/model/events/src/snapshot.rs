/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 23:30:58.674916
+ Revised: 	2026/12/22 23:30:58.674916
*/

//! An event as it stood before a change, kept so the change can be undone: the link of a hand-made event to TCG+ (item
//! 48) and the merge of two events (item 49). It holds everything the event is made of: its fields and marks, its
//! rounds with their games and marks, and the standings saved for each round.

use std::collections::BTreeMap;

use crate::{Event, StandingRow};

/// One event, its standings included, as it was stored.
#[derive(Debug, Clone, PartialEq)]
pub struct EventSnapshot {
    /// The event with its rounds, games and marks.
    pub event: Event,
    /// The standings saved for each round, by round number (a round with none is absent).
    pub standings: BTreeMap<u32, Vec<StandingRow>>,
}
