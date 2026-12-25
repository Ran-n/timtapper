/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 16:00:00.000000
+ Revised: 	2026/12/25 17:59:57.942241
*/

//! The exact bounds of a field as it stands: the real win distribution after the rounds played (from a standings table
//! TCG+ gives), not a fresh field of players all at zero. The rules and the search are those of `bounds`; only the
//! starting counts differ. A `Memo` keeps the answers of the fields asked about, since the event screen asks again on
//! every redraw.

use std::collections::BTreeMap;

use crate::bounds::{MAX_ROUNDS, Outlook, Race, Start, final_ranks, outlook};

/// A field part-way through its Swiss rounds: `counts[w]` players have `w` wins after `played` rounds, and the tracked
/// player has `wins`. `rounds` is the Swiss rounds in all. The counts are padded to `rounds + 1` by [`field_outlook`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Field {
    /// Players per win count, indexed by wins.
    pub counts: Vec<u32>,
    /// Rounds already played.
    pub played: usize,
    /// Swiss rounds in all.
    pub rounds: usize,
    /// The tracked player's wins after `played` rounds (byes count).
    pub wins: usize,
    /// The tracked player's record when it holds results the counts don't yet: the rounds it has played, and its wins.
    pub since: Option<(usize, usize)>,
}

/// The best and worst rank of every final the field can still reach, as [`outlook`] gives them for a fresh race.
/// `None` when the field can't be: no players, more rounds than [`MAX_ROUNDS`], played past the rounds, the tracked
/// wins past the rounds played or with no player on them, counts that don't fit the rounds, or a field too big to search.
#[must_use]
pub fn field_outlook(field: &Field) -> Option<Outlook> {
    let counts = padded(field)?;
    let players: u32 = counts.iter().sum();
    let start = Start {
        counts: &counts,
        played: field.played,
        wins: field.wins,
        held: field.since,
    };
    let (played, wins) = field.since.unwrap_or((field.played, field.wins));
    final_ranks(players, field.rounds, &start, wins..=wins + field.rounds - played)
}

/// The counts padded to one entry per win count of the rounds, or `None` when the field can't be read so.
fn padded(field: &Field) -> Option<Vec<u32>> {
    let valid = field.rounds <= MAX_ROUNDS
        && field.played <= field.rounds
        && field.wins <= field.played
        && field.counts.len() <= field.rounds + 1
        && field.counts.get(field.wins).is_some_and(|n| *n > 0)
        && field
            .counts
            .iter()
            .enumerate()
            .all(|(w, n)| *n == 0 || w <= field.played)
        && field.since.is_none_or(|(played, wins)| {
            (field.played..=field.rounds).contains(&played)
                && (field.wins..=field.wins + played - field.played).contains(&wins)
        });
    if !valid {
        return None;
    }
    let mut counts = field.counts.clone();
    counts.resize(field.rounds + 1, 0);
    Some(counts)
}

/// Answers for the fields asked about, kept so that asking again costs nothing. Bounded: past `LIMIT` fields the
/// memo is cleared, so it never grows with the events a person has played.
#[derive(Debug, Default)]
pub struct Memo {
    answers: BTreeMap<Ask, Option<Outlook>>,
    computed: u64,
}

/// What a memo answer is kept for: a field as it stands, or a fresh race from the start.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Ask {
    Field(Field),
    Race(Race),
}

/// The most answers kept before the memo starts over.
const LIMIT: usize = 64;

impl Memo {
    /// The field's outlook, computed on the first ask and kept for the next.
    pub fn outlook(&mut self, field: &Field) -> Option<Outlook> {
        self.answer(Ask::Field(field.clone()))
    }

    /// A fresh race's outlook (as [`outlook`]), computed on the first ask and kept for the next.
    pub fn race(&mut self, race: Race) -> Option<Outlook> {
        self.answer(Ask::Race(race))
    }

    fn answer(&mut self, ask: Ask) -> Option<Outlook> {
        if let Some(found) = self.answers.get(&ask) {
            return found.clone();
        }
        if self.answers.len() >= LIMIT {
            self.answers.clear();
        }
        self.computed += 1;
        let found = match &ask {
            Ask::Field(field) => field_outlook(field),
            Ask::Race(race) => outlook(*race),
        };
        self.answers.insert(ask, found.clone());
        found
    }

    /// How many fields were computed (not found in the memo): the count the tests and the timing read.
    #[must_use]
    pub fn computed(&self) -> u64 {
        self.computed
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, Memo, field_outlook};
    use crate::bounds::{Race, outlook};

    #[test]
    fn a_field_before_any_round_gives_the_same_bounds_as_the_race() {
        let field = Field {
            counts: vec![40],
            played: 0,
            rounds: 5,
            wins: 0,
            since: None,
        };
        let race = Race {
            players: 40,
            rounds: 5,
            played: 0,
            wins: 0,
        };
        assert_eq!(field_outlook(&field), outlook(race));
    }

    #[test]
    fn a_real_distribution_narrows_the_bounds() {
        // 8 players after 2 rounds: 2 on 2 wins, 4 on 1, 2 on 0; the tracked one is on 2 wins
        let field = Field {
            counts: vec![2, 4, 2],
            played: 2,
            rounds: 3,
            wins: 2,
            since: None,
        };
        let found = field_outlook(&field).expect("a field");
        // one round left: a loss keeps the tracked player on 2 wins, and the other 2-win player may win on to 3 (best
        // 2); a win puts it on 3 wins, where nobody else can reach (best and worst 1)
        assert_eq!(found.at(2).map(|f| f.best), Some(2), "{found:?}");
        assert_eq!(found.at(3).map(|f| (f.best, f.worst)), Some((1, 1)), "{found:?}");
        assert!(found.worst() <= 8);
    }

    #[test]
    fn a_field_that_cannot_be_is_refused() {
        let zero_on_tracked = Field {
            counts: vec![4, 0, 0],
            played: 1,
            rounds: 2,
            wins: 1,
            since: None,
        };
        assert_eq!(field_outlook(&zero_on_tracked), None);
        let too_long = Field {
            counts: vec![1, 1, 1, 1],
            played: 1,
            rounds: 2,
            wins: 0,
            since: None,
        };
        assert_eq!(field_outlook(&too_long), None);
    }

    #[test]
    fn asking_twice_computes_once() {
        let field = Field {
            counts: vec![20, 20, 14, 10, 0, 0, 0],
            played: 4,
            rounds: 6,
            wins: 3,
            since: None,
        };
        let mut memo = Memo::default();
        let first = memo.outlook(&field);
        let second = memo.outlook(&field);
        assert_eq!(first, second);
        assert_eq!(memo.computed(), 1);
    }
}
