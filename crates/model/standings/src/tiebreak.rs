/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:26.376876
+ Revised: 	2026/12/26 02:25:14.124835
*/

//! The tiebreakers and the order of a standings table: match points, then OMW, then OOMW (checked on two real
//! TCG+ tables: 0 adjacent pairs out of order on 1 280 players; OGW doesn't decide the order in best-of-one).
//!
//! Byes are wins for match points and are left out of win rates. A player's match-win rate is its match wins over
//! its matches played (0 with none). OMW is the mean of the opponents' match-win rates, each floored at
//! [`WIN_RATE_FLOOR`]; OOMW is the mean of the opponents' OMW. A full tie keeps the table's order.

use std::cmp::Ordering;

/// Match points for a win, and for a bye.
pub const MATCH_POINTS_WIN: u32 = 3;

/// The lowest win rate an opponent counts for in OMW (TCG+'s floor).
pub const WIN_RATE_FLOOR: f64 = 0.33;

/// One player's results: byes, match wins and losses (the app has no draws), and the index of each opponent met
/// (one entry per match, in any order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Rounds won by a bye.
    pub byes: u32,
    /// Matches won.
    pub match_wins: u32,
    /// Matches lost.
    pub match_losses: u32,
    /// The index (in the table) of each opponent met.
    pub opponents: Vec<usize>,
}

/// A player's computed standing: match points, OMW and OOMW (fractions, 0.0 to 1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// Match points: 3 for each win and bye.
    pub points: u32,
    /// Opponents' match-win rate, each floored.
    pub omw: f64,
    /// Opponents' OMW.
    pub oomw: f64,
}

/// The match-win rate of a player with `wins` and `losses` in matches (0 with none).
#[must_use]
pub fn win_rate(wins: u32, losses: u32) -> f64 {
    let played = wins + losses;
    if played == 0 {
        return 0.0;
    }
    f64::from(wins) / f64::from(played)
}

/// `rate` floored at [`WIN_RATE_FLOOR`], as OMW counts an opponent.
#[must_use]
pub fn win_rate_floored(rate: f64) -> f64 {
    rate.max(WIN_RATE_FLOOR)
}

/// The mean of `values`; [`WIN_RATE_FLOOR`] with none (a player who met nobody shows the floor).
#[must_use]
pub fn mean_of(values: &[f64]) -> f64 {
    mean_or_floor(values.iter().copied())
}

/// The mean of `values` without collecting them (this runs for every player of a simulated field).
fn mean_or_floor(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0_u32), |(sum, count), v| (sum + v, count + 1));
    if count == 0 {
        return WIN_RATE_FLOOR;
    }
    sum / f64::from(count)
}

/// Every entry's match-win rate, in the table's order.
fn rates(entries: &[Entry]) -> Vec<f64> {
    entries.iter().map(|e| win_rate(e.match_wins, e.match_losses)).collect()
}

/// The points of `entry`: 3 for each win and bye.
fn points(entry: &Entry) -> u32 {
    MATCH_POINTS_WIN * (entry.match_wins + entry.byes)
}

/// The opponents of `entry` that are in the table (an index past the table is ignored).
fn known(entry: &Entry, players: usize) -> impl Iterator<Item = usize> + '_ {
    entry.opponents.iter().copied().filter(move |q| *q < players)
}

/// Every player's OMW and OOMW, from the table's rates: OMW is the mean of the opponents' floored match-win rates;
/// OOMW the mean of the opponents' OMW.
fn opponent_tables(entries: &[Entry]) -> (Vec<f64>, Vec<f64>) {
    let rates = rates(entries);
    let players = entries.len();
    let opp_win: Vec<f64> = (0..players)
        .map(|q| mean_or_floor(known(&entries[q], players).map(|o| win_rate_floored(rates[o]))))
        .collect();
    let opp_opp_win: Vec<f64> = (0..players)
        .map(|q| mean_or_floor(known(&entries[q], players).map(|o| opp_win[o])))
        .collect();
    (opp_win, opp_opp_win)
}

/// The standing of every entry, in the table's order.
#[must_use]
pub fn standings(entries: &[Entry]) -> Vec<Standing> {
    let (opp_win, opp_opp_win) = opponent_tables(entries);
    (0..entries.len())
        .map(|q| Standing {
            points: points(&entries[q]),
            omw: opp_win[q],
            oomw: opp_opp_win[q],
        })
        .collect()
}

/// The table's order (best first): indices into `entries`, by match points, then OMW, then OOMW; a full tie keeps
/// the table's order.
#[must_use]
pub fn order(entries: &[Entry]) -> Vec<usize> {
    let table = standings(entries);
    let mut idx: Vec<usize> = (0..entries.len()).collect();
    idx.sort_by(|a, b| compare(&table[*a], &table[*b]).then(a.cmp(b)));
    idx
}

/// The place of `player` in the table (1 is the best): one more than the players ranked above it.
#[must_use]
pub fn place(entries: &[Entry], player: usize) -> Option<usize> {
    if player >= entries.len() {
        return None;
    }
    let table = standings(entries);
    let mine = table[player];
    let above = (0..entries.len())
        .filter(|q| *q != player)
        .filter(|q| compare(&table[*q], &mine).then(q.cmp(&player)) == Ordering::Less)
        .count();
    Some(above + 1)
}

/// How many players rank above the first entry, and how many tie with it on everything the table orders by.
pub(crate) fn above_and_tied(entries: &[Entry]) -> (usize, usize) {
    let table = standings(entries);
    let Some((mine, others)) = table.split_first() else {
        return (0, 0);
    };
    let count = |wanted: Ordering| others.iter().filter(|o| compare(o, mine) == wanted).count();
    (count(Ordering::Less), count(Ordering::Equal))
}

/// `Less` when `a` ranks above `b`.
fn compare(a: &Standing, b: &Standing) -> Ordering {
    b.points
        .cmp(&a.points)
        .then_with(|| b.omw.total_cmp(&a.omw))
        .then_with(|| b.oomw.total_cmp(&a.oomw))
}
