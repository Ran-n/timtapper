/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:02:26.755893
+ Revised: 	2026/12/22 19:33:10.669705
*/

//! How you do against each opposing leader, and your best and worst matchups.

use std::cmp::Ordering;
use std::collections::HashMap;

use timtapper_events::{Event, LeaderRef, Record};

use crate::played::GamePlayed;
use crate::{Filters, games, matches};

/// Your matches and games against one opposing leader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matchup {
    /// The opposing leader. A round whose leader isn't picked yet ("leader to fill") is in the records but in no matchup.
    /// Always `Some` in the list [`matchups`] returns.
    pub opponent: Option<LeaderRef>,
    /// Matches.
    pub record: Record,
    /// Games you went first in.
    pub first: Record,
    /// Games you went second in.
    pub second: Record,
}

/// Results split by `side`: `Some(true)` into the first record, `Some(false)` into the second, `None` into neither.
pub(crate) fn tally(games: &[&GamePlayed], side: impl Fn(&GamePlayed) -> Option<bool>) -> (Record, Record) {
    let pick = |want: bool| Record::of(games.iter().filter(|g| side(g) == Some(want)).map(|g| g.result));
    (pick(true), pick(false))
}

/// Per opposing leader, most-played first; ties go to the better win rate, then the leader's code.
#[must_use]
pub fn matchups(events: &[Event], filters: &Filters) -> Vec<Matchup> {
    let mut records: HashMap<LeaderRef, Record> = HashMap::new();
    for m in matches(events, filters) {
        // a round with no leader picked yet counts in the records (summary, win rates) but names no matchup
        let Some(opponent) = m.opponent else { continue };
        let record = records.entry(opponent).or_default();
        *record = record.counting(m.result);
    }
    let played = games(events, filters);
    let mut out: Vec<Matchup> = records
        .into_iter()
        .map(|(opponent, record)| {
            let against: Vec<&GamePlayed> = played
                .iter()
                .filter(|g| g.opponent.as_ref() == Some(&opponent))
                .collect();
            let (first, second) = tally(&against, |g| g.went_first);
            Matchup {
                opponent: Some(opponent),
                record,
                first,
                second,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.record
            .games()
            .cmp(&a.record.games())
            .then_with(|| by_rate(b.record, a.record))
            .then_with(|| a.opponent.cmp(&b.opponent))
    });
    out
}

/// Records ordered by win rate, compared exactly.
pub(crate) fn by_rate(a: Record, b: Record) -> Ordering {
    if a.rate_below(b) {
        Ordering::Less
    } else if b.rate_below(a) {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

/// The highest and lowest win-rate matchups with at least `min_games` matches (at least 1). No worst when it would
/// win as often as the best: two matchups at the same rate aren't a best and a worst. Against the stand-in leader (it
/// can be several leaders) a matchup is never a best or a worst; it stays in the list. On equal rates both prefer the
/// matchup with more matches, then the earlier one in `ms`.
#[must_use]
pub fn best_and_worst(ms: &[Matchup], min_games: usize) -> (Option<&Matchup>, Option<&Matchup>) {
    let eligible = ms
        .iter()
        .filter(|m| m.opponent.as_ref().is_some_and(|o| !o.is_stand_in()) && m.record.games() >= min_games.max(1));
    let best = eligible.clone().reduce(|best, m| {
        let key = by_rate(m.record, best.record).then(m.record.games().cmp(&best.record.games()));
        if key == Ordering::Greater { m } else { best }
    });
    let worst = eligible.reduce(|worst, m| {
        let key = by_rate(m.record, worst.record).then(worst.record.games().cmp(&m.record.games()));
        if key == Ordering::Less { m } else { worst }
    });
    let worst = worst.filter(|w| best.is_some_and(|b| w.record.rate_below(b.record)));
    (best, worst)
}
