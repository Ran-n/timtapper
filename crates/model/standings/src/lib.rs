/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:25.606295
+ Revised: 	2026/12/21 15:20:56.012614
*/

//! timtapper's standings math, with no I/O: the tiebreakers (OMW, OOMW) and the order they give, the Swiss and
//! top-cut table of the rules, the best and worst finish a record can still reach under the Swiss pairing rules,
//! the simulated finish of a record in progress, and the top cut's path from a seed.

mod bounds;
mod field;
mod format;
mod montecarlo;
mod pairing;
mod play;
mod rng;
mod target;
mod tiebreak;
mod topcut;

pub use bounds::{FinalRank, MAX_ROUNDS, Outlook, Race, outlook};
pub use field::{Field, Memo, field_outlook};
pub use format::{Format, format_for};
pub use montecarlo::{Band, Estimate, Within, simulate};
pub use pairing::round_outcomes;
pub use rng::SplitMix;
pub use target::{Status, Target, reach};
pub use tiebreak::{
    Entry, MATCH_POINTS_WIN, Standing, WIN_RATE_FLOOR, mean_of, order, place, standings, win_rate, win_rate_floored,
};
pub use topcut::{TopCut, top_cut};
