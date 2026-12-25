/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/25 16:12:42.209823
+ Revised: 	2026/12/25 17:59:58.876288
*/

//! What your past matches say, for a screen that shows one event: your record over everything, and your record against
//! the person of a round. The identity rules are those of the Opponents list (`opponents`). Nothing here is logged.

use std::collections::{BTreeMap, BTreeSet};

use timtapper_events::{Event, Record, Round};

use crate::opponents::{OpponentKey, fold_name, members_by_name, opponent_key, opponents};
use crate::{Filters, matches};

/// Your matches so far, over every event (a best of 3 counts once, byes don't count).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct History {
    /// Your record over all of them.
    pub overall: Record,
    people: BTreeMap<OpponentKey, Record>,
    members: BTreeMap<String, BTreeSet<String>>,
}

impl History {
    /// The history of `events`.
    #[must_use]
    pub fn of(events: &[Event]) -> Self {
        let all = Filters::default();
        Self {
            overall: Record::of(matches(events, &all).iter().map(|m| m.result)),
            people: opponents(events, &all).into_iter().map(|p| (p.key, p.record)).collect(),
            members: members_by_name(events),
        }
    }

    /// Your record against `round`'s opponent, that round included once it is decided; `None` for a round with no name or
    /// a person you have no decided match against.
    #[must_use]
    pub fn against(&self, round: &Round) -> Option<Record> {
        let folded = fold_name(round.opponent_name.as_deref()?);
        if folded.is_empty() {
            return None;
        }
        let member = round.opponent_member.as_deref();
        self.people.get(&opponent_key(member, &folded, &self.members)).copied()
    }
}
