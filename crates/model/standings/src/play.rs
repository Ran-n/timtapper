/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:26.376876
+ Revised: 	2026/12/21 14:20:49.368755
*/

//! One simulated finish of a record in progress: the rounds left are paired by the rules and played by coins, and the
//! tracked player's first rounds are drawn to its record. The book of results is read by the tiebreakers.

use crate::bounds::Race;
use crate::rng::SplitMix;
use crate::tiebreak::{Entry, place};

/// One simulated finish: the tracked player's rank after the rounds left are played. `None` when no attempt drew a
/// pairing the rules allow for the tracked player's record within [`TRIES`].
pub(crate) fn one_finish(race: Race, rng: &mut SplitMix) -> Option<u32> {
    (0..TRIES).find_map(|_| try_finish(race, rng))
}

/// The most draws of a tracked record's order before a trial gives up.
const TRIES: usize = 1000;

/// The rounds' results of one attempt, with the tracked player's first rounds drawn to its record.
fn try_finish(race: Race, rng: &mut SplitMix) -> Option<u32> {
    let players = race.players as usize;
    let mut forced: Vec<bool> = (0..race.played).map(|i| i < race.wins).collect();
    rng.shuffle(&mut forced);
    let mut book = Book::new(players, race.rounds);
    for round in 0..race.rounds {
        let fixed = forced.get(round).copied();
        let plan = pair_round(&book.wins(), fixed, rng)?;
        if let Some(bye) = plan.bye {
            book.bye(bye);
        }
        for (a, b) in plan.matches {
            let a_wins = match (fixed, a, b) {
                (Some(result), 0, _) => result,
                (Some(result), _, 0) => !result,
                _ => rng.coin(),
            };
            if a_wins {
                book.play(a, b);
            } else {
                book.play(b, a);
            }
        }
    }
    u32::try_from(place(&book.entries, 0)?).ok()
}

/// Every player's results so far, kept as the tiebreakers read them.
struct Book {
    entries: Vec<Entry>,
}

impl Book {
    fn new(players: usize, rounds: usize) -> Self {
        let entry = Entry {
            byes: 0,
            match_wins: 0,
            match_losses: 0,
            opponents: Vec::with_capacity(rounds),
        };
        Self {
            entries: vec![entry; players],
        }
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
}

/// One round's pairing: the bye (a win) and the matches, as (first, second) player indices.
struct Plan {
    bye: Option<usize>,
    matches: Vec<(usize, usize)>,
}

/// Pairs a round as the rules do (see `pairing`): the bye in the lowest group, then each group from the top with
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
