/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:40:00.000000
+ Revised: 	2026/12/25 18:00:02.034374
*/

//! The best and worst rank every record can finish at in a field, from the standings math's exact bounds (by wins only:
//! tiebreakers aren't known). One bounds search serves every record of the same rounds, and the answers are memoised
//! for the redraws.

use std::cell::RefCell;

use timtapper_standings::{Memo, Outlook, Race};

thread_local! {
    /// The bounds computed on this thread (the tab draws on one).
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// Every finish `race` can still have; `None` for a race that can't be, or a field too big to search.
#[must_use]
pub fn finishes(race: Race) -> Option<Outlook> {
    MEMO.with(|memo| memo.borrow_mut().race(race))
}
