/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.848405
+ Revised: 	2026/12/05 21:44:40.199459
*/

//! The stats screen's headline numbers.

use std::collections::{HashMap, HashSet};

use timtapper_events::{Event, GameResult, Kind, Record};

use crate::matchups::tally;
use crate::{Filters, MIN_MATCHUP_GAMES, Matchup, RECENT_FORM, best_and_worst, games, matches, matchups};

/// Everything the stats screen shows at the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Matches.
    pub record: Record,
    /// Every decided game.
    pub games: Record,
    /// Games you went first in.
    pub first: Record,
    /// Games you went second in.
    pub second: Record,
    /// Games whose turn order the die decided and you won the die (you chose).
    pub die_won: Record,
    /// Games whose turn order the die decided and you lost the die.
    pub die_lost: Record,
    /// Games where you chose the turn order.
    pub chose: Record,
    /// Games where your opponent did.
    pub opp_chose: Record,
    /// The last [`RECENT_FORM`] match results, oldest first.
    pub recent: Vec<GameResult>,
    /// Events with at least one decided match.
    pub events: usize,
    /// Byes.
    pub byes: usize,
    /// The best matchup (see [`best_and_worst`]).
    pub best: Option<Matchup>,
    /// The worst matchup.
    pub worst: Option<Matchup>,
}

/// The summary of the events `filters` keeps; every part counts the same events.
#[must_use]
pub fn summarize(events: &[Event], filters: &Filters) -> Summary {
    let shown: Vec<Event> = events.iter().filter(|ev| filters.matches(ev)).cloned().collect();
    let all = Filters::default();
    let ms = matches(&shown, &all);
    let played = games(&shown, &all);
    let gs: Vec<_> = played.iter().collect();
    let die: Vec<_> = played.iter().filter(|g| g.die_decided).collect();
    let (first, second) = tally(&gs, |g| g.went_first);
    let (die_won, die_lost) = tally(&die, |g| g.chose_turn);
    let (chose, opp_chose) = tally(&gs, |g| g.chose_turn);
    let ups = matchups(&shown, &all);
    let (best, worst) = best_and_worst(&ups, MIN_MATCHUP_GAMES);
    Summary {
        record: Record::of(ms.iter().map(|m| m.result)),
        games: Record::of(played.iter().map(|g| g.result)),
        first,
        second,
        die_won,
        die_lost,
        chose,
        opp_chose,
        recent: ms
            .iter()
            .skip(ms.len().saturating_sub(RECENT_FORM))
            .map(|m| m.result)
            .collect(),
        events: ms.iter().map(|m| m.event_id).collect::<HashSet<_>>().len(),
        byes: shown
            .iter()
            .flat_map(|ev| &ev.rounds)
            .filter(|r| r.kind == Kind::Bye)
            .count(),
        best: best.cloned(),
        worst: worst.cloned(),
    }
}

/// Your leaders (card codes) that have events, most-used first; ties by code.
#[must_use]
pub fn own_leaders(events: &[Event]) -> Vec<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for leader in events.iter().filter_map(|ev| ev.leader.as_ref()) {
        *counts.entry(leader.code.as_str()).or_default() += 1;
    }
    let mut out: Vec<(&str, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    out.into_iter().map(|(code, _)| code.to_owned()).collect()
}
