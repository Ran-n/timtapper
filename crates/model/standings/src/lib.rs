/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:25.606295
+ Revised: 	2026/12/25 17:59:58.106103
*/

//! timtapper's standings math, with no I/O: the tiebreakers (OMW, OOMW) and the order they give, the Swiss and
//! top-cut table of the rules, the best and worst finish a record can still reach under the Swiss pairing rules,
//! the simulated finish of a record in progress with the tracked player's own win rate, and the tops of a field.

mod band;
mod bounds;
mod field;
mod form;
mod format;
mod montecarlo;
mod play;
mod rng;
mod target;
mod tiebreak;
mod tops;

pub use bounds::{FinalRank, MAX_ROUNDS, Outlook, Race, outlook};
pub use field::{Field, Memo, field_outlook};
pub use form::{ENOUGH_MATCHES, chance_against, general_chance};
pub use format::{Format, format_for};
pub use montecarlo::{Ask, Band, Estimate, Seat, Simulation, TRIALS, Table, simulate};
pub use rng::SplitMix;
pub use target::{Status, Target, reach};
pub use tiebreak::{
    Entry, MATCH_POINTS_WIN, Standing, WIN_RATE_FLOOR, mean_of, order, place, standings, win_rate, win_rate_floored,
};
pub use tops::{Sure, tops};
