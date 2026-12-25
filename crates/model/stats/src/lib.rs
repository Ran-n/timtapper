/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.713109
+ Revised: 	2026/12/25 17:59:58.953592
*/

//! Derived statistics, ported from `stats/compute.py`. Pure functions over events, so the stats screen and the
//! share cards compute the same numbers. Two levels: matches (rounds; a best of 3 won 2-1 is one win) and games.
//! Records, win rates, matchups and recent form count matches; turn order and who chose it count games. Anything
//! still being played never counts. A bye wins its event's standing (`Event::record`) but is no match here: it had
//! no opponent and nothing was played, so it stays out of win rates and matchups and is counted on its own.

mod filters;
mod format;
mod history;
mod listing;
mod matchups;
mod name_suggestions;
mod opponents;
mod played;
mod summary;

pub use filters::{Filters, filter_events};
pub use format::percent;
pub use history::History;
pub use listing::{ListKey, Listing, Order, arranged};
pub use matchups::{Matchup, best_and_worst, matchups};
pub use name_suggestions::name_suggestions;
pub use opponents::{
    OpponentKey, OpponentRound, OpponentStats, any_named, fold_name, members_by_name, opponent_key, opponents,
};
pub use played::{GameOrder, GamePlayed, MatchOrder, MatchResult, games, matches};
pub use summary::{Summary, own_leaders, summarize};

/// How many of the latest match results the recent form shows.
pub const RECENT_FORM: usize = 10;

/// Matches against one leader before it can be a best or worst matchup.
pub const MIN_MATCHUP_GAMES: usize = 3;
