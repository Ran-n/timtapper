/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 11:39:04.142854
+ Revised: 	2026/12/23 00:59:20.114324
*/

//! Changes to events, rounds and games, as the screens ask for them (`events/repository.py`'s `create`, `update`,
//! `add_round`, `update_round` and `update_game`). In a change, `None` leaves a field as it is; `Some(None)`
//! clears a field that can be empty.

use crate::{EventType, GameResult, Kind};

/// A new event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEvent {
    /// Its name; trimmed, required.
    pub name: String,
    /// Its tier.
    pub event_type: EventType,
    /// The day, `YYYY-MM-DD`.
    pub date: String,
    /// Your leader's card code.
    pub leader: Option<String>,
}

/// Changes to an event's own fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventChange {
    /// A new name; trimmed, required.
    pub name: Option<String>,
    /// A new tier.
    pub event_type: Option<EventType>,
    /// A new day, `YYYY-MM-DD`.
    pub date: Option<String>,
    /// Your leader's card code.
    pub leader: Option<Option<String>>,
    /// Free text.
    pub notes: Option<String>,
    /// Where you finished.
    pub placement: Option<Option<u32>>,
    /// How many entered.
    pub players: Option<Option<u32>>,
    /// Whether you left before it ended.
    pub dropped: Option<bool>,
    /// Finished (`true`) or reopened (`false`).
    pub finished: Option<bool>,
    /// The set it was played in.
    pub set_code: Option<Option<String>>,
    /// Where it was held.
    pub store: Option<String>,
}

/// Where a round is: its event and its number there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundAt {
    /// The event's id.
    pub event_id: i64,
    /// The round's number, from 1.
    pub round_no: u32,
}

/// A new last round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRound {
    /// The opponent's card code; none for a bye, required otherwise.
    pub opponent: Option<String>,
    /// Swiss, top cut or bye.
    pub kind: Kind,
    /// 1 or 3; `None` takes the kind's usual one.
    pub best_of: Option<u8>,
}

/// Changes to a round.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoundChange {
    /// The opponent's card code.
    pub opponent: Option<Option<String>>,
    /// The opponent's name, trimmed; blank clears it (see [`crate::checked_opponent_name`]).
    pub opponent_name: Option<String>,
    /// 1 or 3.
    pub best_of: Option<u8>,
    /// Swiss, top cut or bye.
    pub kind: Option<Kind>,
    /// Free text.
    pub notes: Option<String>,
    /// The person confirmed that games holding a result or a turn order may go with this change. Without it such a
    /// change is refused ([`crate::Refusal::NotedGamesWouldBeDropped`]).
    pub drop_noted: bool,
}

/// Changes to one game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameChange {
    /// Its result.
    pub result: Option<Option<GameResult>>,
    /// Whether you went first.
    pub went_first: Option<Option<bool>>,
    /// Whether you chose the turn order.
    pub chose_turn: Option<Option<bool>>,
}
