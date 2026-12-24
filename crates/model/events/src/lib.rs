/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:35:24.756448
+ Revised: 	2026/12/25 00:04:27.301810
*/

//! timtapper's events domain: an event holds rounds, a round holds games, and a round's result and an event's
//! record are derived from the games, never stored. The storage that keeps them implements [`EventStore`].

mod changes;
mod checks;
mod event;
mod fold;
mod game;
mod imported;
mod limits;
mod marks;
mod name_count;
mod naming;
mod projection;
mod provenance;
mod record;
mod refusal;
mod round;
mod round_plan;
mod snapshot;
mod standing_row;
mod store;

pub use changes::{EventChange, GameChange, NewEvent, NewRound, RoundAt, RoundChange};
pub use checks::{
    check_best_of, check_game, check_place_in_field, check_placement, check_players, checked_date, checked_name,
    checked_opponent_name, checked_store,
};
pub use event::{Event, EventType, LeaderRef, STAND_IN_CODE};
pub use fold::fold;
pub use game::{Game, GameResult};
pub use imported::{ImportedEvent, ImportedRound, Place};
pub use limits::{COUNT_MAX, EVENT_NAME_MAX, OPPONENT_NAME_MAX, ROUNDS_MAX, STORE_MAX, is_count, is_iso_date};
pub use name_count::NameCount;
pub use naming::{numbered, suggest_name};
pub use projection::{MAX_SWISS_ROUNDS, Projection};
pub use provenance::{EventField, RoundField, Source};
pub use record::Record;
pub use refusal::Refusal;
pub use round::{Kind, Round};
pub use round_plan::{RoundPlan, plan_new_round, plan_round_change};
pub use snapshot::EventSnapshot;
pub use standing_row::StandingRow;
pub use store::{EventStore, StoreError};
