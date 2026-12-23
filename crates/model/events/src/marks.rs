/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:39.179544
+ Revised: 	2026/12/23 00:59:20.915966
*/

//! Which fields a change really changes: the marks a person's edit leaves on an imported event or round. A value the
//! field already holds touches nothing, so re-saving a form never marks a field as the person's.

use std::collections::BTreeSet;

use crate::{Event, EventChange, EventField, Game, GameChange, Round, RoundChange, RoundField, RoundPlan};

impl EventChange {
    /// The event fields this change sets to a value other than the one they hold in `now`.
    #[must_use]
    pub fn touched(&self, now: &Event) -> BTreeSet<EventField> {
        let leader = now.leader.as_ref().map(|l| l.code.as_str());
        let changed = [
            (
                self.name.as_deref().is_some_and(|n| n.trim() != now.name),
                EventField::Name,
            ),
            (
                self.event_type.is_some_and(|t| t != now.event_type),
                EventField::EventType,
            ),
            (self.date.as_deref().is_some_and(|d| d != now.date), EventField::Date),
            (
                self.leader.as_ref().is_some_and(|l| l.as_deref() != leader),
                EventField::Leader,
            ),
            (self.notes.as_deref().is_some_and(|n| n != now.notes), EventField::Notes),
            (
                self.placement.is_some_and(|p| p != now.placement),
                EventField::Placement,
            ),
            (self.players.is_some_and(|p| p != now.players), EventField::Players),
            (self.dropped.is_some_and(|d| d != now.dropped), EventField::Dropped),
            (self.finished.is_some_and(|f| f != now.finished), EventField::Finished),
            (self.store.as_deref().is_some_and(|s| s != now.store), EventField::Store),
            (
                self.set_code
                    .as_ref()
                    .is_some_and(|s| s.as_deref() != now.set_code.as_deref()),
                EventField::SetCode,
            ),
        ];
        changed.into_iter().filter(|(c, _)| *c).map(|(_, f)| f).collect()
    }
}

impl RoundChange {
    /// The round fields this change sets to a value other than the one they hold in `now`, given the `plan` it makes.
    #[must_use]
    pub fn touched(&self, now: &Round, plan: &RoundPlan) -> BTreeSet<RoundField> {
        let current = now.opponent.as_ref().map(|l| l.code.as_str());
        let changed = [
            (plan.kind != now.kind, RoundField::Kind),
            (plan.best_of != now.best_of, RoundField::BestOf),
            (plan.opponent.as_deref() != current, RoundField::Opponent),
            (
                plan.opponent_name
                    .as_ref()
                    .is_some_and(|name| name.as_deref() != now.opponent_name.as_deref()),
                RoundField::OpponentName,
            ),
            (self.notes.as_deref().is_some_and(|n| n != now.notes), RoundField::Notes),
        ];
        changed.into_iter().filter(|(c, _)| *c).map(|(_, f)| f).collect()
    }
}

impl GameChange {
    /// Whether this change sets a result or a turn order to a value other than the one `now` holds.
    #[must_use]
    pub fn changes(&self, now: &Game) -> bool {
        self.result.is_some_and(|r| r != now.result)
            || self.went_first.is_some_and(|w| w != now.went_first)
            || self.chose_turn.is_some_and(|c| c != now.chose_turn)
    }
}
