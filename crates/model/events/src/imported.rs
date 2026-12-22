/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 14:27:38.152186
+ Revised: 	2026/12/22 19:47:44.903766
*/

//! An event as gathered from Bandai TCG+, ready for storage: what the importer's mapping (not in this crate) produces.
//! The storage creates it whole, or merges a refresh into the event it already holds, writing only the fields the
//! person hasn't changed (see [`crate::Event::user_set`]).

use std::collections::BTreeSet;

use crate::{EventChange, EventField, EventType, Game, Kind};

/// A round gathered from TCG+.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedRound {
    /// The round's number in its event, from 1.
    pub round_no: u32,
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// The opponent's card code, when the person has picked one; TCG+ never gives it, so `None` ("leader to fill").
    pub opponent: Option<String>,
    /// 1 or 3 (a bye: 1, with no games).
    pub best_of: u8,
    /// The games TCG+ gives (a result each where it gives one); empty for a bye.
    pub games: Vec<Game>,
    /// The table number, as TCG+ gives it.
    pub table_no: Option<String>,
    /// The opponent's name, as TCG+ gives it. Personal data: never logged.
    pub opponent_name: Option<String>,
    /// The opponent's membership number. Personal data: never logged.
    pub opponent_member: Option<String>,
}

/// An event gathered from TCG+, keyed by its TCG+ event id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedEvent {
    /// TCG+'s id of the event: the dedup key (`event.tcg_plus_event_id`).
    pub tcg_plus_event_id: i64,
    /// When it was gathered, `YYYY-MM-DD HH:MM:SS` (UTC).
    pub refreshed_at: String,
    /// Its name.
    pub name: String,
    /// Its tier.
    pub event_type: EventType,
    /// The day it was played, `YYYY-MM-DD`.
    pub date: String,
    /// Your leader's card code, when the registered deck gives it.
    pub leader: Option<String>,
    /// Free text.
    pub notes: String,
    /// Where it was held, as TCG+ gives the organiser.
    pub store: String,
    /// Where you finished.
    pub placement: Option<u32>,
    /// How many entered.
    pub players: Option<u32>,
    /// Whether you left before it ended.
    pub dropped: bool,
    /// Over: TCG+ has published its final results. A running event is not finished.
    pub finished: bool,
    /// The set it was played in.
    pub set_code: Option<String>,
    /// Its rounds, in order from 1.
    pub rounds: Vec<ImportedRound>,
}

impl EventChange {
    /// The change a refresh makes to a stored event: every field of `incoming` except the ones the person changed
    /// (`keep`, the stored event's `user_set`), which are left as they are.
    #[must_use]
    pub fn from_import(incoming: &ImportedEvent, keep: &BTreeSet<EventField>) -> Self {
        let mut change = Self {
            name: Some(incoming.name.clone()),
            event_type: Some(incoming.event_type),
            date: Some(incoming.date.clone()),
            leader: Some(incoming.leader.clone()),
            notes: Some(incoming.notes.clone()),
            store: Some(incoming.store.clone()),
            placement: Some(incoming.placement),
            players: Some(incoming.players),
            dropped: Some(incoming.dropped),
            set_code: Some(incoming.set_code.clone()),
            finished: Some(incoming.finished),
        };
        for field in keep {
            change.clear(*field);
        }
        change
    }

    /// Drops one field from the change, so the stored value stays.
    fn clear(&mut self, field: EventField) {
        match field {
            EventField::Name => self.name = None,
            EventField::EventType => self.event_type = None,
            EventField::Date => self.date = None,
            EventField::Leader => self.leader = None,
            EventField::Notes => self.notes = None,
            EventField::Store => self.store = None,
            EventField::Placement => self.placement = None,
            EventField::Players => self.players = None,
            EventField::Dropped => self.dropped = None,
            EventField::SetCode => self.set_code = None,
            EventField::Finished => self.finished = None,
        }
    }
}
