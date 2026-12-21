/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:00.000000
+ Revised: 	2026/12/21 17:40:00.000000
*/

//! The best and worst rank a record can finish at in a field, from the standings math's exact bounds (by wins only:
//! tiebreakers aren't known). One bounds search serves every record of the same rounds, so the table is one search,
//! and the answers are memoised for the redraws.

use std::cell::RefCell;

use timtapper_events::Projection;
use timtapper_standings::{Memo, Race};

use crate::record::SimRecord;

thread_local! {
    /// The bounds computed on this thread (the tab draws on one).
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// The best and worst rank `record` can finish at among `players` (its rounds are the race's rounds): `from` is the
/// best, `to` the worst. `None` for a record the rules can't reach or a field that can't be.
#[must_use]
pub fn finish_of(players: u32, record: SimRecord) -> Option<Projection> {
    let race = Race {
        players,
        rounds: record.rounds(),
        played: 0,
        wins: 0,
    };
    let outlook = MEMO.with(|m| m.borrow_mut().race(race))?;
    let found = outlook.at(record.wins)?;
    Some(Projection {
        from: found.best,
        to: found.worst.max(found.best),
        players,
    })
}

#[cfg(test)]
mod tests {
    use super::finish_of;
    use crate::record::SimRecord;

    #[test]
    fn a_record_finishes_between_its_best_and_worst_rank() {
        let record = SimRecord { wins: 2, losses: 1 };
        let found = finish_of(300, record).expect("a reachable record");
        assert!(
            found.from >= 1 && found.from <= found.to && found.to <= 300,
            "{found:?}"
        );
    }

    #[test]
    fn an_undefeated_record_is_first_at_best() {
        let found = finish_of(8, SimRecord { wins: 3, losses: 0 }).expect("a record");
        assert_eq!(found.from, 1);
    }

    #[test]
    fn a_field_too_small_for_the_rounds_gives_no_answer() {
        assert_eq!(finish_of(0, SimRecord { wins: 1, losses: 0 }), None);
    }
}
