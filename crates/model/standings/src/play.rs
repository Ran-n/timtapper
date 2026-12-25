/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:26.376876
+ Revised: 	2026/12/25 17:59:58.313588
*/

//! One simulated finish of a record in progress: the rounds left are paired by the rules and played by coins, the
//! tracked player's by the chances given; its results already known are drawn to its record. The book of results is
//! read by the tiebreakers. A field that starts from a standings table carries each player's opponents' win rate from it,
//! since the table doesn't say who met whom.

use std::cmp::Ordering;

use crate::montecarlo::{Ask, Seat};
use crate::rng::SplitMix;
use crate::tiebreak::{Entry, place, win_rate, win_rate_floored};

/// The field every trial starts from. Player 0 is the tracked one.
#[derive(Debug, Clone)]
pub(crate) struct Field {
    seats: Vec<Seat>,
    /// The rounds the seats already hold.
    start: usize,
    /// The rounds up to which the tracked player's results are known.
    played: usize,
    rounds: usize,
    /// The tracked player's wins among the known results the seats don't hold yet.
    known_wins: usize,
    chances: Vec<f64>,
}

impl Field {
    /// The field `ask` starts from; `None` when its table doesn't fit its record.
    pub(crate) fn of(ask: &Ask) -> Option<Self> {
        let race = ask.race;
        let (start, seats) = match &ask.table {
            Some(table) => (table.round, [&[table.own], table.others.as_slice()].concat()),
            None => (0, vec![Seat { wins: 0, omw: None }; race.players as usize]),
        };
        let known_wins = race.wins.checked_sub(seats[0].wins)?;
        let fits = start <= race.played && known_wins <= race.played - start && seats.iter().all(|s| s.wins <= start);
        fits.then(|| Self {
            seats,
            start,
            played: race.played,
            rounds: race.rounds,
            known_wins,
            chances: ask.chances.clone(),
        })
    }

    /// The results one trial plays.
    pub(crate) fn results(&self) -> usize {
        self.seats.len() * (self.rounds - self.start).max(1)
    }

    /// A table's opponents' win rate `omw`, as those opponents should end: each plays the rounds left too, taken as even.
    /// Kept as it stands, a table of round 1 would hold every winner at the 33 % floor (they beat a 0-1) and every loser
    /// at 100 %, for good.
    fn settled(&self, omw: f64) -> f64 {
        let count = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        let left = count(self.rounds.saturating_sub(self.start));
        (omw * count(self.start) + 0.5 * left) / count(self.rounds)
    }

    /// The tracked player's chance in `round` (from 0), one of those to come.
    fn chance(&self, round: usize) -> f64 {
        let to_come = round - self.played;
        self.chances
            .get(to_come)
            .or(self.chances.last())
            .copied()
            .unwrap_or(0.5)
    }
}

/// One simulated finish: the tracked player's rank after the rounds left are played. `None` when no attempt drew a
/// pairing the rules allow for the tracked player's record within [`TRIES`].
pub(crate) fn one_finish(field: &Field, rng: &mut SplitMix) -> Option<u32> {
    (0..TRIES).find_map(|_| try_finish(field, rng))
}

/// The most draws of a tracked record's order before a trial gives up.
const TRIES: usize = 1000;

/// The rounds' results of one attempt, with the tracked player's known rounds drawn to its record.
fn try_finish(field: &Field, rng: &mut SplitMix) -> Option<u32> {
    let mut forced: Vec<bool> = (field.start..field.played)
        .map(|round| round - field.start < field.known_wins)
        .collect();
    rng.shuffle(&mut forced);
    let mut book = Book::new(field);
    for round in field.start..field.rounds {
        let fixed = forced.get(round - field.start).copied();
        let plan = pair_round(&book.wins(), fixed, rng)?;
        if let Some(bye) = plan.bye {
            book.bye(bye);
        }
        for (a, b) in plan.matches {
            let mut own = || fixed.unwrap_or_else(|| rng.chance(field.chance(round)));
            let a_wins = match (a, b) {
                (0, _) => own(),
                (_, 0) => !own(),
                _ => rng.coin(),
            };
            if a_wins {
                book.play(a, b);
            } else {
                book.play(b, a);
            }
        }
    }
    u32::try_from(book.place_of_tracked(field)?).ok()
}

