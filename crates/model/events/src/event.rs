/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.634479
+ Revised: 	2026/12/22 19:47:44.873041
*/

//! An event, its tier, and the record derived from its rounds.

use std::collections::BTreeSet;

use crate::{EventField, Record, Round, Source};

/// Bandai's event tiers, casual to world level, plus testing and other, in display order. A key
/// the Python app didn't have (`store_treasure_cup`) joins the database the first time an event uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventType(&'static str);

impl EventType {
    /// Every event type, in display order.
    pub const ALL: [&'static str; 16] = [
        "testing",
        "pirates_party",
        "locals",
        "release",
        "sealed",
        "heroines_battle",
        "team",
        "store_championship",
        "store_treasure_cup",
        "treasure_cup",
        "flagship",
        "extra_battle",
        "regional",
        "national",
        "worlds",
        "other",
    ];

    /// The type with this stored key; `None` for an unknown key.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().find(|k| **k == key).map(|k| Self(k))
    }

    /// The stored key, e.g. `"locals"`.
    #[must_use]
    pub fn key(self) -> &'static str {
        self.0
    }
}

/// The stand-in leader's code: "Other leader", picked while the real one isn't in the list yet. Shaped like a card code,
/// so backups and older versions take it, and of no real set.
pub const STAND_IN_CODE: &str = "OTHER-0";

/// A leader as the event list shows it: its card code and name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LeaderRef {
    /// The card code, e.g. `"OP01-001"`.
    pub code: String,
    /// The card name.
    pub name: String,
}

impl LeaderRef {
    /// Whether this is the stand-in ([`STAND_IN_CODE`]), not a real leader.
    #[must_use]
    pub fn is_stand_in(&self) -> bool {
        self.code == STAND_IN_CODE
    }
}

/// One event you played: a tournament, a locals night, or testing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The database id.
    pub id: i64,
    /// Its name.
    pub name: String,
    /// Its tier.
    pub event_type: EventType,
    /// The day it was played, `YYYY-MM-DD`.
    pub date: String,
    /// Your leader; `None` when not noted.
    pub leader: Option<LeaderRef>,
    /// Free text.
    pub notes: String,
    /// Where it was held: the store or venue (TCG+'s organiser for an import). At most 120 characters.
    pub store: String,
    /// Its rounds, in order.
    pub rounds: Vec<Round>,
    /// Where you finished (1 = won); `None` when unknown.
    pub placement: Option<u32>,
    /// How many entered; `None` when unknown.
    pub players: Option<u32>,
    /// You left before it ended.
    pub dropped: bool,
    /// Finished: closed to new rounds (`Reopen` clears it). Past events are finished by the day rule.
    pub finished: bool,
    /// The set it was played in (its newest legal set, e.g. `"OP16"`).
    pub set_code: Option<String>,
    /// Typed by hand, or gathered from Bandai TCG+.
    pub source: Source,
    /// TCG+'s id of the event (the dedup key); `None` for a manual event.
    pub tcg_plus_event_id: Option<i64>,
    /// When it was last gathered from TCG+, `YYYY-MM-DD HH:MM:SS` (UTC); `None` for a manual event.
    pub refreshed_at: Option<String>,
    /// The fields the person changed by hand after the event came from TCG+: a refresh never writes them. Always
    /// empty for a manual event (everything in it is the person's).
    pub user_set: BTreeSet<EventField>,
}

impl Event {
    /// The rounds won and lost, as the event's standing counts them: a bye is a win, rounds still being played
    /// count for neither.
    #[must_use]
    pub fn record(&self) -> Record {
        Record::of(self.rounds.iter().filter_map(Round::result))
    }

    /// The games won and lost, every decided game of every round.
    #[must_use]
    pub fn games_record(&self) -> Record {
        Record::of(self.rounds.iter().flat_map(Round::played).filter_map(|g| g.result))
    }
}