/// Every player's results so far, kept as the tiebreakers read them.
struct Book {
    entries: Vec<Entry>,
}

impl Book {
    /// The seats' results: a seat's rounds not won count as lost.
    fn new(field: &Field) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let entries = field
            .seats
            .iter()
            .map(|seat| Entry {
                byes: 0,
                match_wins: count(seat.wins),
                match_losses: count(field.start - seat.wins),
                opponents: Vec::with_capacity(field.rounds - field.start),
            })
            .collect();
        Self { entries }
    }

    /// Each player's wins so far, byes included.
    fn wins(&self) -> Vec<usize> {
        self.entries.iter().map(|e| (e.match_wins + e.byes) as usize).collect()
    }

    fn bye(&mut self, player: usize) {
        self.entries[player].byes += 1;
    }

    fn play(&mut self, winner: usize, loser: usize) {
        self.entries[winner].match_wins += 1;
        self.entries[loser].match_losses += 1;
        self.entries[winner].opponents.push(loser);
        self.entries[loser].opponents.push(winner);
    }

    /// The tracked player's place once every round is played.
    fn place_of_tracked(&self, field: &Field) -> Option<usize> {
        if field.start == 0 {
            return place(&self.entries, 0);
        }
        let wins = self.wins();
        let mine = self.omw_since(field, 0);
        let above = (1..wins.len())
            .filter(|p| match wins[*p].cmp(&wins[0]) {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => self.omw_since(field, *p) > mine,
            })
            .count();
        Some(above + 1)
    }

    /// The opponents' match-win rate of `player` at the end: for the rounds the table holds, its rate as it should end
    /// (`settled`; even when it gives none), and the final rates of the opponents met since.
    fn omw_since(&self, field: &Field, player: usize) -> f64 {
        let held = f64::from(u32::try_from(field.start).unwrap_or(u32::MAX));
        let so_far = held * field.settled(field.seats[player].omw.unwrap_or(0.5));
        let rate = |q: &usize| win_rate_floored(win_rate(self.entries[*q].match_wins, self.entries[*q].match_losses));
        let since = self.entries[player].opponents.iter().map(rate);
        let (sum, met) = since.fold((so_far, held), |(sum, met), rate| (sum + rate, met + 1.0));
        sum / met
    }
}

/// One round's pairing: the bye (a win) and the matches, as (first, second) player indices.
struct Plan {
    bye: Option<usize>,
    matches: Vec<(usize, usize)>,
}

/// Pairs a round as the rules do (see `band`): the bye in the lowest group, then each group from the top with
/// the player sent down from above; players within a group are drawn at random. `None` when the bye falls on the
/// tracked player (player 0) against its drawn result, or no pairing is left.
fn pair_round(wins: &[usize], fixed: Option<bool>, rng: &mut SplitMix) -> Option<Plan> {
    let mut free: Vec<bool> = vec![true; wins.len()];
    let mut bye = None;
    if wins.len() % 2 == 1 {
        let low = wins.iter().copied().min()?;
        let bottom: Vec<usize> = (0..wins.len())
            .filter(|p| wins[*p] == low && !(*p == 0 && fixed == Some(false)))
            .collect();
        let chosen = *bottom.get(rng.below(bottom.len().max(1)))?;
        free[chosen] = false;
        bye = Some(chosen);
    }
    let top = wins.iter().copied().max().unwrap_or(0);
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); top + 1];
    for (p, w) in wins.iter().enumerate() {
        if free[p] {
            groups[*w].push(p);
        }
    }
    let mut matches = Vec::new();
    let mut carry: Option<usize> = None;
    for mut members in groups.into_iter().rev() {
        rng.shuffle(&mut members);
        if let Some(sent) = carry.take() {
            let Some(opponent) = members.pop() else {
                carry = Some(sent);
                continue;
            };
            matches.push((sent, opponent));
        }
        if members.len() % 2 == 1 {
            carry = members.pop();
        }
        matches.extend(members.chunks(2).map(|pair| (pair[0], pair[1])));
    }
    if carry.is_some() {
        return None;
    }
    Some(Plan { bye, matches })
}
